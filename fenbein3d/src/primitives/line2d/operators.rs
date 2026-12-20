use core::fmt;

use crate::primitives::line2d::Line2D;

impl fmt::Display for Line2D {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Start:{}, End: {}", self.start, self.end)
    }
}
