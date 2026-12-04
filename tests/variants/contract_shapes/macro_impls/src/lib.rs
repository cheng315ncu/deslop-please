trait Rate {
    fn rate(&self) -> u32;
}

struct Local;
struct Remote;

macro_rules! rate {
    ($ty:ty, $value:expr) => {
        impl Rate for $ty {
            fn rate(&self) -> u32 { $value }
        }
    };
}

rate!(Local, 1);
rate!(Remote, 2);

pub fn total() -> u32 { Local.rate() + Remote.rate() }
