mod nested {
    fn configure(a: bool, b: bool) -> bool {
        a && b
    }
    fn control(a: bool, b: bool, c: u8) -> bool {
        a && b && c > 1
    }
}
