//! # kane: Handy Containers

#[cfg(not(any(target_os = "linux", target_os = "android")))]
compile_error!("This crate only supports Linux kernel.");

pub mod prelude;
pub use prelude::*;

// FIXME remove unused pub
pub mod container;
pub mod environ;
pub mod i18n;
pub mod logging;
pub mod misc;
pub mod mount;
pub mod security;

pub use container::Container;
pub use i18n::{LANG, Lang, Message, gettext, setlang};
pub use logging::log;
pub use misc::*;
pub use security::{caps, cgroup, seccomp};

pub static WORKDIR: &str = constr!("/dev/.", env!("CARGO_PKG_NAME"));
