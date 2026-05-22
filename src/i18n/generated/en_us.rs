use super::super::Message::{self, *};
pub fn gettext(msg: &Message) -> Option<String> {
    match msg {
        creating_container(name) => Some(format!("Creating container named {}", name)),
        trying_to_mount_proc => Some(format!("Trying to mount /proc")),
        _ => None,
    }
}
