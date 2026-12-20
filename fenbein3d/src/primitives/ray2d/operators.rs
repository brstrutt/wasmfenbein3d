use core::fmt;

use crate::primitives::ray2d::Ray2D;

impl fmt::Display for Ray2D {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Origin:{}, Direction: {}", self.origin, self.direction)
    }
}
