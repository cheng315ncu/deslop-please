pub fn load() -> Result<u32, String> {
    Ok(1)
}

pub mod cache {
    pub fn load() -> u32 {
        1
    }

    pub fn warm() {
        let _ = load();
    }
}
