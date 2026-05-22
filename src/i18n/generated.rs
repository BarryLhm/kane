#[allow(non_camel_case_types)]
#[derive(Copy, Clone)]
pub enum Lang {
    en_US,
    zh_CN,
}

pub mod en_us;
pub mod zh_cn;

impl Lang {
    pub fn gettext(self, msg: &super::Message) -> String {
        match self {
            Self::en_US => en_us::gettext(msg),
            Self::zh_CN => zh_cn::gettext(msg),
        }
        .unwrap_or_else(|| format!("{}", msg))
    }
}
