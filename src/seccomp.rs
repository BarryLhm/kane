use crate::*;

pub use libseccomp::{ScmpAction, ScmpSyscall};

#[derive(Debug, Default)]
pub struct SeccompRules(Vec<(ScmpSyscall, ScmpAction)>);

impl SeccompRules {
    pub fn add(&mut self, syscall: &str, action: ScmpAction) -> MainResult {
	self.0.push((ScmpSyscall::from_name(syscall)?, action));
        Ok(())
    }
    /// dont use this!
    pub fn remove(&mut self) -> NoneResult {
        Ok(())
    }
    pub fn apply(&mut self) -> MainResult {
        FIXME!("improve error handling");
        Ok(())
    }
}
