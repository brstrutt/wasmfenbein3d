use crate::primitives::line2d::Line2D;

impl Line2D {
    pub fn scale_around_center(&self, scale_factor: f64) -> Line2D {
        let center = (self.start + self.end) / 2.0;
        Line2D {
            start: ((self.start - center) * scale_factor) + center,
            end: ((self.end - center) * scale_factor) + center,
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use approx::assert_relative_eq;

    use crate::primitives::point2d::Point2D;

    // Test some known hardcoded values
    #[test]
    fn test_lazy() {
        let test_line = Line2D {
            start: Point2D::new(1.0, 1.0),
            end: Point2D::new(-1.0, -1.0),
        };

        let scaled_line = test_line.scale_around_center(2.0);

        assert_relative_eq!(scaled_line.start.x, 2.0);
        assert_relative_eq!(scaled_line.start.y, 2.0);
        assert_relative_eq!(scaled_line.end.x, -2.0);
        assert_relative_eq!(scaled_line.end.y, -2.0);

        let test_line = Line2D {
            start: Point2D::new(-10.0, 10.0),
            end: Point2D::new(10.0, 10.0),
        };

        let scaled_line = test_line.scale_around_center(2.0);

        assert_relative_eq!(scaled_line.start.x, -20.0);
        assert_relative_eq!(scaled_line.start.y, 10.0);
        assert_relative_eq!(scaled_line.end.x, 20.0);
        assert_relative_eq!(scaled_line.end.y, 10.0);
    }
}
