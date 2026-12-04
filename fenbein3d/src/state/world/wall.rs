use std::rc::Rc;

use super::painting::Painting;
use crate::{
    primitives::{line2d::Line2D, point2d::Point2D},
    render::texel_provider::TexelProvider,
};

pub struct Wall {
    pub position: Line2D,
    pub texture: Rc<Box<dyn TexelProvider>>,
    pub paintings: Vec<Painting>,
    pub height_metres: f64,
}

impl Wall {
    pub fn new(
        line: Line2D,
        texture: &Rc<Box<dyn TexelProvider>>,
        mut paintings: Vec<Painting>,
        height_metres: f64,
    ) -> Self {
        paintings.sort_by(|a, b| a.top_left_corner.y.total_cmp(&b.top_left_corner.y));
        Wall {
            position: line,
            texture: texture.clone(),
            paintings,
            height_metres,
        }
    }

    pub fn get_wall_space_x_position(&self, world_space_intersection: &Point2D) -> f64 {
        let wall = self.position;
        let intersection = world_space_intersection;

        let wall_end_relative = wall.end - wall.start;
        let inverse_wall_angle = -wall_end_relative.get_angle();
        let wall_space_intersection = (*intersection - wall.start).rotate(inverse_wall_angle);

        wall_space_intersection.y
    }

    pub fn get_paintings_in_column(&self, wall_space_x: f64) -> Vec<&Painting> {
        let mut paintings = vec![];
        for painting in self.paintings.iter() {
            if wall_space_x >= painting.top_left_corner.x
                && wall_space_x <= painting.bottom_right_corner.x
            {
                paintings.push(painting);
            }
        }
        paintings
    }
}
