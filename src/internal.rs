pub use std::collections::HashMap;
pub use std::env as _env;
pub use std::error::Error;
pub use std::ffi::{CStr, CString, OsString};
pub use std::fs::{self as _fs, File};
pub use std::io::Error as IoError;
pub use std::panic::{AssertUnwindSafe, catch_unwind};
pub use std::path::{Path, PathBuf};

pub use caps::{self as _caps, CapSet, Capability};
pub use color_print::{ceprintln, cprintln};
pub use const_str::concat as constr;
pub use expect_macro::expect;
pub use macro_pub::macro_pub;

pub type NoneResult = Result<(), ()>;
pub type StdResult<T> = Result<T, Box<dyn Error>>;
pub type MainResult = StdResult<()>;

pub static WORKDIR: &str = constr!("/dev/.", env!("CARGO_PKG_NAME"));

pub mod fixme;
pub mod percent;

pub use fixme::FIXME;
pub use percent::Percent;
