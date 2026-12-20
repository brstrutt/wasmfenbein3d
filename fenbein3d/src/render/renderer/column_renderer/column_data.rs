use crate::{
    primitives::point2d::Point2D,
    state::world::{painting::Painting, walls::WallCollision},
};

pub struct ColumnData<'a> {
    pub wall_x_pos: f64,
    pub nearest_wall_intersection: WallCollision<'a>,
    pub paintings: Vec<&'a Painting>,
    pub distance_from_camera: f64,
}

impl<'a> ColumnData<'a> {
    pub fn init(nearest_wall_intersection: WallCollision<'a>, camera_position: &Point2D) -> Self {
        let distance_from_camera =
            Point2D::dist(camera_position, &nearest_wall_intersection.intersection);

        let wall_x_pos = nearest_wall_intersection
            .wall
            .get_wall_space_x_position(&nearest_wall_intersection.intersection);
        let paintings = nearest_wall_intersection
            .wall
            .get_paintings_in_column(wall_x_pos);

        ColumnData {
            wall_x_pos,
            nearest_wall_intersection,
            paintings,
            distance_from_camera,
        }
    }
}
