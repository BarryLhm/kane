#![allow(unused)]

#[cfg(not(any(target_os = "linux", target_os = "android")))]
compile_error!("This crate only supports Linux kernel.");

pub use std::env;
pub use std::error::Error;
pub use std::ffi::OsString;
pub use std::io::Error as IoError;
pub use std::os::unix::fs;
pub use std::path::{Path, PathBuf};

pub use expect_macro::expect;

pub mod cgroup;
pub mod container;
pub mod mount;

pub use container::Container;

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
