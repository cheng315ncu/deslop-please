pub fn draft(cfg: u32, pages: u32) -> u32 {
    println!("{cfg}");
    arrange(cfg, pages)
}

fn arrange(cfg: u32, pages: u32) -> u32 {
    layout(cfg, pages)
}

fn layout(cfg: u32, pages: u32) -> u32 {
    print(cfg, pages)
}

fn print(cfg: u32, pages: u32) -> u32 {
    cfg + pages
}
