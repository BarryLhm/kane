pub use std::collections::HashMap;
pub use std::env as _env;
pub use std::error::Error;
pub use std::ffi::{CStr, CString, OsString};
pub use std::fs as _fs;
pub use std::fs::File;
pub use std::io::Error as IoError;
pub use std::panic::{AssertUnwindSafe, catch_unwind};
pub use std::path::{Path, PathBuf};

pub use caps as _caps;
pub use caps::{CapSet, Capability};
pub use color_print::{ceprintln, cprintln};
pub use expect_macro::expect;
pub use macro_pub::macro_pub;

pub type NoneResult = Result<(), ()>;
pub type StdResult<T> = Result<T, Box<dyn Error>>;
pub type MainResult = StdResult<()>;

pub mod fixme;
pub mod percent;

pub use fixme::FIXME;
pub use percent::Percent;
