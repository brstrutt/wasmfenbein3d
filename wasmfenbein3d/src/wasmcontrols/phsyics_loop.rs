use crate::wasmutils;
use fenbein3d::{motion, state::State};
use std::{cell::RefCell, rc::Rc};

pub fn setup(state: Rc<RefCell<State>>) {
    setup_character_motion_loop(state.clone());
    setup_camera_motion_loop(state);
}

fn setup_character_motion_loop(state: Rc<RefCell<State>>) {
    wasmutils::run_function_every_animation_frame(move || {
        if state.try_borrow().is_ok() {
            let state = state.try_borrow_mut();
            if let Ok(mut state) = state {
                let current_time = wasmutils::now_in_ms();
                state.stats.physics_frame.last_duration_ms =
                    current_time - state.stats.physics_frame.last_time_ms;
                state.stats.physics_frame.last_time_ms = current_time;

                let time_since_last_frame_s = state.stats.physics_frame.last_duration_ms / 1000.0;

                let velocity_per_s = if state.input.sprint { 12.0 } else { 4.0 };
                let velocity = velocity_per_s * time_since_last_frame_s;

                let camera_rotation = state.camera.horizontal_ray.get_angle();
                let motion = state
                    .input
                    .get_cameraspace_movement_direction()
                    .rotate(camera_rotation)
                    * velocity;

                state.camera.horizontal_ray.origin =
                    motion::move_object(state.camera.horizontal_ray.origin, &motion, &state.world);
                state.camera.refresh_screen_rays();

                state.update_selected_paintings();
            }
        }
    });
}

fn setup_camera_motion_loop(state: Rc<RefCell<State>>) {
    wasmutils::run_function_every_animation_frame(move || {
        if state.try_borrow().is_ok() {
            let state = state.try_borrow_mut();
            if let Ok(mut state) = state {
                const ROTATION_SPEED: f64 = 0.001;

                let camera_horizontal_rotation = state.input.camera_horizontal_rotation;
                let camera_vertical_rotation = state.input.camera_vertical_rotation;

                if camera_horizontal_rotation != 0 {
                    state.camera = state
                        .camera
                        .rotate_horizontally(camera_horizontal_rotation as f64 * ROTATION_SPEED);
                }
                if camera_vertical_rotation != 0 {
                    state.camera = state
                        .camera
                        .rotate_vertically(camera_vertical_rotation as f64 * ROTATION_SPEED);
                }

                if camera_horizontal_rotation != 0 || camera_vertical_rotation != 0 {
                    state.camera.refresh_screen_rays();
                }

                if !state.input.persist_camera_rotation {
                    state.input.camera_horizontal_rotation = 0;
                    state.input.camera_vertical_rotation = 0;
                }
            }
        }
    });
}
