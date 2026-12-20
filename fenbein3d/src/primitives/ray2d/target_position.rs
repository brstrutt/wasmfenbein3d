use crate::primitives::{point2d::Point2D, ray2d::Ray2D};

impl Ray2D {
    pub fn target_position(&self, position: Point2D) -> Ray2D {
        Ray2D::new(self.origin, position - self.origin)
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_relative_eq;

    use super::*;

    // Test point at current destination doesn't trigger any change
    #[test]
    fn test_targeting_current_target_doesnt_change_anything() {
        let test_ray = Ray2D::new(Point2D::new(23.567, 567.23), Point2D::new(456.7789, 132.54));

        let result = test_ray.target_position(test_ray.direction + test_ray.origin);
        assert_relative_eq!(
            result.direction.x,
            test_ray.direction.x,
            max_relative = 0.00000001
        );
        assert_relative_eq!(
            result.direction.y,
            test_ray.direction.y,
            max_relative = 0.00000001
        );
    }

    // Test function doesn't modify the start
    #[test]
    fn test_origin_doesnt_change() {
        let test_ray = Ray2D::new(Point2D::new(23.567, 567.23), Point2D::new(456.7789, 132.54));

        let result = test_ray.target_position(Point2D::new(-2344.67, 0.35456));
        assert_relative_eq!(
            result.origin.x,
            test_ray.origin.x,
            max_relative = 0.00000001
        );
        assert_relative_eq!(
            result.origin.y,
            test_ray.origin.y,
            max_relative = 0.00000001
        );
    }

    // Test point at know positions results in expected ray
    #[test]
    fn test_lazy() {
        let test_ray = Ray2D::new(Point2D::new(0.0, 0.0), Point2D::new(1.0, 1.0));

        let result = test_ray.target_position(Point2D::new(-1.0, -1.0));
        assert_relative_eq!(
            result.direction.x,
            test_ray.direction.x * -1.0,
            max_relative = 0.00000001
        );
        assert_relative_eq!(
            result.direction.y,
            test_ray.direction.y * -1.0,
            max_relative = 0.00000001
        );

        // Two rays with the same origin should produce the same result when targeting the same point
        let test_ray = Ray2D::new(Point2D::new(0.0, 0.0), Point2D::new(8.3, 2.7));
        let other_test_ray = Ray2D::new(Point2D::new(0.0, 0.0), Point2D::new(-234.3, 234.9));

        let result = test_ray.target_position(Point2D::new(-1.0, -1.0));
        let other_result = other_test_ray.target_position(Point2D::new(-1.0, -1.0));
        assert_relative_eq!(
            result.direction.x,
            other_result.direction.x,
            max_relative = 0.00000001
        );
        assert_relative_eq!(
            result.direction.y,
            other_result.direction.y,
            max_relative = 0.00000001
        );
    }
}
