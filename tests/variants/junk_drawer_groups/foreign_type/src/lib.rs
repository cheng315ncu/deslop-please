pub mod model;
pub mod geo;
pub mod first { use crate::{geo::*, model::Point}; pub fn sum(p: &Point) -> i32 { translate(p) + scale(p) + rotate(p) + mirror(p) } }
pub mod second { use crate::{geo::*, model::Point}; pub fn sum(p: &Point) -> i32 { distance(p) + midpoint(p) + norm(p) + dot(p) } }
