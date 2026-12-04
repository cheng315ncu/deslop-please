pub fn verbose(raw: &str) -> bool {
    raw.parse::<bool>().unwrap_or(false)
}

pub fn quiet(raw: &str) -> bool {
    match raw.parse::<bool>() {
        Ok(value) => value,
        Err(_) => false,
    }
}
