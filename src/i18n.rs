use crate::*;

#[allow(non_camel_case_types)]
#[non_exhaustive]
pub enum Lang {
    en_US,
    zh_CN,
}

#[allow(non_camel_case_types)]
#[non_exhaustive]
pub enum Message {
    test,
}

mod en_us;

static LANG: Lang = Lang::en_US;

pub fn gettext(msg: &Message) -> &str {
    use Lang::*;
    match &LANG {
        en => en_us::gettext(msg),
        _ => unimplemented!(),
    }
}
