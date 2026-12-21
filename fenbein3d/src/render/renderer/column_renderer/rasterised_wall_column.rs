use crate::{
    primitives::{point2d::Point2D, ray2d::Ray2D},
    state::{camera::Camera, world::walls::WallCollision},
};

pub struct RasterisedWallColumn {
    pub top_pixel: isize,
    pub bottom_pixel: isize,
    pub pixel_height_m: f64,
    pub pixels_per_meter: f64,
    pub highest_visible_point_m: f64,
}

impl RasterisedWallColumn {
    pub fn new(screen_height: isize, wall: &WallCollision, camera: &Camera) -> Self {
        let mut top_pixel = 0;
        let mut bottom_pixel = screen_height;
        let mut highest_visible_point_m = 0.0;

        // Create rays to the top and bottom of the wall from the camera
        let wall_top_ray = Ray2D::new(
            camera.vertical_ray.origin,
            Point2D::new(wall.dist, wall.wall.height_metres) - camera.vertical_ray.origin,
        );
        let wall_bottom_ray = Ray2D::new(
            camera.vertical_ray.origin,
            Point2D::new(wall.dist, 0.0) - camera.vertical_ray.origin,
        );

        // Determine the pixel coord of the top and bottom part of the screen
        let wall_top_pixel_coord = camera.row_for_ray(&wall_top_ray).unwrap_or(isize::MAX);
        let wall_bottom_pixel_coord = camera.row_for_ray(&wall_bottom_ray).unwrap_or(isize::MIN);

        // Calculate the height of a pixel on this wall, and how many pixels there are per meter of the wall
        let height_pixels = (wall_bottom_pixel_coord - wall_top_pixel_coord) as f64;
        let pixel_height_m = wall.wall.height_metres / height_pixels;
        let pixels_per_meter = height_pixels / wall.wall.height_metres;

        // Calculate the first and last pixels on the screen where the wall should be rendered
        if wall_bottom_pixel_coord < bottom_pixel && wall_bottom_pixel_coord > wall_top_pixel_coord
        {
            bottom_pixel = wall_bottom_pixel_coord.max(0).min(screen_height);
        }

        if wall_top_pixel_coord > 0 {
            top_pixel = wall_top_pixel_coord.max(0).min(screen_height);
        } else {
            // If the top of the wall is above the top of the screen, calculate the highest point of the wall that needs to be rendered
            highest_visible_point_m += -wall_top_pixel_coord as f64 * pixel_height_m;
        }

        Self {
            top_pixel,
            bottom_pixel,
            pixel_height_m,
            pixels_per_meter,
            highest_visible_point_m,
        }
    }

    pub fn screen_y_to_wall_y(&self, y: isize) -> f64 {
        (y as f64 / self.pixels_per_meter) + self.highest_visible_point_m
    }

    pub fn wall_y_to_screen_y(&self, y: f64) -> isize {
        ((y - self.highest_visible_point_m) * self.pixels_per_meter).round() as isize
    }
}
