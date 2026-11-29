use crate::{
    controls::InputState,
    render::{camera::Camera, screen_buffer::ScreenBuffer},
};

pub mod stats;
pub mod textures;
pub mod world;
use world::*;

pub struct State {
    pub screen_buffer: ScreenBuffer,
    pub world: world::World,
    pub camera: Camera,
    pub input: InputState,
    pub stats: stats::Stats,
    pub selected_painting_ids: Vec<String>,
}

impl State {
    pub fn setup(screen_buffer: ScreenBuffer, world: World) -> State {
        State {
            camera: Camera::new(screen_buffer.width(), screen_buffer.height()),
            screen_buffer,
            world,
            input: InputState::setup(),
            stats: stats::Stats::new(),
            selected_painting_ids: vec![],
        }
    }

    pub fn update_selected_paintings(&mut self) {
        self.selected_painting_ids = self.input.get_items_under_cursor(&self);
    }
}
