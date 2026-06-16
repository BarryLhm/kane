pub use std::collections::HashMap;
pub use std::env as _env;
pub use std::error::Error;
pub use std::ffi::{CStr, CString, OsStr};
pub use std::fmt::{Display, Error as FmtError, Formatter};
pub use std::fs::{self as _fs, File};
pub use std::io::Write;
pub use std::panic::{AssertUnwindSafe, catch_unwind};
pub use std::path::{Path, PathBuf};

pub use bitflags::bitflags;
pub use caps::{self as _caps, CapSet, Capability, CapsHashSet, errors::CapsError};
pub use color_print::ceprintln;
pub use const_str::concat as constr;
pub use expect_macro::expect;
pub use libseccomp::{
    ScmpAction, ScmpArgCompare, ScmpFilterContext, ScmpSyscall, error::SeccompError,
};
pub use macro_pub::macro_pub;
pub use nix::Error as NixError;
pub use nix::mount::{MntFlags, MsFlags};
pub use nix::sys::stat::{Mode, SFlag};
pub use nix::unistd::AccessFlags;

pub type StdError = Box<dyn Error>;
pub type StdResult<T> = Result<T, StdError>;
pub type MainResult = StdResult<()>;
pub type FmtResult = Result<(), FmtError>;
pub type CapsResult = Result<(), CapsError>;
