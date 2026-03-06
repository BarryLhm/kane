pub use std::collections::HashMap;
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

pub mod fixme;
pub mod percent;
pub mod posix_env_iter;

pub use fixme::FIXME;
pub use percent::Percent;
pub use posix_env_iter::PosixEnvIter;
