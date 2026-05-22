use crate::*;

mod generated;
mod messages;

pub use generated::Lang;
pub use messages::Message;

static LANG: Lang = Lang::en_US;

pub fn gettext(msg: &Message) -> String {
    LANG.gettext(msg)
}
