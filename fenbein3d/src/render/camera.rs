use crate::primitives::{point2d::Point2D, ray2d::Ray2D};

#[derive(Clone)]
pub struct Camera {
    // TODO: Maybe rename this to horizontal_ray, but it would be a breaking change to the interface and make the camera more confusing for people who don't need to care about the vertical ray...
    pub ray: Ray2D,
    pub vertical_ray: Ray2D,
    pub height_m: f64,
    screen_width: usize,
    screen_height: usize,
    screen_column_rays: Vec<Ray2D>,
    screen_row_rays: Vec<Ray2D>,
    horizontal_fov_radians: f64,
    vertical_fov_radians: f64,
}

impl Camera {
    pub fn new(
        screen_width: usize,
        screen_height: usize,
        horizontal_fov_radians: f64,
        vertical_fov_radians: f64,
    ) -> Camera {
        let camera_height = 1.0;
        let central_horizontal_ray =
            Ray2D::new(Point2D { x: 0.0, y: 0.0 }, Point2D { x: 0.0, y: 1.0 });
        let central_vertical_ray = Ray2D::new(
            Point2D {
                x: 0.0,
                y: camera_height,
            },
            Point2D { x: 1.0, y: 0.0 },
        );
        Camera {
            ray: central_horizontal_ray,
            vertical_ray: central_vertical_ray,
            height_m: camera_height,
            screen_width,
            screen_height,
            screen_column_rays: Camera::get_rays_with_center_and_range(
                central_horizontal_ray,
                screen_width,
                horizontal_fov_radians,
            ),
            screen_row_rays: Camera::get_rays_with_center_and_range(
                central_vertical_ray,
                screen_height,
                // Invert FOV so that ray index 0 is pointing UP to the ceiling, not down to the floor.
                // TODO: Figure out why we need to invert the vertical FOV but not the horizontal FOV
                -1.0 * vertical_fov_radians,
            ),
            horizontal_fov_radians,
            vertical_fov_radians,
        }
    }

    pub fn refresh_screen_rays(&mut self) {
        self.screen_column_rays = Camera::get_rays_with_center_and_range(
            self.ray,
            self.screen_width,
            self.horizontal_fov_radians,
        );
        self.screen_row_rays = Camera::get_rays_with_center_and_range(
            self.vertical_ray,
            self.screen_height,
            -1.0 * self.vertical_fov_radians,
        );
    }

    pub fn ray_for_column(&self, column: usize) -> Ray2D {
        let column = column % self.screen_width;
        self.screen_column_rays[column]
    }

    pub fn ray_for_row(&self, row: usize) -> Ray2D {
        let row = row % self.screen_height;
        self.screen_row_rays[row]
    }

    pub fn rotate(&self, angle_radians: f64) -> Camera {
        Camera {
            ray: self.ray.rotate(angle_radians),
            screen_column_rays: self.screen_column_rays.clone(),
            screen_row_rays: self.screen_row_rays.clone(),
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
