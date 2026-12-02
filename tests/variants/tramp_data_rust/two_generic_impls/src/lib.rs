pub struct Foo<T>(pub T);

impl Foo<u8> {
    pub fn run(&self, cfg: u32) -> u32 {
        first_a(cfg)
    }
}

impl Foo<u16> {
    pub fn run(&self, cfg: u32) -> u32 {
        first_b(cfg)
    }
}

fn first_a(cfg: u32) -> u32 {
    second_a(cfg)
}

fn second_a(cfg: u32) -> u32 {
    last_a(cfg)
}

fn last_a(cfg: u32) -> u32 {
    cfg * 3
}

fn first_b(cfg: u32) -> u32 {
    second_b(cfg)
}

fn second_b(cfg: u32) -> u32 {
    last_b(cfg)
}

fn last_b(cfg: u32) -> u32 {
    cfg * 5
}
