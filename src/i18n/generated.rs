#[allow(non_camel_case_types)]
pub enum Lang {
    en_US,
}

pub mod en_us;

impl Lang {
    pub fn gettext(&self, msg: &super::Message) -> &str {
        match self {
            Self::en_US => en_us::gettext(msg),
        }
    }
}
