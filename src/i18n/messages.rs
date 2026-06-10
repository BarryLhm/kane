use crate::*;

#[allow(non_camel_case_types)]
#[derive(Debug)]
#[non_exhaustive]
pub enum Message<'a> {
    // {mark}
    test,
    creating_container { name: &'a str },
    trying_to_mount_proc,
    spawning_container,
    trying_to_fork,
    waiting_for_child,
    parent_process,
    child_process,
    success,
    executing(&'a OsStr),
    detecting_runtime,
    detecting_mntns,
    detecting_caps,
    mntns_not_supported,
    caps_insufficient,
    runtime_ok,
    // {mark}
}
