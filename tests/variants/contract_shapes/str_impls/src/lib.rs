trait Shout {
    fn shout(&self) -> String;
}

impl Shout for str {
    fn shout(&self) -> String { self.to_uppercase() }
}

impl Shout for [u8] {
    fn shout(&self) -> String { String::from_utf8_lossy(self).to_uppercase() }
}

pub fn total(a: &str, b: &[u8]) -> String { a.shout() + &b.shout() }
