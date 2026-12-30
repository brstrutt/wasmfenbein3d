use crate::state::State;

use std::cell::RefCell;

pub mod colour;
mod renderer;
pub mod screen_buffer;
pub mod texel_provider;

pub fn render_to_screen_buffer(state: &RefCell<State>) {
    let state = state.try_borrow_mut();
    if let Ok(mut state) = state {
        state.screen_buffer.reset_draw_history();
        renderer::render_walls(&mut state);
        renderer::render_background(&mut state);
    }
}
