
pub fn bad(raw: &str) -> u32 {
    raw.parse::<u32>().ok().unwrap_or(0)
}

pub fn nearest(values: &[u32]) -> u32 {
    values.first().copied().unwrap_or(0)
}
