#![allow(unused)]

//! # kane: Handy Containers

#[cfg(not(any(target_os = "linux", target_os = "android")))]
compile_error!("This crate only supports Linux kernel.");

pub mod cgroup;
pub mod container;
pub mod mount;

pub(crate) mod internal;
pub(crate) use internal::*;
