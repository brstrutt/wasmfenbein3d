use std::{cell::RefCell, rc::Rc};

use fenbein3d::{
    controls::{Direction, MovementEvent},
    state::State,
};
use web_sys::{Element, Event, EventTarget, TouchEvent, wasm_bindgen::JsCast};

use super::data_action;
use crate::wasmutils;

pub fn setup(state: Rc<RefCell<State>>, canvas: web_sys::HtmlCanvasElement) {
    setup_movement_button(state.clone(), data_action::MOVE_FORWARD, Direction::Forward);
    setup_movement_button(state.clone(), data_action::MOVE_BACK, Direction::Backward);
    setup_movement_button(state.clone(), data_action::MOVE_LEFT, Direction::Left);
    setup_movement_button(state.clone(), data_action::MOVE_RIGHT, Direction::Right);
    setup_camera_touch_control(state, canvas);
}

fn setup_movement_button(
    state: Rc<RefCell<State>>,
    input_element_data_action: &'static str,
    direction: Direction,
) {
    {
        let state = state.clone();
        let direction = direction.clone();
        wasmutils::add_event_listener_with_callback(
            &mut EventTarget::from(wasmutils::window()),
            "pointerdown",
            move |event: Event| {
                if does_event_target_have_data_action(event.target(), input_element_data_action) {
                    event.prevent_default();
                    state
                        .borrow_mut()
                        .input
                        .change_direction(&direction, MovementEvent::Start);
                    event
                        .target()
                        .unwrap()
                        .dyn_into::<Element>()
                        .unwrap()
                        .class_list()
                        .toggle("active")
                        .expect(
                            "Failed to toggle the active state on one of the touchscreen buttons",
                        );
                }
            },
        );
    }
    {
        let state = state.clone();
        let direction = direction.clone();
        wasmutils::add_event_listener_with_callback(
            &mut EventTarget::from(wasmutils::window()),
            "pointerup",
            move |event: Event| {
                if does_event_target_have_data_action(event.target(), input_element_data_action) {
                    event.prevent_default();
                    state
                        .borrow_mut()
                        .input
                        .change_direction(&direction, MovementEvent::Stop);
                    event
                        .target()
                        .unwrap()
                        .dyn_into::<Element>()
                        .unwrap()
                        .class_list()
                        .toggle("active")
                        .expect(
                            "Failed to toggle the active state on one of the touchscreen buttons",
                        );
                }
            },
        );
    }
    wasmutils::add_event_listener_with_callback(
        &mut EventTarget::from(wasmutils::window()),
        "touchstart",
        move |event: Event| {
            if does_event_target_have_data_action(event.target(), input_element_data_action) {
                event.prevent_default();
                event.prevent_default();
            }
        },
    );
    wasmutils::add_event_listener_with_callback(
        &mut EventTarget::from(wasmutils::window()),
        "touchend",
        move |event: Event| {
            if does_event_target_have_data_action(event.target(), input_element_data_action) {
                event.prevent_default();
                event.prevent_default();
            }
        },
    );
}

fn does_event_target_have_data_action(
    event_target: Option<EventTarget>,
    data_action: &'static str,
) -> bool {
    if let Some(target) = event_target {
        if let Ok(element) = target.dyn_into::<Element>() {
            if let Some(element_data_action) = element.get_attribute("data-action") {
                return element_data_action == data_action;
            }
        }
    }
    false
}

fn setup_camera_touch_control(state: Rc<RefCell<State>>, canvas: web_sys::HtmlCanvasElement) {
    let cloned_state = state.clone();
    wasmutils::add_event_listener_with_callback(
        &mut EventTarget::from(canvas.clone()),
        "touchstart",
        move |e: TouchEvent| {
            e.prevent_default();
            let mut state = cloned_state.borrow_mut();

            if state.input.pointer_locked {
                let touch_points = e.target_touches();
                if touch_points.length() > 0 {
                    let touch_position = touch_points
                        .item(0)
                        .expect("Failed to get first touch point on the canvas");
                    state.input.last_canvas_touch_point =
                        Some((touch_position.screen_x(), touch_position.screen_y()));
                }
            }
        },
    );

    let cloned_state = state.clone();
    wasmutils::add_event_listener_with_callback(
        &mut EventTarget::from(canvas.clone()),
        "touchmove",
        move |e: TouchEvent| {
            e.prevent_default();
            let mut state = cloned_state.borrow_mut();
            if state.input.pointer_locked {
                const ACCELERATION: i32 = 4;

                let touch_points = e.target_touches();
                if touch_points.length() > 0 {
                    let touch_position = touch_points
                        .item(0)
                        .expect("Failed to get first touch point on the canvas");

                    if let Some(last_touch_point) = state.input.last_canvas_touch_point {
                        state.input.camera_horizontal_rotation =
                            (last_touch_point.0 - touch_position.screen_x()) * ACCELERATION;
                        state.input.camera_vertical_rotation =
                            (last_touch_point.1 - touch_position.screen_y()) * ACCELERATION * -1;
                    }

                    state.input.last_canvas_touch_point =
                        Some((touch_position.screen_x(), touch_position.screen_y()));
                }
            }
        },
    );

    let cloned_state = state.clone();
    wasmutils::add_event_listener_with_callback(
        &mut EventTarget::from(canvas),
        "touchend",
        move |e: TouchEvent| {
            e.prevent_default();
            let mut state = cloned_state.borrow_mut();
            if state.input.pointer_locked {
                state.input.last_canvas_touch_point = None;
            }
        },
    );
}
