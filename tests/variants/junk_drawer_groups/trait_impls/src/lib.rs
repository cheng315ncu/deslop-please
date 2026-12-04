pub mod shapes;
pub mod first {
    use crate::shapes::*;
    pub fn sum() -> u32 { A(1).area() + B(1).area() + C(1).area() + D(1).area() }
}
pub mod second {
    use crate::shapes::*;
    pub fn sum() -> u32 { E(1).area() + F(1).area() + G(1).area() + H(1).area() }
}
