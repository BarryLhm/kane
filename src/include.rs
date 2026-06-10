pub use std::collections::HashMap;
pub use std::env as _env;
pub use std::error::Error;
pub use std::ffi::{CStr, CString, OsStr, OsString};
pub use std::fmt::{Display, Error as FmtError, Formatter};
pub use std::fs::{self as _fs, File};
pub use std::io::{self, Error as IoError, Write};
pub use std::panic::{AssertUnwindSafe, catch_unwind};
pub use std::path::{Path, PathBuf};

pub use caps::{self as _caps, CapSet, Capability};
pub use color_print::{ceprintln, cprintln};
pub use const_str::concat as constr;
pub use expect_macro::expect;
pub use macro_pub::macro_pub;
pub use nix::Error as NixError;
pub use nix::mount::{MntFlags, MsFlags};
pub use nix::sched::CloneFlags;
pub use nix::unistd::AccessFlags;

pub type NoneResult = Result<(), ()>;
pub type StdError = Box<dyn Error>;
pub type StdResult<T> = Result<T, StdError>;
pub type MainResult = StdResult<()>;
pub type FmtResult = Result<(), FmtError>;
