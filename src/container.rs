use crate::*;

use nix::sys::wait::waitpid;
use nix::unistd::{
    ForkResult::{Child, Parent},
    fexecve, fork,
};
use std::os::unix::fs::chroot;

#[derive(Debug)]
pub struct Container {
    name: String,
    root: PathBuf,
    pub exec: PathBuf,
    pub cmdline: Vec<CString>,
    pub env: environ::Environ,
    mounts: Vec<mount::MountEntry>,
    pub seccomp_rules: seccomp::SeccompRules,
    pub limits: cgroup::Limits,
    pub cgroup: cgroup::Cgroup,
}

impl Container {
    pub fn new(name: String, root: &Path) -> Self {
        Self {
            name,
            root: expect!(
                fs::canonicalize(root),
                "Invalid root directory: '{}'\n",
                root.display()
            ),
            exec: PathBuf::from("/bin/sh"),
            cmdline: ["sh", "-l"]
                .iter()
                .map(|x| CString::new(*x).unwrap())
                .collect(),
            /*           env: [("LD_PRELOAD", "")]
                            .iter()
                            .map(|(k, v)| (CString::new(*k).unwrap(), CString::new(*v).unwrap()))
                            .collect(),
            */
            env: environ::Environ::default(),
            mounts: vec![],
            seccomp_rules: seccomp::SeccompRules::new(),
            limits: cgroup::Limits::default(),
            cgroup: cgroup::Cgroup::default(),
        }
    }
    pub fn spawn(&self, mut f: impl FnMut() -> MainResult) -> MainResult {
        // mount proc
        let mut proc_dir = self.root.clone();
        proc_dir.push("proc");
        let mut proc_mount = mount::MountEntry::new(proc_dir).fstype(CString::new("proc").unwrap());
        proc_mount.mount()?;
        // execute
        match (unsafe { fork() }.expect("Failed to spawn process\n")) {
            Parent { child } => {
                waitpid(child, None);
            }
            Child => {
                if let Err(e) = f() {
                    eprintln!("Child error: {e}");
                    std::process::exit(1)
                }
                std::process::exit(0);
                // NEVER RETURN!!!
                // or you'll double-free the mounts.
            }
        }
        Ok(())
    }
    pub fn run(&mut self) -> MainResult {
        self.spawn(|| -> MainResult {
            /*      let env: Vec<_> = self
                            .env
                            .iter()
                            .flat_map(|(k, v)| [k.as_c_str(), v.as_c_str()].into_iter())
                            .collect();
            */
            let env: Vec<CString> = vec![];
            self.seccomp_rules.apply();
            chroot(&self.root)?;
            env::set_current_dir("/")?;
            fexecve(
                expect!(
                    File::open(&self.exec),
                    "Failed to open executable {}\n",
                    self.exec.display()
                ),
                self.cmdline.as_ref(),
                &env,
            );
            Ok(())
        });
        FIXME!("Receive result");
        Ok(())
    }
}
