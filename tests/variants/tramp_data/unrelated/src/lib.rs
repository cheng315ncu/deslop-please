// Move the declarations below without renaming them.

pub fn draft(options: u32, pages: u32) -> u32 {
    arrange(options, pages + 1)
}

fn arrange(settings: u32, pages: u32) -> u32 {
    layout(pages * 2, settings)
}

fn layout(pages: u32, config: u32) -> u32 {
    print(config, pages)
}

fn print(config: u32, pages: u32) -> u32 {
    config + pages
}

pub fn read_first(options: u32, pages: u32) -> u32 {
    arrange(options, pages) + options
}

pub fn unresolved(options: u32, arrange: fn(u32, u32) -> u32) -> u32 {
    arrange(options, 1)
}
