// Move the declarations below without renaming them.

mod metrics;

fn local(value: u32) -> u32 {
    value * 10
}

pub fn measure(value: u32) -> u32 {
    metrics::small(value) + metrics::medium(value) + metrics::large(value) + metrics::extra(value)
}

pub fn configured_measure(value: u32) -> u32 {
    metrics::small(value) + metrics::medium(value) + metrics::large(value) + metrics::extra(value) + local(value)
}
