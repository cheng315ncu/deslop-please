fn a(v: u32) -> u32 { v + 1 }
fn b(v: u32) -> u32 { v + 2 }
fn c(v: u32) -> u32 { v + 3 }
fn d(v: u32) -> u32 { v + 4 }
pub struct Calc;
impl Calc {
    pub fn run(&self, v: u32) -> u32 { a(v) + b(v) + c(v) + d(v) }
}
