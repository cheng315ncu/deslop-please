pub fn retry_delay(mut attempts: u32, mut delay: u32) -> u32 {
    // Increment attempts.
    attempts += 1;
    // Increment the delay by a second because clocks have coarser precision.
    delay += 1;
    // Increment attempts.
    attempts += 1;
    attempts * delay
}
