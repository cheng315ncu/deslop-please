pub struct Ctx {
    pub v: u32,
}

pub fn draft(ctx: Ctx, pages: u32) -> u32 {
    arrange(&ctx, pages + 1)
}

fn arrange(ctx: &Ctx, pages: u32) -> u32 {
    layout(ctx, pages * 2)
}

fn layout(ctx: &Ctx, pages: u32) -> u32 {
    print(ctx, pages - 1)
}

fn print(ctx: &Ctx, pages: u32) -> u32 {
    ctx.v + pages
}
