mod engine {
    pub trait Rate {
        fn rate(&self) -> u32;
    }

    pub struct Local;

    impl Rate for Local {
        fn rate(&self) -> u32 { 1 }
    }
}

use engine::Rate;

pub fn total() -> u32 { engine::Local.rate() }
