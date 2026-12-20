use crate::state::world::{painting::Painting, walls::WallCollision};

pub struct ColumnData<'a> {
    pub wall_x_pos: f64,
    pub nearest_wall_intersection: WallCollision<'a>,
    pub paintings: Vec<&'a Painting>,
    pub distance_from_camera: f64,
}
