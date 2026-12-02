pub fn bad(raw: &str) -> Result<u32, std::num::ParseIntError> {
    raw.parse()
}
