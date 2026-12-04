trait Rate {
    fn rate(&self) -> u32;
}

struct Local;

impl Rate for Local {
    fn rate(&self) -> u32 { 1 }
}

impl Rate for &Local {
    fn rate(&self) -> u32 { 2 }
}

impl Rate for Box<Local> {
    fn rate(&self) -> u32 { 3 }
}

pub fn total() -> u32 { Local.rate() + (&Local).rate() + Box::new(Local).rate() }
