use crate::*;

#[derive(Debug)]
pub struct Caps {
    to_drop: CapsHashSet,
}

impl Default for Caps {
    fn default() -> Self {
        let mut ret = Self::empty();
        ret.add_to_drop(Capability::CAP_SYS_ADMIN);
        ret
    }
}

impl Caps {
    pub fn empty() -> Self {
        Self {
            to_drop: CapsHashSet::new(),
        }
    }
    pub fn add_to_drop(&mut self, cap: Capability) {
        self.to_drop.insert(cap);
    }
    pub fn apply(&self) -> MainResult {
        for cap in &self.to_drop {
            drop(*cap)?;
        }
        Ok(())
    }
}

pub fn drop(cap: Capability) -> CapsResult {
    _caps::drop(None, CapSet::Bounding, cap)
}
