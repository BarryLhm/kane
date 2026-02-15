#![allow(unused)]
pub use nix::Error as NixError;
pub use std::env;
pub use std::ffi::OsString;
pub use std::io::Error as IoError;
pub use std::os::unix::fs;
pub use std::path::{Path, PathBuf};

pub mod cgroup;
pub mod mount;
pub use mount::MountResult;

pub fn chroot(root: &Path) -> Result<(), std::io::Error> {
    fs::chroot(root)?;
    env::set_current_dir("/")?;
    Ok(())
}

pub struct Container {
    pub root: PathBuf,
    pub cmdline: Vec<String>,
}
