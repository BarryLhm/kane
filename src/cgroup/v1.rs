use super::*;

#[derive(Debug)]
pub enum Controller {
    Memory(Memory),
    CpuPercent(CpuPercent),
}

#[derive(Debug)]
pub struct Memory {}

#[derive(Debug)]
pub struct CpuPercent {}

/*
pub fn mount() {
    let mnt = mount::MountEntry::new(CGROUP_ROOT.into()).fstype("cgroup".into());
}
*/
impl Controller {
    pub fn apply(&self, limits: &Limits) -> MainResult {
        FIXME!("implement cgroup v1");
        Ok(())
    }
}
