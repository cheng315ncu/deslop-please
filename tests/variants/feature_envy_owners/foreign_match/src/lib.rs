mod color;
use color::Color;
pub fn css(c: &Color) -> String {
    match c { Color::Red => "red", Color::Green => "green", Color::Blue => "blue", Color::Black => "black" }.to_uppercase()
}
