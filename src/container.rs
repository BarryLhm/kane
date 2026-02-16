use crate::*;

pub enum Mode {
    Chroot,
    Unshare(), //FIXME additional unshares
}

pub struct Container {
    pub name: String,
    pub root: PathBuf,
    pub exec: PathBuf,
    pub cmdline: Vec<OsString>,
    pub limits: cgroup::Limits,
    pub cgroup: cgroup::Cgroup,
}

impl Container {
    pub fn new(name: String, root: PathBuf) -> Self {
        Self {
            name,
            root,
            exec: PathBuf::from("/bin/sh"),
            cmdline: vec!["sh", "-l"].iter().map(|s| OsString::from(s)).collect(),
            limits: cgroup::Limits::new(),
            cgroup: cgroup::Cgroup::new(),
        }
    }
}
