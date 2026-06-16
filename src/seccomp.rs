use crate::*;

#[derive(Debug)]
pub struct SeccompRules {
    default_action: ScmpAction,
    rules: HashMap<ScmpPattern, ScmpAction>,
    no_new_privs: bool,
}

#[derive(Debug, Eq, PartialEq, Hash)]
enum ScmpPattern {
    Simple(ScmpSyscall),
    SimpleExact(ScmpSyscall),
    Conditional(ScmpSyscall, Vec<ScmpArgCompare>),
    ConditionalExact(ScmpSyscall, Vec<ScmpArgCompare>),
}

impl Default for SeccompRules {
    fn default() -> Self {
        Self::new(ScmpAction::Allow)
    }
}

impl SeccompRules {
    pub fn new(default_action: ScmpAction) -> Self {
        Self {
            default_action,
            rules: HashMap::new(),
            no_new_privs: false,
        }
    }
    // update
    pub fn no_new_privs(&mut self, value: bool) -> &mut Self {
        self.no_new_privs = value;
        self
    }
    pub fn add_rule(&mut self, syscall: ScmpSyscall, action: ScmpAction) -> &mut Self {
        self.rules.insert(ScmpPattern::Simple(syscall), action);
        self
    }
    pub fn add_rule_exact(&mut self, syscall: ScmpSyscall, action: ScmpAction) -> &mut Self {
        self.rules.insert(ScmpPattern::SimpleExact(syscall), action);
        self
    }
    pub fn add_rule_conditional(
        &mut self,
        syscall: ScmpSyscall,
        comparators: Vec<ScmpArgCompare>,
        action: ScmpAction,
    ) -> &mut Self {
        self.rules
            .insert(ScmpPattern::Conditional(syscall, comparators), action);
        self
    }
    pub fn add_rule_conditional_exact(
        &mut self,
        syscall: ScmpSyscall,
        comparators: Vec<ScmpArgCompare>,
        action: ScmpAction,
    ) -> &mut Self {
        self.rules
            .insert(ScmpPattern::ConditionalExact(syscall, comparators), action);
        self
    }
    // apply
    pub fn apply(&self) -> Result<(), SeccompError> {
        let mut ctx = ScmpFilterContext::new(self.default_action)?;
        ctx.set_ctl_nnp(self.no_new_privs)?;
        ctx.set_ctl_optimize(1)?;
        for (pattern, action) in &self.rules {
            match pattern {
                ScmpPattern::Simple(syscall) => ctx.add_rule(*action, *syscall),
                ScmpPattern::SimpleExact(syscall) => ctx.add_rule_exact(*action, *syscall),
                ScmpPattern::Conditional(syscall, comparators) => {
                    ctx.add_rule_conditional(*action, *syscall, comparators)
                }
                ScmpPattern::ConditionalExact(syscall, comparators) => {
                    ctx.add_rule_conditional_exact(*action, *syscall, comparators)
                }
            }?;
        }
        ctx.load()
    }
    // getters
    pub fn is_allowed(&self, _syscall: ScmpSyscall) {
        todo!()
    }
}

pub fn is_action_allowed(action: ScmpAction) -> bool {
    use ScmpAction::{Allow, Log, Notify, Trace};
    matches!(action, Allow | Log | Trace(_) | Notify)
}

#[macro_pub]
macro_rules! scmpcall {
    ($x : expr) => {{
        let call = ScmpSyscall::new(&$x);
        if call != libseccomp_sys::__NR_SCMP_ERROR {
            Ok(call)
        } else {
            ScmpSyscall::from_name(&$x)
        }
    }};
}
