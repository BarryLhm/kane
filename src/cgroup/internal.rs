use super::*;

#[derive(Debug, Default)]
pub enum LimitValue<T> {
    #[default]
    Keep,
    Set(T),
    Unset,
}
pub use LimitValue::*;

#[derive(Debug, Default)]
pub enum Controller {
    V1(v1::Controller),
    V2(v2::Controller),
    Unsuppoted,
    #[default]
    Undetected,
}
pub use Controller::*;
