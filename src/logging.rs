use crate::*;

#[macro_pub]
macro_rules! log {
    ($x:expr) => {
        ceprintln!("<c!>[{}:{}:{}] {}", file!(), line!(), column!(), $x)
    };
}
