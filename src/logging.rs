use crate::*;

#[macro_pub]
macro_rules! log {
    ($x:expr) => {
        ceprintln!("<c!>[log] [{}:{}:{}] {}", file!(), line!(), column!(), $x)
    };
}
