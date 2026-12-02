use crate::{
    render::column_data::ColumnData,
    state::{
        State,
        world::{painting::Painting, wall::WALL_HEIGHT},
    },
};
use column_renderer::ColumnRenderer;
use distance_to_brightness_level::distance_to_brightness_level;

use std::cell::RefCell;

pub mod camera;
mod colour;
mod column_data;
mod column_renderer;
mod distance_to_brightness_level;
pub mod rgb;
pub mod rgb_brightness_lookup_table;
pub mod rgb_palette;
pub mod rgbv;
mod row_renderer;
pub mod screen_buffer;
pub mod texel_provider;
pub mod texture;
pub mod tiling_texture;

pub fn render_to_screen_buffer(state: &RefCell<State>) {
    let mut state = state.borrow_mut();
    state.screen_buffer.reset_draw_history();
    render_walls(&mut state);
    render_background(&mut state);
}

fn render_background(state: &mut State) {
    let screen_buffer = &state.screen_buffer;
    let camera = state.camera.clone();
    let half_screen_height = screen_buffer.height() as f64 / 2.0;

    let half_wall_height = half_screen_height * WALL_HEIGHT;

    for y in 0..screen_buffer.height() {
        let y_relative_to_center = y as f64 - half_screen_height;
        let dist_to_floor = ((1.0 / y_relative_to_center) * half_wall_height).abs();
        let texture = if y_relative_to_center.is_sign_positive() {
            &state.world.floor
        } else {
            &state.world.ceiling
        };

        row_renderer::render_row(
            &y,
            &camera,
            dist_to_floor,
            texture.as_ref().as_ref(),
            distance_to_brightness_level(dist_to_floor),
            &mut state.screen_buffer,
        );
    }
}

fn render_walls(state: &mut State) {
    let screen_buffer = &state.screen_buffer;
    let screen_height_f64 = screen_buffer.height() as f64;

    let column_render_plans = (0..screen_buffer.width())
        .map(|x| {
            let ray = state.camera.ray_for_column(x);
            let wall_intersection = state.world.nearest_wall_intersecting_ray(&ray);

            if let Some(wall_intersection) = wall_intersection {
                let column_data = ColumnData::init(
                    wall_intersection,
                    &state.camera.ray.origin,
                    &screen_height_f64,
                );
                return Some(ColumnRenderer::init(
                    x,
                    &screen_height_f64,
                    column_data,
                    &state.screen_buffer,
                    &state.selected_painting_ids,
                ));
            }
            None
        })
        .collect::<Vec<_>>();

    for (i, plan) in column_render_plans.iter().enumerate() {
        if let Some(plan) = plan {
            // This block of code exists to allow the render_column to render a vertical highlight on the edge of paintings.
            // It works by:
            // 1. find the columns we rendered either side of the current column
            // 2. Grab the list of paintings shown in those columns
            // 3. Find the list of paintings that only exist in BOTH of those columns (a painting only on one side indicates our current column is on the edge of that painting)
            // 4. Pass this list to the column renderer, so it can highlight as appropriate
            //
            // Note: We control the width of the highlight by looking further away than just 1 column along. We check `PAINTING_HIGHLIGHT_BORDER_WIDTH` columns away instead.
            // This way the vertical highlight ends up being `PAINTING_HIGHLIGHT_BORDER_WIDTH` pixels wide, which matches the thickness of the horizontal highlight border.

            let left_border_edge_index =
                i.saturating_sub(column_renderer::PAINTING_HIGHLIGHT_BORDER_WIDTH);
            let right_border_edge_index = i
                .saturating_add(column_renderer::PAINTING_HIGHLIGHT_BORDER_WIDTH)
                .min(column_render_plans.len() - 1);

            let left_paintings = match column_render_plans
                .get(left_border_edge_index)
                .unwrap_or(&None)
            {
                None => &vec![],
                Some(plan) => &plan.column_data.paintings,
            };

            let right_paintings = match column_render_plans
                .get(right_border_edge_index)
                .unwrap_or(&None)
            {
                None => &vec![],
                Some(plan) => &plan.column_data.paintings,
            };

            let border_paintings: Vec<&Painting> = left_paintings
                .iter()
                .filter(|left| right_paintings.iter().any(|right| right.id == left.id))
                .map(|painting| *painting)
                .collect();

            plan.render_column(&mut state.screen_buffer, &border_paintings);
        }
    }
}
