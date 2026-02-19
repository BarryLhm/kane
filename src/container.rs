use crate::*;

pub struct Container {
    name: String,
    root: PathBuf,
    pub exec: PathBuf,
    pub cmdline: Vec<OsString>,
    pub(crate) limits: cgroup::Limits,
    pub(crate) cgroup: cgroup::Cgroup,
}

impl Container {
    pub fn new(name: String, root: PathBuf) -> Self {
        Self {
            name,
            root,
            exec: PathBuf::from("/bin/sh"),
            cmdline: ["sh", "-l"].iter().map(OsString::from).collect(),
            limits: cgroup::Limits::default(),
            cgroup: cgroup::Cgroup::default(),
        }
    }
}
