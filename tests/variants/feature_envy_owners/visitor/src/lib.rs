mod ast;
pub trait Visitor { fn visit_binary(&mut self, b: &ast::Binary) -> u32; }
pub struct Printer;
impl Visitor for Printer {
    fn visit_binary(&mut self, b: &ast::Binary) -> u32 {
        b.left + b.right * b.op - b.span
    }
}
