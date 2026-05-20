use super::*;
use crate::*;

#[derive(Debug)]
#[non_exhaustive]
pub enum CGNodeV1 {
    Cpu,
    CpuSet,
    Memory,
    Freezer,
}

impl CGNodeV1 {
    pub fn mount_entry(&self) -> mount::MountEntry {
        mount::MountEntry::new(CGROUP_ROOT.into())
            .fstype(c"cgroup".into())
            .data(self.name().into())
    }
    pub fn apply(&self, limits: &Limits) -> MainResult {
        FIXME!("implement cgroup v1");
        Ok(())
    }
    pub fn name(&self) -> &CStr {
        match self {
            Self::Memory => c"memory",
            Self::Cpu => c"cpu",
            Self::CpuSet => c"cpuset",
            Self::Freezer => c"freezer",

            _ => unimplemented!(),
        }
    }
}
