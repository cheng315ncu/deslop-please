pub struct Stats { pub a: u32, pub b: u32, pub c: u32, pub d: u32 }

impl Stats {
    pub fn total(&self) -> u32 {
        self.a + self.b + self.c + self.d
    }
}

pub fn make() -> u32 { Stats { a: 1, b: 2, c: 3, d: 4 }.total() }
