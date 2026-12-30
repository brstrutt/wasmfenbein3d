use fenbein3d::{render::screen_buffer::ScreenBuffer, state::State};
use std::{cell::RefCell, rc::Rc};
use web_sys::wasm_bindgen::{Clamped, JsCast};

use crate::wasmutils;

pub fn setup(state: Rc<RefCell<State>>, canvas: web_sys::HtmlCanvasElement) {
    wasmutils::run_function_every_animation_frame(move || {
        if state.try_borrow().is_ok() {
            let render_start_time = wasmutils::now_in_ms();
            fenbein3d::render::render_to_screen_buffer(&state);
            let state = state.try_borrow_mut();
            if let Ok(mut state) = state {
                copy_buffer_to_canvas(&state.screen_buffer, &canvas);
                let render_end_time = wasmutils::now_in_ms();

                state.stats.render_frame.last_duration_ms = render_end_time - render_start_time;
                state.stats.render_frame.last_time_ms = render_start_time;
            }
        }
    });
}

fn copy_buffer_to_canvas(screen_buffer: &ScreenBuffer, canvas: &web_sys::HtmlCanvasElement) {
    canvas
        .get_context("2d")
        .expect("Failed to get 2D context")
        .unwrap()
        .dyn_into::<web_sys::CanvasRenderingContext2d>()
        .expect("Failed to get 2D context even MORE")
        .put_image_data(&to_imagedata(screen_buffer), 0.0, 0.0)
        .expect("Failed to copy Screen Buffer to canvas.");
}

fn to_imagedata(screen_buffer: &ScreenBuffer) -> web_sys::ImageData {
    web_sys::ImageData::new_with_u8_clamped_array_and_sh(
        Clamped(&screen_buffer.get_pixels()),
        screen_buffer.width() as u32,
        screen_buffer.height() as u32,
    )
    .expect("couldnt convert screen_buffer to ImageDats")
}
