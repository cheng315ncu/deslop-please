trait Convert<T> {
    fn convert(&self) -> T;
}

struct Meters;

impl Convert<u32> for Meters {
    fn convert(&self) -> u32 { 1 }
}

impl Convert<u64> for Meters {
    fn convert(&self) -> u64 { 2 }
}

pub fn total() -> u64 {
    let small: u32 = Meters.convert();
    let large: u64 = Meters.convert();
    u64::from(small) + large
}
