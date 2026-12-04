pub fn draft(cfg: u32, pages: u32) -> u32 {
    arrange(cfg, pages + 1)
}

fn arrange(cfg: u32, pages: u32) -> u32 {
    if pages > 10 {
        layout(cfg, pages)
    } else {
        sketch(cfg, pages)
    }
}

fn layout(cfg: u32, pages: u32) -> u32 {
    print(cfg, pages * 2)
}

fn sketch(cfg: u32, pages: u32) -> u32 {
    print(cfg, pages + 2)
}

fn print(cfg: u32, pages: u32) -> u32 {
    cfg + pages
}
