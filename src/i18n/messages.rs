#[allow(non_camel_case_types)]
#[non_exhaustive]
pub enum Message<'a> {
    test,
    creating_container(&'a str),
}
