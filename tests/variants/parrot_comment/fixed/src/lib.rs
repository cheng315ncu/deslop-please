pub fn retry_delay(mut attempts: u32, mut delay: u32) -> u32 {
    attempts += 1;
    // Increment the delay by a second because clocks have coarser precision.
    delay += 1;
    attempts * delay
}
