use crate::*;

#[allow(non_camel_case_types)]
#[derive(Display)]
#[non_exhaustive]
pub enum Message<'a> {
    test,
    creating_container(&'a str),
    trying_to_mount_proc,
}
