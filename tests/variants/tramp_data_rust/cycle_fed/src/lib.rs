pub fn start(cfg: u32, n: u32) -> u32 {
    step_x(cfg, n)
}

fn step_x(cfg: u32, n: u32) -> u32 {
    step_y(cfg, n)
}

fn step_y(cfg: u32, n: u32) -> u32 {
    step_z(cfg, n)
}

fn step_z(cfg: u32, n: u32) -> u32 {
    if n == 0 { 0 } else { step_x(cfg, n - 1) }
}
