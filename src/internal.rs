pub use std::env;
pub use std::error::Error;
pub use std::ffi::{CStr, CString, OsString};
pub use std::fs;
pub use std::fs::File;
pub use std::io::Error as IoError;
pub use std::path::{Path, PathBuf};

pub use color_print::{ceprintln, cprintln};
pub use expect_macro::expect;
pub use macro_pub::macro_pub;

pub type NoneResult = Result<(), ()>;
pub type StdResult<T> = Result<T, Box<dyn Error>>;
pub type MainResult = StdResult<()>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Percent(u8);
impl Percent {
    pub fn new(value: u8) -> Self {
        assert!(value <= 100, "Too big value for percentage: {}\n", value);
        Self(value)
    }
    pub fn get(&self) -> u8 {
        self.0
    }
}

#[macro_pub(crate)]
macro_rules! FIXME {
    ( $x: expr ) => {
        ceprintln!(
            "<r!,s>FIXME!!</>[{}:{}] <y!,s>{}</>\n",
            file!(),
            line!(),
            $x,
        );
    };
}
