use crate::*;

mod generated;
mod messages;

pub use generated::Lang;
pub use messages::Message;

pub static mut LANG: Lang = Lang::en_US;

pub fn gettext(msg: &Message) -> String {
    unsafe { LANG.gettext(msg) }
}

pub unsafe fn setlang(lang: Lang) {
    unsafe { LANG = lang };
}
