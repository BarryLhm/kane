use crate::*;

pub mod v1;
pub mod v2;

pub const CGROUP_MOUNT: &str = "/sys/fs/cgroup";
pub const CGROUP_ROOT: &str = constr!(CGROUP_MOUNT, "/kane");

pub(crate) mod internal;
pub(crate) use internal::*;

pub use internal::Controller::*;
pub use internal::LimitValue::*;

#[derive(Debug, Default)]
#[non_exhaustive]
pub struct Limits {
    pub memory: LimitValue<u64>,
    pub cpupercent: LimitValue<Percent>,
    pub cpuset: LimitValue<()>,
}

#[derive(Debug, Default)]
#[non_exhaustive]
pub struct Cgroup {
    memory: Controller,
    cpu: Controller,
    cpuset: Controller,
}

impl Cgroup {
    pub fn detect_availability(&mut self, _limits: &Limits) -> MainResult {
        FIXME!("detect v2 availability");
        self.memory = Unsupported;
        self.cpu = Unsupported;
        self.cpuset = Unsupported;
        Ok(())
    }
    pub fn apply_limits(&self, limits: &Limits) -> MainResult {
        FIXME!("cgroup");
        self.memory.apply(limits)?;
        self.cpu.apply(limits)?;
        self.cpuset.apply(limits)?;
        Ok(())
    }
}
