use crate::{
    render::screen_buffer::ScreenBuffer,
    state::{
        camera::Camera,
        world::{World, walls},
    },
};

pub fn get_wall_collisions<'a>(
    screen: &ScreenBuffer,
    camera: &Camera,
    world: &'a World,
) -> Vec<Option<walls::WallCollision<'a>>> {
    (0..screen.width())
        .map(|x| {
            let ray = camera.ray_for_column(x);
            world.nearest_wall_intersecting_ray(&ray)
        })
        .collect::<Vec<_>>()
}
