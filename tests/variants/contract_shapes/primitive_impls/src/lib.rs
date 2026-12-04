trait Weight {
    fn weight(&self) -> u32;
}

impl Weight for u32 {
    fn weight(&self) -> u32 { *self }
}

impl Weight for u64 {
    fn weight(&self) -> u32 { *self as u32 }
}

pub fn total(a: u32, b: u64) -> u32 { a.weight() + b.weight() }
