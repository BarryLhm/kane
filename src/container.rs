use crate::*;

#[derive(Debug)]
pub struct Container {
    name: String,
    root: PathBuf,
    pub exec: PathBuf,
    pub cmdline: Vec<OsString>,
    pub limits: cgroup::Limits,
    pub cgroup: cgroup::Cgroup,
    pub seccomp_rules: seccomp::SeccompRules,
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
            seccomp_rules: seccomp::SeccompRules::default(),
        }
    }
}
