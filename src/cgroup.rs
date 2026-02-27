use crate::*;

pub mod v1;
pub mod v2;

pub const CGROUP_MOUNT: &str = "/sys/fs/cgroup/";
pub const CGROUP_ROOT: &str = "/sys/fs/cgroup/ruri";

pub(crate) mod internal;
pub(crate) use internal::*;

#[derive(Debug, Default)]
pub struct Limits {
    memory: LimitValue<u64>,
    cpupercent: LimitValue<Percent>,
}

#[derive(Debug, Default)]
pub struct Cgroup {
    memory: Controller,
    cpu: Controller,
    cpuset: Controller,
}

impl Limits {
    pub fn memory(mut self, memory: u64) -> Self {
        self.memory = Set(memory);
        self
    }
    /// # Panics
    /// Using `cpupercent` with a value not in [0, 100] will cause panic.
    /// ```rust,should_panic
    /// kane::cgroup::Limits::default().cpupercent(101);
    /// ```
    pub fn cpupercent(mut self, percent: u8) -> Self {
        self.cpupercent = Set(Percent::new(percent));
        self
    }
}

impl Cgroup {
    //pub fn detect_on_demand(&mut self, limits: Limits) -> Result {}
    pub fn apply(&self, limits: Limits) -> MainResult {
        FIXME!("cgroup");
        Ok(())
    }
}
