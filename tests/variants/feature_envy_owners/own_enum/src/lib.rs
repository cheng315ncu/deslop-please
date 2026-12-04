pub enum Size { Tiny, Small, Medium, Large }

pub fn classify(n: u32) -> Size {
    if n < 10 { Size::Tiny } else if n < 100 { Size::Small } else if n < 1000 { Size::Medium } else { Size::Large }
}
