use std::{cell::RefCell, rc::Rc};

use fenbein3d::{controls::MovementEvent, state::State};
use web_sys::{Event, EventTarget, KeyboardEvent, MouseEvent, TouchEvent};

use super::utils;
use crate::wasmutils;

pub fn setup(
    state: Rc<RefCell<State>>,
    canvas: web_sys::HtmlCanvasElement,
    on_mouse_capture: impl Fn() + Clone,
) {
    setup_mouse_capture_on_click(state.clone(), canvas, on_mouse_capture);
    setup_camera_mouse_control(state.clone());
    setup_keyboard_movement_controls(state);
}

fn setup_mouse_capture_on_click(
    state: Rc<RefCell<State>>,
    canvas: web_sys::HtmlCanvasElement,
    on_mouse_capture: impl Fn() + Clone,
) {
    {
        let canvas = canvas.clone();
        let state = state.clone();
        wasmutils::add_event_listener_with_callback(
            &mut EventTarget::from(canvas.clone()),
            "click",
            move |_e: Event| {
                let state = state.borrow();
                if !state.input.pointer_locked {
                    canvas.request_pointer_lock();
                }
            },
        );
    }

    {
        let canvas = canvas.clone();
        let state = state.clone();
        wasmutils::add_event_listener_with_callback(
            &mut EventTarget::from(canvas.clone()),
            "touchend",
            move |_e: TouchEvent| {
                let state = state.borrow();
                if !state.input.pointer_locked {
                    canvas.request_pointer_lock();
                }
            },
        );
    }

    wasmutils::add_event_listener_with_callback(
        &mut EventTarget::from(wasmutils::document()),
        "pointerlockchange",
        move |_e: Event| {
            let mut state = state.borrow_mut();
            state.input.pointer_locked = wasmutils::document().pointer_lock_element().is_some();
            if !state.input.pointer_locked {
                state.input.reset_movement();
            } else {
                on_mouse_capture();
            }
        },
    );
}

fn setup_camera_mouse_control(state: Rc<RefCell<State>>) {
    wasmutils::add_event_listener_with_callback(
        &mut EventTarget::from(wasmutils::document()),
        "mousemove",
        move |e: MouseEvent| {
            let mut state = state.borrow_mut();

            if state.input.pointer_locked {
                state.input.camera_horizontal_rotation += e.movement_x();
                state.input.camera_vertical_rotation -= e.movement_y();
            }
        },
    );
}

fn setup_keyboard_movement_controls(state: Rc<RefCell<State>>) {
    let cloned_state = state.clone();
    wasmutils::add_event_listener_with_callback(
        &mut EventTarget::from(wasmutils::document()),
        "keydown",
        move |e: KeyboardEvent| {
            let mut state = cloned_state.borrow_mut();
            if state.input.pointer_locked {
                state.input.sprint = e.shift_key();
                if let Some(direction) = utils::key_to_direction(e.key().as_str()) {
                    state
                        .input
                        .change_direction(&direction, MovementEvent::Start);
                }
            }
        },
    );

    let cloned_state = state.clone();
    wasmutils::add_event_listener_with_callback(
        &mut EventTarget::from(wasmutils::document()),
        "keyup",
        move |e: KeyboardEvent| {
            let mut state = cloned_state.borrow_mut();
            if state.input.pointer_locked {
                state.input.sprint = e.shift_key();
                if let Some(direction) = utils::key_to_direction(e.key().as_str()) {
                    state
                        .input
                        .change_direction(&direction, MovementEvent::Stop);
                }
            }
        },
    );
}
