pub trait Policy {
    fn decide(&self, a: bool, b: bool, c: bool) -> bool;
}

pub struct Strict;
pub struct Lenient;

impl Policy for Strict {
    fn decide(&self, a: bool, b: bool, c: bool) -> bool {
        a && b && c
    }
}

impl Policy for Lenient {
    fn decide(&self, a: bool, b: bool, c: bool) -> bool {
        a || b || c
    }
}
