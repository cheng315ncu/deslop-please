pub struct Header;

impl Header {
    pub fn parse(&self) -> Option<u32> {
        None
    }
}

pub fn length(header: &Header) -> u32 {
    header.parse().unwrap_or(0)
}
