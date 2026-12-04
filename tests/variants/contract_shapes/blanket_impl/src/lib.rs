use std::fmt::Display;

trait Shout {
    fn shout(&self) -> String;
}

impl<T: Display> Shout for T {
    fn shout(&self) -> String { format!("{self}!") }
}

pub fn total() -> String { 3.shout() + &"x".shout() }
