use super::*;
use crate::*;

#[derive(Debug)]
pub enum Controller {
    Memory,
    Cpu,
}

pub fn mount_entry(controller: &Controller) -> mount::MountEntry {
    mount::MountEntry::new(CGROUP_ROOT.into())
        .fstype(c"cgroup".into())
        .data(
            match controller {
                Controller::Memory => c"memory",
                Controller::Cpu => c"cpu",
            }
            .into(),
        )
}

impl Controller {
    pub fn apply(&self, limits: &Limits) -> MainResult {
        FIXME!("implement cgroup v1");
        Ok(())
    }
}
