use super::*;
use crate::*;

pub static CGROUP_ROOT: &str = constr!(WORKDIR, "/cgroup");

#[derive(Debug, Default)]
pub enum LimitValue<T> {
    #[default]
    Keep,
    Set(T),
    Clear,
}

#[derive(Debug, Default)]
pub enum Controller {
    V1(v1::Controller),
    V2(v2::Controller),
    Unsupported,
    #[default]
    Undetected,
}

impl Controller {
    pub fn apply(&self, limits: &Limits) -> MainResult {
        match self {
            V1(controller) => controller.apply(limits),
            V2(controller) => controller.apply(limits),
            Unsupported => Err("Unsupported Controller\n".into()),
            Undetected => panic!("tried to apply limits on undetected cgroup controller"),
        }
    }
}
