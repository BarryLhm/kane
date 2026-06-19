use crate::*;

pub mod caps;
pub mod cgroup;
pub mod fs;
pub mod seccomp;

#[derive(Debug, Default)]
pub struct Security {
    pub caps: caps::Caps,
    pub fs_masks: fs::FsMasks,
    pub seccomp: seccomp::SeccompRules,
}

impl Security {
    pub fn new(root: &Path) -> Self {
        let mut ret = Self::default();
        ret.add_defaults(root);
        ret
    }
    fn add_defaults(&mut self, root: &Path) -> &mut Self {
        self.fs_masks.add_defaults(root);
        self
    }
    pub fn apply_fs(&self) -> MainResult {
        todo!()
    }
    pub fn apply(&self) -> MainResult {
        //	fs_masks.
        self.caps.apply()?;
        self.seccomp.apply()?;
        Ok(())
    }
}
