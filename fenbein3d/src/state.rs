use crate::{controls::InputState, render::screen_buffer::ScreenBuffer};

pub mod config;
use config::*;
pub mod stats;
pub mod textures;
pub mod world;
use world::*;
pub mod camera;
use camera::*;

pub struct State {
    pub screen_buffer: ScreenBuffer,
    pub world: world::World,
    pub camera: Camera,
    pub input: InputState,
    pub stats: stats::Stats,
    pub selected_painting_ids: Vec<String>,
    pub config: Config,
}

impl State {
    pub fn setup(screen_buffer: ScreenBuffer, world: World) -> Self {
        Self::setup_with_config(screen_buffer, world, Config::default())
    }

    pub fn setup_with_config(screen_buffer: ScreenBuffer, world: World, config: Config) -> Self {
        Self {
            camera: Camera::new(
                config.camera_height_m,
                screen_buffer.width(),
                screen_buffer.height(),
                config.camera_horizontal_fov_radians,
                config.camera_vertical_fov_radians,
            ),
            screen_buffer,
            world,
            input: InputState::setup(),
            stats: stats::Stats::new(),
            selected_painting_ids: vec![],
            config,
        }
    }

    pub fn update_selected_paintings(&mut self) {
        self.selected_painting_ids = self.input.get_items_under_cursor(&self);
    }
}
