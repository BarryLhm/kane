use crate::*;

#[derive(Debug, Default)]
pub struct Caps {
    to_drop: CapsHashSet,
}

impl Caps {
    pub(super) fn add_to_drop(&mut self, cap: Capability) {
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
