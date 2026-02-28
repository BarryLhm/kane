use crate::*;

pub use libseccomp::{ScmpAction, ScmpArch, ScmpFilterContext, ScmpSyscall};

#[derive(Debug)]
pub struct SeccompRules {
    default_action: ScmpAction,
    rules: Vec<(ScmpSyscall, ScmpAction)>,
}

impl SeccompRules {
    pub fn new() -> Self {
        Self {
            default_action: ScmpAction::Allow,
            rules: vec![],
        }
    }
    pub fn add(&mut self, syscall: &str, action: ScmpAction) -> MainResult {
        self.rules.push((ScmpSyscall::from_name(syscall)?, action));
        Ok(())
    }
    /// dont use this!
    pub fn remove(&mut self) -> NoneResult {
        FIXME!("remove seccomp");
        Ok(())
    }
    pub fn apply(&self) -> MainResult {
        FIXME!("improve error handling");
        let mut filter = ScmpFilterContext::new(self.default_action)?;
        //	.add_arch(
        for x in self.rules.iter() {
            filter.add_rule(x.1, x.0)?;
        }
        filter.load();
        Ok(())
    }
}
