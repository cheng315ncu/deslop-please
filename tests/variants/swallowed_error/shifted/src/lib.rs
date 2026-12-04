
pub fn bad(raw: &str) {
    let _ = raw.parse::<u32>();
}

pub fn nearest(raw: &str) -> Result<u32, std::num::ParseIntError> {
    raw.parse()
}
