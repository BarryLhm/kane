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
    pub mounts: mount::Mounts,
    pub limits: cgroup::Limits,
    pub security: security::Security,
}

impl Container {
    pub fn new(name: String, root: &Path) -> StdResult<Self> {
        log!(gettext!(creating_container { name: &name }));
        if !misc::detect_runtime() {
            return Err("Runtime error".into());
        }
        let root = expect!(
            fs::canonicalize(root),
            "Invalid root directory: '{}'\n",
            root.display()
        );
        Ok(Self {
            name,
            root: root.clone(),
            exec: PathBuf::from("/bin/sh"),
            cmdline: vec![c"sh".into(), c"-l".into()],
            env: environ::Environ::default(),
            mounts: mount::Mounts::default(),
            limits: cgroup::Limits::default(),
            security: security::Security::new(&root),
        })
    }
    pub fn spawn(&mut self, f: fn(&mut Self) -> MainResult) -> MainResult {
        log!(gettext!(spawning_container));
        // execute
        log!(gettext!(trying_to_fork));
        std::io::stdout().flush().unwrap();
        match unsafe { fork() }.expect("Failed to spawn process\n") {
            Parent { child } => {
                log!(format!(
                    "{}: {}",
                    gettext!(parent_process),
                    gettext!(waiting_for_child)
                ));
                waitpid(child, None)?;
            }
            Child => {
                log!(gettext!(child_process));
                if let Err(e) = f(self) {
                    eprintln!("Child error: {e}");
                    std::process::exit(1)
                }
                log!(gettext!(success));
                // NEVER RETURN!!!
                // DOUBLE-FREE WARNING!!!
                std::process::exit(0);
            }
        }
        Ok(())
    }
    pub fn run(&mut self) -> ContainerResult {
        // FIXME move outside
        //self.cgroup.detect_availability(&self.limits)?;
        self.spawn(|cont: &mut Self| -> MainResult {
            // mount proc
            log!(gettext!(trying_to_mount_proc));
            FIXME!("fix mount");
            let cont_dev = cont.root.join("dev");
            let mut dev_mnt = mount::MountEntry::new_tmpfs(cont_dev.clone());
            dev_mnt.mount()?;
            const DEV_NULL: nix::sys::stat::dev_t = 259;
            nix::sys::stat::mknod(
                &cont_dev.join("null"),
                SFlag::S_IFCHR,
                Mode::S_IRWXU | Mode::S_IRWXG | Mode::S_IRWXO,
                DEV_NULL,
            )?;
            for mnt in mount_base(&cont.root).into_iter()
            //  FIXME    .chain(security::fs::mount_masks(&cont.root))
            {
                cont.mounts.add(mnt);
            }
            if let Err(e) = cont.mounts.mount_all() {
                log!(format_args!("{:?}", e));
            }
            //cont.cgroup.apply_limits(&cont.limits)?;
            log!("translate! changing root");
            chroot(&cont.root)?;
            _env::set_current_dir("/")?;
            dbg!("seccomp");
            FIXME!("move mount items outside");
            cont.security.apply()?;
            log!(gettext!(executing(cont.exec.as_os_str())));
            let _result = fexecve(
                expect!(
                    File::open(&cont.exec),
                    "Failed to open executable {}\n",
                    cont.exec.display()
                ),
                cont.cmdline.as_ref(),
                &cont.env.join_env(),
            );
            // no return
            std::process::exit(0);
        })?;
        FIXME!("Receive result");
        Ok(())
    }
}

//
fn mount_base(root: &Path) -> Vec<mount::MountEntry> {
    let _dev_files = [
        "dev/null",
        "dev/zero",
        "dev/full",
        "dev/tty",
        "dev/random",
        "dev/urandom",
    ];
    vec![
        mount::MountEntry::new(root.join("proc"))
            .source("proc".into())
            .fstype(c"proc".into()),
        mount::MountEntry::new(root.join("sys"))
            .fstype(c"sysfs".into())
            .source("sysfs".into())
            .readonly(true),
        //        mount::MountEntry::new_tmpfs(root.join("dev")),
    ]
}

// -----------------------------------------------------------------------------

type ContainerResult = Result<(), ContainerError>;
impl Error for ContainerError {}

#[derive(Debug)]
pub enum ContainerError {
    Mount(mount::MountError),
    Other(StdError),
}

impl Display for ContainerError {
    fn fmt(&self, f: &mut Formatter) -> FmtResult {
        match self {
            Self::Mount(err) => err.fmt(f),
            Self::Other(err) => err.fmt(f),
        }
    }
}

impl From<mount::MountError> for ContainerError {
    fn from(err: mount::MountError) -> Self {
        Self::Mount(err)
    }
}

impl From<StdError> for ContainerError {
    fn from(err: StdError) -> Self {
        Self::Other(err)
    }
}
//	fn fmt(&self, f: &mut Formatter) -> FmtResult
