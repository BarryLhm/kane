use super::super::Message::{self, *};
pub fn gettext(msg: &Message) -> String {
    match msg {
        creating_container(name) => format!("Creating container named {}", name),
        _ => "Untranslated".to_string(),
    }
}
