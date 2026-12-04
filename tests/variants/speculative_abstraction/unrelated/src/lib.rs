// A separate attribution note.
pub(crate) trait Estimate {
    fn amount(&self) -> u32;
}

struct Price;

impl Estimate for Price {
    fn amount(&self) -> u32 { 4 }
}

pub fn total() -> u32 { Price.amount() }

pub trait PublicClock {
    fn now(&self) -> u32;
}
