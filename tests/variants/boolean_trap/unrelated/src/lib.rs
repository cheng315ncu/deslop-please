// Moving the declaration by a line preserves the key.
mod nested {
    fn configure(a: bool, b: bool, c: bool) -> bool {
        a && b && c
    }
    fn control(a: bool, b: bool, c: u8) -> bool {
        a && b && c > 1
    }
}
