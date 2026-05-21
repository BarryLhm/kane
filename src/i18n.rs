use crate::*;

mod generated;
pub use generated::Lang;

static LANG: Lang = Lang::en_US;

pub fn gettext(msg: &Message) -> &str {
    LANG.gettext(msg)
}

#[allow(non_camel_case_types)]
#[non_exhaustive]
pub enum Message {
    test,
}
