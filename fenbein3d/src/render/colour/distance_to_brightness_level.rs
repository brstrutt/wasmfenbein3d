use std::cmp::min;

use super::rgb_brightness_lookup_table::{BRIGHTNESS_STEPS_F64, MAX_BRIGHTNESS_INDEX};

pub fn distance_to_brightness_level(distance: f64) -> usize {
    MAX_BRIGHTNESS_INDEX
        - min(
            (distance * BRIGHTNESS_STEPS_F64) as usize >> 4,
            MAX_BRIGHTNESS_INDEX,
        )
}
