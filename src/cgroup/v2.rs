use super::*;

pub const CGROUP_V2_MOUNT: &str = constr!(CGROUP_ROOT, "/v2");

#[derive(Debug)]
pub struct CGNodeV2 {
    pub mount: mount::MountEntry,
}

impl CGNodeV2 {
    pub fn mount_entry() -> mount::MountEntry {
        mount::MountEntry::new(CGROUP_V2_MOUNT.into()).fstype(c"cgroup2".into())
    }
    pub fn init() -> StdResult<Self> {
        let mut mount = Self::mount_entry();
        mount.mount()?;
        Ok(Self { mount })
    }
    pub fn apply(&self, _limits: &Limits) -> MainResult {
        FIXME!("implement cgroup v2");
        Ok(())
    }
}

/*pub fn kill() {
format!("{}/{}", _, env!("CARGO_PKG_NAME"), )

}
*/
