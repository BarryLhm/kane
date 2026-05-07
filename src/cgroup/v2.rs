use super::*;
use crate::*;

pub const CGROUP_V2_MOUNT: &str = constr!(CGROUP_ROOT, "/v2");

#[derive(Debug)]
pub enum Controller {
    //
}

impl Controller {
    pub fn apply(&self, limits: &Limits) -> MainResult {
        FIXME!("implement cgroup v2");
        Ok(())
    }
}

fn mount_entry() -> mount::MountEntry {
    mount::MountEntry::new(CGROUP_V2_MOUNT.into())
}

/*pub fn kill() {
format!("{}/{}", _, env!("CARGO_PKG_NAME"), )

}
*/
