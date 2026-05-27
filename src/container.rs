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
    pub root: PathBuf,
    pub exec: PathBuf,
    pub cmdline: Vec<CString>,
    pub env: environ::Environ,
    pub caps: caps::Caps,
    pub mounts: mount::Mounts,
    pub seccomp_rules: seccomp::SeccompRules,
    pub limits: cgroup::Limits,
    pub cgroup: cgroup::Cgroup,
}

impl Container {
    pub fn new(name: String, root: &Path) -> Self {
        log!(gettext!(creating_container { name: &name }));
        Self {
            name,
            root: expect!(
                _fs::canonicalize(root),
                "Invalid root directory: '{}'\n",
                root.display()
            ),
            exec: PathBuf::from("/bin/sh"),
            cmdline: vec![c"sh".into(), c"-l".into()],
            env: environ::Environ::default(),
            caps: caps::Caps::default(),
            mounts: mount::Mounts::default(),
            seccomp_rules: seccomp::SeccompRules::default(),
            limits: cgroup::Limits::default(),
            cgroup: cgroup::Cgroup::default(),
        }
    }
    pub fn spawn(&self, mut f: impl FnMut() -> MainResult) -> MainResult {
        log!(gettext!(spawning_container));
        // execute
        log!(gettext!(trying_to_fork));
        std::io::stdout().flush().unwrap();
        match (unsafe { fork() }.expect("Failed to spawn process\n")) {
            Parent { child } => {
                log!(format!(
                    "{}: {}",
                    gettext!(parent_process),
                    gettext!(waiting_for_child)
                ));
                waitpid(child, None);
            }
            Child => {
                log!(gettext!(child_process));
                if let Err(e) = f() {
                    eprintln!("Child error: {e}");
                    std::process::exit(1)
                }
                log!(gettext!(success));
                // NEVER RETURN!!!
                // DOUBLE-FREE WARNING!!!
                std::process::exit(0);
                unreachable!()
            }
        }
        Ok(())
    }
    pub fn run(&mut self) -> MainResult {
        // FIXME move outside
        self.cgroup.detect_availability(&self.limits);
        self.spawn(|| -> MainResult {
            // mount proc
            log!(gettext!(trying_to_mount_proc));
            let mut proc_mount = mount::MountEntry::new("/proc".into()).fstype(c"proc".into());
            proc_mount.mount()?;

            self.cgroup.apply_limits(&self.limits);
            chroot(&self.root)?;
            _env::set_current_dir("/")?;
            assert!(
                self.seccomp_rules.is_allowed("execve")?,
                "who banned execve?"
            );
            self.seccomp_rules.apply();
            log!(gettext!(executing(self.exec.as_os_str())));
            dbg!(fexecve(
                expect!(
                    File::open(&self.exec),
                    "Failed to open executable {}\n",
                    self.exec.display()
                ),
                self.cmdline.as_ref(),
                &self.env.join_env(),
            ));
            // no return
            std::process::exit(0);
            Ok(())
        });
        FIXME!("Receive result");
        Ok(())
    }
}
