use std::{cell::RefCell, rc::Rc};
mod controls;
mod hud;
mod textures;
mod web;

use wasmfenbein3d::state::{State, config::Config, textures::TextureLibrary, world};
use web_sys::js_sys::futures::spawn_local;

use crate::web::{access, main_canvas};

fn main() {
    console_error_panic_hook::set_once();
    wasm_logger::init(wasm_logger::Config::new(log::Level::Debug));

    let mut timing_logger = TimingLogger::new();
    log::info!("Starting up!");

    // Wrap the setup in a `spawn_local` so that we can use `.await`. This is because TextureLibrary::load is async to allow yielding to the browser during loading
    spawn_local(async move {
        let config = Config {
            highlight_width: 3,
            camera_horizontal_fov_radians: 1.1,
            ..Config::default()
        };
        let state = Rc::new(RefCell::new(State::setup_with_config(
            main_canvas::setup_screen_buffer(),
            world::World::load(
                &TextureLibrary::load(&textures::TILING_TEXTURES, &textures::TEXTURES).await,
                include_str!("./world/data.json"),
                &config,
            ),
            config,
        )));

        timing_logger.log_time("State Setup!!");

        wasmfenbein3d::wasmrender::setup(state.clone(), access::main_canvas());
        wasmfenbein3d::wasmcontrols::setup(
            state.clone(),
            access::main_canvas(),
            |id: &str| {
                controls::on_click(id);
            },
            || {
                controls::on_mouse_capture();
            },
        );

        hud::setup(state);

        timing_logger.log_time("Setup complete!");
    });
}

struct TimingLogger {
    last_call_time_ms: f64,
}

impl TimingLogger {
    pub fn new() -> TimingLogger {
        TimingLogger {
            last_call_time_ms: web::window::now_in_ms(),
        }
    }

    pub fn log_time(&mut self, msg: &str) {
        let current_time = web::window::now_in_ms();
        log::info!(
            "Time taken: {}ms, Msg: {}",
            current_time - self.last_call_time_ms,
            msg
        );
        self.last_call_time_ms = current_time;
    }
}
