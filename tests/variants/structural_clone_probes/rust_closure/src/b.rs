pub fn second(mut y: u32) -> u32 {
    y = y.saturating_add(1);
    y = y.saturating_add(2);
    y = y.saturating_add(3);
    y = y.saturating_add(4);
    y = y.saturating_add(5);
    y = y.saturating_add(6);
    y = y.saturating_add(7);
    y = y.saturating_add(8);
    y = y.saturating_add(9);
    y = y.saturating_add(10);
    y = y.saturating_add(11);
    y = y.saturating_add(12);
    y = y.saturating_add(13);
    y = y.saturating_add(14);
    y = y.saturating_add(15);
    y = y.saturating_add(16);
    y = y.saturating_add(17);
    y = y.saturating_add(18);
    y = y.saturating_add(19);
    y = y.saturating_add(20);
    y = y.saturating_add(21);
    y = y.saturating_add(22);
    let doubled: Vec<u32> = (0..3).map(|n| n * 2).collect();
    y + doubled.len() as u32
}
