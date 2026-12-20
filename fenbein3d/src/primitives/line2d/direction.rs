use crate::primitives::point2d::Point2D;

use super::Line2D;

impl Line2D {
    pub fn direction(&self) -> Point2D {
        self.end - self.start
    }
}

#[cfg(test)]
mod test {
    use approx::assert_relative_eq;

    use super::*;

    // Lazy test that just throws some numbers at the function and verifies the outputs
    #[test]
    fn test_direction_lazy() {
        let test_line = Line2D {
            start: Point2D::new(1.0, 1.0),
            end: Point2D::new(14.278, 0.185678),
        };

        let direction = test_line.direction();
        let expected = Point2D::new(13.278, -0.814322);
        assert_relative_eq!(direction.x, expected.x);
        assert_relative_eq!(direction.y, expected.y);

        let test_line = Line2D {
            start: Point2D::new(5.236, 0.156),
            end: Point2D::new(2.367, 0.185678),
        };

        let direction = test_line.direction();
        let expected = Point2D::new(-2.869, 0.029678);
        assert_relative_eq!(direction.x, expected.x);
        assert_relative_eq!(direction.y, expected.y, max_relative = 0.00000001);
    }

    // Test that direction of a line starting on the origin the endpoint unchanged
    #[test]
    fn test_direction_returns_end_when_start_is_zero() {
        let test_line = Line2D {
            start: Point2D::new(0.0, 0.0),
            end: Point2D::new(14.278, 0.185678),
        };

        let direction = test_line.direction();
        assert_relative_eq!(direction.x, test_line.end.x);
        assert_relative_eq!(direction.y, test_line.end.y);
    }
}
