use crate::*;

pub enum Controller {
    Memory(Memory),
    CpuPercent(CpuPercent),
}

pub struct Memory {}

pub struct CpuPercent {}

/*
pub fn mount() {
    let mnt = mount::MountEntry::new(CGROUP_ROOT.into()).fstype("cgroup".into());
}
*/
