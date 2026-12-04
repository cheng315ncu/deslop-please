pub fn decide(a: bool, b: bool, c: bool) -> bool {
    a && b && c
}

pub trait Policy {
    fn decide(&self, a: bool, b: bool, c: bool) -> bool {
        a || b || c
    }
}
