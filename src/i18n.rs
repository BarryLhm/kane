use crate::*;

mod generated;
mod messages;

pub use generated::Lang;
pub use messages::Message;

pub static mut LANG: Lang = Lang::en_US;

#[macro_pub]
macro_rules! gettext {
    ($x: expr) => {{
        use Message::*;
        &$x
    }};
}

/// # Safety
/// not safe. being replaced by oncecell soon
pub unsafe fn setlang(lang: Lang) {
    unsafe { LANG = lang };
}

pub fn untranslated<'a>(msg: &'a Message<'a>, f: &mut Formatter) -> FmtResult {
    write!(f, "untranslated! {:?}", *msg)
}

impl<'a> Display for Message<'a> {
    fn fmt(&self, f: &mut Formatter) -> FmtResult {
        unsafe { LANG }.gettext(self, f)
    }
}
