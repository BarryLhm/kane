use crate::*;

pub mod v1;
pub mod v2;

pub const CGROUP_MOUNT: &str = "/sys/fs/cgroup/";
pub const CGROUP_ROOT: &str = "/sys/fs/cgroup/ruri";

#[derive(Debug)]
pub enum LimitValue<T> {
    Keep,
    Set(T),
    Unset,
}
use LimitValue::*;

#[derive(Debug)]
pub struct Limits {
    memory: LimitValue<u64>,
    cpupercent: LimitValue<Percent>,
}

impl Limits {
    pub fn new() -> Self {
        Self {
            memory: Keep,
            cpupercent: Keep,
        }
    }
    pub fn memory(mut self, memory: u64) -> Self {
        self.memory = Set(memory);
        self
    }
    pub fn cpupercent(mut self, memory: u8) -> Self {
        self.cpupercent = Set(Percent::new(memory));
        self
    }
}

pub enum Controller<T> {
    V1(T),
    V2(T),
    Unsuppoted,
    Undetected,
}
pub use Controller::*;

pub struct Cgroup {
    memory: Controller<i32>,
}

impl Cgroup {
    pub fn new() -> Self {
        Self {
            memory: Controller::V1(114514),
        }
    }
}
