use crate::*;

pub use libseccomp::{ScmpAction, ScmpArch, ScmpFilterContext, ScmpSyscall};

#[derive(Debug)]
pub struct SeccompRules {
    pub default_action: ScmpAction,
    pub rules: HashMap<ScmpSyscall, ScmpAction>,
}

impl SeccompRules {
    pub fn new(default_action: ScmpAction) -> Self {
        Self {
            default_action,
            rules: HashMap::new(),
        }
    }
    pub fn get(&self, syscall: &str) -> StdResult<Option<&ScmpAction>> {
        Ok(self.rules.get(&resolve_syscall_name(syscall)?))
    }
    pub fn set(&mut self, syscall: &str, action: ScmpAction) -> StdResult<&mut Self> {
        self.rules.insert(resolve_syscall_name(syscall)?, action);
        Ok(self)
    }
    pub fn remove(&mut self, syscall: &str) -> StdResult<&mut Self> {
        self.rules.remove(&resolve_syscall_name(syscall)?);
        Ok(self)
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

pub fn is_action_allowed(action: ScmpAction) -> bool {
    use ScmpAction::{Allow, Log, Notify, Trace};
    match action {
        Allow | Log | Trace(_) | Notify => true,
        _ => false,
    }
}

pub fn resolve_syscall_name(name: &str) -> StdResult<ScmpSyscall> {
    let call = ScmpSyscall::new(name);
    if call != libseccomp_sys::__NR_SCMP_ERROR {
        Ok(call)
    } else {
        Ok(ScmpSyscall::from_name(name)?)
    }
}

impl SeccompRules {
    pub fn no_mount(&mut self) -> MainResult {
        Ok(())
    }
}
