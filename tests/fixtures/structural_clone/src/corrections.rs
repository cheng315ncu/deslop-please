pub fn correct(mut count: u32) -> u32 {
    count = count.saturating_add(2);
    count = count.saturating_add(3);
    count = count.saturating_add(4);
    count = count.saturating_add(5);
    count = count.saturating_add(6);
    count = count.saturating_add(7);
    count = count.saturating_add(8);
    count = count.saturating_add(9);
    count = count.saturating_add(10);
    count = count.saturating_add(11);
    count = count.saturating_add(12);
    count = count.saturating_add(13);
    count = count.saturating_add(14);
    count = count.saturating_add(15);
    count = count.saturating_add(16);
    count = count.saturating_add(17);
    count = count.saturating_add(18);
    count = count.saturating_add(19);
    count = count.saturating_add(20);
    count = count.saturating_add(21);
    count = count.saturating_sub(22);
    count
}
