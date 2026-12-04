pub trait Shape { fn area(&self) -> u32; }
pub struct A(pub u32);
impl Shape for A { fn area(&self) -> u32 { self.0 + 1 } }
pub struct B(pub u32);
impl Shape for B { fn area(&self) -> u32 { self.0 + 1 } }
pub struct C(pub u32);
impl Shape for C { fn area(&self) -> u32 { self.0 + 1 } }
pub struct D(pub u32);
impl Shape for D { fn area(&self) -> u32 { self.0 + 1 } }
pub struct E(pub u32);
impl Shape for E { fn area(&self) -> u32 { self.0 + 1 } }
pub struct F(pub u32);
impl Shape for F { fn area(&self) -> u32 { self.0 + 1 } }
pub struct G(pub u32);
impl Shape for G { fn area(&self) -> u32 { self.0 + 1 } }
pub struct H(pub u32);
impl Shape for H { fn area(&self) -> u32 { self.0 + 1 } }
