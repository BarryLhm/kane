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
    pub fn new(name: String, root: &Path) -> StdResult<Self> {
        log!(gettext!(creating_container { name: &name }));
        if !misc::detect_runtime() {
            return Err("Runtime error".into());
        }
        Ok(Self {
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
            for mnt in mount_base(&cont.root)
                .into_iter()
                .chain(mount_masks(&cont.root).into_iter())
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
            cont.seccomp_rules.apply()?;
            assert!(
                cont.seccomp_rules.is_allowed("execve")?,
                "who banned execve?"
            );
            //_caps::drop(None, CapSet::Permitted, Capability::CAP_SYS_ADMIN)?;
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

pub fn mount_masks(root: &Path) -> Vec<mount::MountEntry> {
    let mask_dirs = ["proc/scsi", "sys/firmware", "sys/fs/pstore"]; // ro tmpfs
    let mask_files = ["proc/keys", "proc/timer_list"];
    let ro_paths = [
        "proc/asound",
        "proc/bus",
        "proc/fs",
        "proc/irq",
        "proc/sys",
        "proc/sysrq-trigger",
    ];

    let _shm_dir = ["dev/shm"]; // tmpfs
    let _dev_files = [
        "dev/null",
        "dev/zero",
        "dev/full",
        "dev/tty",
        "dev/random",
        "dev/urandom",
    ];

    let mask_mounts: Vec<_> =
        mask_dirs
            .iter()
            .map(|path| mount::MountEntry::new_mask(root.join(path)))
            .chain(mask_files.iter().map(|path| unsafe {
                mount::MountEntry::new_mask_file(root.to_owned().join(path))
            }))
            .chain(
                ro_paths
                    .iter()
                    .map(|path| mount::MountEntry::new_ro_subtree(root.join(path))),
            )
            .collect();
    mask_mounts
}
/*
tmpfs on /etc/resolv.conf type tmpfs (rw,nosuid,nodev,relatime,size=183132k,nr_inodes=45783,mode=700,uid=1000,gid=1000)
tmpfs on /etc/hosts type tmpfs (rw,nosuid,nodev,relatime,size=183132k,nr_inodes=45783,mode=700,uid=1000,gid=1000)
shm on /dev/shm type tmpfs (rw,nosuid,nodev,noexec,relatime,size=64000k,uid=1000,gid=1000)
tmpfs on /run/.containerenv type tmpfs (rw,nosuid,nodev,relatime,size=183132k,nr_inodes=45783,mode=700,uid=1000,gid=1000)
tmpfs on /etc/hostname type tmpfs (rw,nosuid,nodev,relatime,size=183132k,nr_inodes=45783,mode=700,uid=1000,gid=1000)
//ign overlay on / type overlay (rw,relatime,lowerdir=/home/barrylhm/.local/share/containers/storage/overlay/l/MBILQ65HBKBKVTC6W3MCEIUTIA:/home/barrylhm/.local/share/containers/storage/overlay/l/6J6MJKUQM6W24F5HQRGMZC4MTZ:/home/barrylhm/.local/share/containers/storage/overlay/l/VVBRGU44VUOJOGRPMPJ7SQVKHC:/home/barrylhm/.local/share/containers/storage/overlay/l/VAHVANO665RSJF2EXDEFPC6P24:/home/barrylhm/.local/share/containers/storage/overlay/l/5LIFFZZGDW643E2P6YE2UIYQAO:/home/barrylhm/.local/share/containers/storage/overlay/l/QN2C6EFZY27VHCHZUP4TTLMP5Q,upperdir=/home/barrylhm/.local/share/containers/storage/overlay/74a897e959b93f1bbbeb4df2841e433566d13641261624b5f910ed19ee18a172/diff,workdir=/home/barrylhm/.local/share/containers/storage/overlay/74a897e959b93f1bbbeb4df2841e433566d13641261624b5f910ed19ee18a172/work,redirect_dir=nofollow,uuid=on,fsync=volatile,userxattr)

proc on /proc type proc (rw,nosuid,nodev,noexec,relatime)
tmpfs on /dev type tmpfs (rw,nosuid,size=65536k,mode=755,uid=1000,gid=1000)
sysfs on /sys type sysfs (ro,nosuid,nodev,noexec,relatime)
devpts on /dev/pts type devpts (rw,nosuid,noexec,relatime,gid=100004,mode=620,ptmxmode=666)
mqueue on /dev/mqueue type mqueue (rw,nosuid,nodev,noexec,relatime)
cgroup2 on /sys/fs/cgroup type cgroup2 (ro,nosuid,nodev,noexec,relatime,nsdelegate,memory_recursiveprot)

//dev
udev on /dev/null type devtmpfs (rw,nosuid,noexec,relatime,size=774568k,nr_inodes=193642,mode=755)
udev on /dev/zero type devtmpfs (rw,nosuid,noexec,relatime,size=774568k,nr_inodes=193642,mode=755)
udev on /dev/full type devtmpfs (rw,nosuid,noexec,relatime,size=774568k,nr_inodes=193642,mode=755)
udev on /dev/tty type devtmpfs (rw,nosuid,noexec,relatime,size=774568k,nr_inodes=193642,mode=755)
udev on /dev/random type devtmpfs (rw,nosuid,noexec,relatime,size=774568k,nr_inodes=193642,mode=755)
udev on /dev/urandom type devtmpfs (rw,nosuid,noexec,relatime,size=774568k,nr_inodes=193642,mode=755)

//ok
// mask
udev on /proc/keys type devtmpfs (ro,nosuid,relatime,size=774568k,nr_inodes=193642,mode=755)
tmpfs on /proc/scsi type tmpfs (ro,relatime,size=0k,uid=1000,gid=1000)
udev on /proc/timer_list type devtmpfs (ro,nosuid,relatime,size=774568k,nr_inodes=193642,mode=755)
tmpfs on /sys/firmware type tmpfs (ro,relatime,size=0k,uid=1000,gid=1000)
tmpfs on /sys/fs/selinux type tmpfs (ro,relatime,size=0k,uid=1000,gid=1000)

// ok
//ro
proc on /proc/asound type proc (ro,nosuid,nodev,noexec,relatime)
proc on /proc/bus type proc (ro,nosuid,nodev,noexec,relatime)
proc on /proc/fs type proc (ro,nosuid,nodev,noexec,relatime)
proc on /proc/irq type proc (ro,nosuid,nodev,noexec,relatime)
proc on /proc/sys type proc (ro,nosuid,nodev,noexec,relatime)
proc on /proc/sysrq-trigger type proc (ro,nosuid,nodev,noexec,relatime)
*/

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
