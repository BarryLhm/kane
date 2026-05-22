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
