use std::f64::consts::PI;

use crate::primitives::{line2d::Line2D, point2d::Point2D, ray2d::Ray2D};

#[derive(Clone)]
pub struct Camera {
    pub horizontal_ray: Ray2D,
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
        camera_height: f64,
        screen_width: usize,
        screen_height: usize,
        horizontal_fov_radians: f64,
        vertical_fov_radians: f64,
    ) -> Camera {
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
            horizontal_ray: central_horizontal_ray,
            vertical_ray: central_vertical_ray,
            height_m: camera_height,
            screen_width,
            screen_height,
            screen_column_rays: Camera::calculate_camera_plane_rays(
                central_horizontal_ray,
                screen_width,
                horizontal_fov_radians,
            ),
            screen_row_rays: Camera::calculate_camera_plane_rays(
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
        self.screen_column_rays = Camera::calculate_camera_plane_rays(
            self.horizontal_ray,
            self.screen_width,
            self.horizontal_fov_radians,
        );
        self.screen_row_rays = Camera::calculate_camera_plane_rays(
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

    pub fn row_for_ray(&self, ray: &Ray2D) -> Option<isize> {
        // Calculate the line representing the camera plane
        let camera_plane_first_ray = self.screen_row_rays[0];
        let camera_plane_last_ray = self.screen_row_rays[self.screen_height - 1];
        let relative_camera_plane = Line2D {
            start: camera_plane_first_ray.origin + camera_plane_first_ray.direction,
            end: camera_plane_last_ray.origin + camera_plane_last_ray.direction,
        };

        // Extend the line in both directions so we can detect collisions outside the bounds of the camera
        let stretched_plane = relative_camera_plane.scale_around_center(1_000_000.0);

        let collision = ray.intersection(&stretched_plane);
        if let Some(collision) = collision {
            let plane_length = relative_camera_plane.length();
            let pixel_length = plane_length / self.screen_height as f64;
            let length_along_camera_plane = Line2D {
                start: collision,
                end: relative_camera_plane.start,
            }
            .length();
            let pixel_distance_to_camera_plane_origin = length_along_camera_plane / pixel_length;

            let absolute_pixel_dist = pixel_distance_to_camera_plane_origin as isize;

            // Figure out if our collision is inside the bounds of the camera plane, or if it is outside
            // If it is outside (specifically BEFORE the camera plane origin) we need to make the pixel count negative to represent this
            let collision_relative_to_plane_origin = collision - relative_camera_plane.start;
            let collision_rotated_onto_plane = collision_relative_to_plane_origin
                .rotate(-1.0 * relative_camera_plane.direction().get_angle());
            if collision_rotated_onto_plane.y > 0.0 {
                Some(absolute_pixel_dist)
            } else {
                Some(-1 * absolute_pixel_dist)
            }
        } else {
            None
        }
    }

    pub fn rotate_horizontally(&self, angle_radians: f64) -> Camera {
        Camera {
            horizontal_ray: self.horizontal_ray.rotate(angle_radians),
            screen_column_rays: self.screen_column_rays.clone(),
            screen_row_rays: self.screen_row_rays.clone(),
            ..*self
        }
    }

    pub fn rotate_vertically(&self, angle_radians: f64) -> Camera {
        let rotated_vertical = self.vertical_ray.rotate(angle_radians);
        let half_fov = self.vertical_fov_radians / 2.0;
        let rotated_vertical_angle_to_x_axis =
            rotated_vertical.direction.get_angle().abs() - (PI / 2.0);

        Camera {
            vertical_ray: if rotated_vertical_angle_to_x_axis.abs() < half_fov {
                rotated_vertical
            } else {
                self.vertical_ray
            },
            screen_column_rays: self.screen_column_rays.clone(),
            screen_row_rays: self.screen_row_rays.clone(),
            ..*self
        }
    }

    fn calculate_camera_plane_rays(
        central_ray: Ray2D,
        ray_count: usize,
        fov_radians: f64,
    ) -> Vec<Ray2D> {
        let half_fov = fov_radians / 2.0;

        let mut rays = vec![central_ray; ray_count];
        let last_ray_index = ray_count - 1;

        rays[0] = central_ray.rotate(-1.0 * half_fov);
        rays[last_ray_index] = central_ray.rotate(half_fov);

        let relative_camera_plane = Line2D {
            start: rays[0].direction,
            end: rays[last_ray_index].direction,
        };

        let camera_plane_direction = relative_camera_plane.direction();
        let pixel_length = camera_plane_direction.length() / ray_count as f64;
        let pixel_step = camera_plane_direction.normalise() * pixel_length;
        let mut target_pixel = relative_camera_plane.start + central_ray.origin;

        for ray_id in 1..ray_count - 1 {
            rays[ray_id] = rays[ray_id].target_position(target_pixel);
            target_pixel += pixel_step;
        }
        rays
    }
}
