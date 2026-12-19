use crate::primitives::{point2d::Point2D, ray2d::Ray2D};

#[derive(Clone)]
pub struct Camera {
    pub ray: Ray2D,
    pub height_m: f64,
    screen_width: usize,
    screen_column_rays: Vec<Ray2D>,
    fov_radians: f64,
}

impl Camera {
    pub fn new(screen_width: usize, fov_radians: f64) -> Camera {
        let central_ray = Ray2D::new(Point2D { x: 0.0, y: 0.0 }, Point2D { x: 0.0, y: 1.0 });
        Camera {
            ray: central_ray,
            height_m: 0.5,
            screen_width,
            screen_column_rays: Camera::get_rays_with_center_and_range(
                central_ray,
                screen_width,
                fov_radians,
            ),
            fov_radians,
        }
    }

    pub fn refresh_screen_rays(&mut self) {
        self.screen_column_rays =
            Camera::get_rays_with_center_and_range(self.ray, self.screen_width, self.fov_radians);
    }

    pub fn ray_for_column(&self, column: usize) -> Ray2D {
        let column = column % self.screen_width;
        self.screen_column_rays[column]
    }

    pub fn rotate(&self, angle_radians: f64) -> Camera {
        Camera {
            ray: self.ray.rotate(angle_radians),
            screen_column_rays: self.screen_column_rays.clone(),
            ..*self
        }
    }

    fn get_rays_with_center_and_range(
        central_ray: Ray2D,
        ray_count: usize,
        fov_radians: f64,
    ) -> Vec<Ray2D> {
        let mut rays = vec![central_ray; ray_count];

        let fov_step_per_ray = fov_radians / ray_count as f64;

        for ray_id in 0..ray_count {
            let ray_coord: i64 = ray_id as i64 - (ray_count as i64 / 2);
            rays[ray_id] = rays[ray_id].rotate(fov_step_per_ray * ray_coord as f64);
        }
        rays
    }
}
