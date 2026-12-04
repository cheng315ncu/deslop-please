pub(crate) trait Estimate {
    fn amount(&self) -> u32;
}

struct Price;

impl Estimate for Price {
    fn amount(&self) -> u32 { 4 }
}

pub fn total() -> u32 { Price.amount() }

#[cfg(test)]
mod tests {
    struct TestEstimate;
    impl super::Estimate for TestEstimate {
        fn amount(&self) -> u32 { 8 }
    }
}

pub trait PublicClock {
    fn now(&self) -> u32;
}
