use super::colour::rgb::{RGB, WHITE};

const BRIGHTNESS_FLOOR: usize = 10;
const BRIGHTNESS_FLOOR_F64: f64 = BRIGHTNESS_FLOOR as f64;
pub const BRIGHTNESS_STEPS: usize = 10;
pub const BRIGHTNESS_STEPS_F64: f64 = BRIGHTNESS_STEPS as f64;
pub const MAX_BRIGHTNESS_INDEX: usize = BRIGHTNESS_STEPS - 1;

#[derive(Clone)]
pub struct RgbBrightnessLookupTable {
    pub values: [RGB; BRIGHTNESS_STEPS],
}

impl RgbBrightnessLookupTable {
    pub fn generate(max_value: &RGB) -> Self {
        let mut values = [WHITE; BRIGHTNESS_STEPS];

        for (index, value) in values.iter_mut().enumerate() {
            let scaling_factor = (index as f64 + BRIGHTNESS_FLOOR_F64)
                / (BRIGHTNESS_STEPS_F64 + BRIGHTNESS_FLOOR_F64);
            *value = max_value * scaling_factor;
        }

        RgbBrightnessLookupTable { values }
    }

    pub fn get_rgb_from_brightness(&self, brightness: usize) -> &RGB {
        &self.values[brightness]
    }
}
