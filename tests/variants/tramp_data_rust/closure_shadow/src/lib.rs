pub fn draft(cfg: u32, xs: Vec<u32>) -> u32 {
    arrange(cfg, xs)
}

fn arrange(cfg: u32, xs: Vec<u32>) -> u32 {
    layout(cfg, xs)
}

fn layout(cfg: u32, xs: Vec<u32>) -> u32 {
    xs.iter().map(|cfg| cfg + 1).sum::<u32>() + print(cfg)
}

fn print(cfg: u32) -> u32 {
    cfg * 3
}
