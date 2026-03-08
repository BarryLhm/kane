use crate::*;

pub use libseccomp::{ScmpAction, ScmpArch, ScmpFilterContext, ScmpSyscall};

#[derive(Debug)]
pub struct SeccompRules {
    default_action: ScmpAction,
    rules: HashMap<ScmpSyscall, ScmpAction>,
}

impl SeccompRules {
    pub fn new(default_action: ScmpAction) -> Self {
        Self {
            default_action,
            rules: HashMap::new(),
        }
    }
    pub fn add(&mut self, syscall: &str, action: ScmpAction) -> MainResult {
        self.rules.insert(ScmpSyscall::from_name(syscall)?, action);
        Ok(())
    }
    pub fn remove(&mut self, syscall: &str) -> MainResult {
        self.rules.remove(&ScmpSyscall::from_name(syscall)?);
        Ok(())
    }
    pub fn apply(&self) -> MainResult {
        let mut filter = ScmpFilterContext::new(self.default_action)?;
        for (&syscall, &action) in self.rules.iter() {
            filter.add_rule(action, syscall)?;
        }
        filter.load()?;
        Ok(())
    }
}

impl Default for SeccompRules {
    fn default() -> Self {
        Self::new(ScmpAction::Allow)
    }
}
