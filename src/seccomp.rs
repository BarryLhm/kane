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
    pub fn get(&self, syscall: &str) -> StdResult<Option<&ScmpAction>> {
        Ok(self.rules.get(&ScmpSyscall::from_name(syscall)?))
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
        for (&syscall, &action) in &self.rules {
            filter.add_rule(action, syscall)?;
        }
        filter.load()?;
        Ok(())
    }
    pub fn is_allowed(&self, syscall: &str) -> StdResult<bool> {
        Ok(match self.get(syscall)? {
            None => is_action_allowed(self.default_action),
            Some(&action) => is_action_allowed(action),
        })
    }
}

impl Default for SeccompRules {
    fn default() -> Self {
        Self::new(ScmpAction::Allow)
    }
}

fn is_action_allowed(action: ScmpAction) -> bool {
    use ScmpAction::{Allow, Log, Notify, Trace};
    match action {
        Allow | Log | Trace(_) | Notify => true,
        _ => false,
    }
}

impl SeccompRules {
    pub fn no_mount(&mut self) -> MainResult {
        Ok(())
    }
}
