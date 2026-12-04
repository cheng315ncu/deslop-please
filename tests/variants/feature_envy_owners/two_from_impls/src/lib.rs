mod m;
pub struct M(pub u32);
impl From<&m::A> for M {
    fn from(x: &m::A) -> Self { M(x.a + x.b + x.c + x.d) }
}
impl From<&m::B> for M {
    fn from(x: &m::B) -> Self { M(x.a * x.b * x.c * x.d) }
}
