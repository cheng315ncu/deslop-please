pub fn first(mut x: u32) -> u32 {
    x = x.saturating_add(1);
    x = x.saturating_add(2);
    x = x.saturating_add(3);
    x = x.saturating_add(4);
    x = x.saturating_add(5);
    x = x.saturating_add(6);
    x = x.saturating_add(7);
    x = x.saturating_add(8);
    x = x.saturating_add(9);
    x = x.saturating_add(10);
    x = x.saturating_add(11);
    x = x.saturating_add(12);
    x = x.saturating_add(13);
    x = x.saturating_add(14);
    x = x.saturating_add(15);
    x = x.saturating_add(16);
    x = x.saturating_add(17);
    x = x.saturating_add(18);
    x = x.saturating_add(19);
    x = x.saturating_add(20);
    x = x.saturating_add(21);
    x = x.saturating_add(22);
    let doubled: Vec<u32> = (0..3).map(|n| n * 2).collect();
    x + doubled.len() as u32
}
