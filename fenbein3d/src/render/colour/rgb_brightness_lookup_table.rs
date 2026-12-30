use super::rgb::RGB;

/// This class exists to allow lighting within the rendering engine by looking up the RGB values that should be used for a given colour at a given brightness level
/// It is currently disabled as generating these lookup tables on load takes up some time.
/// TODO: Resurrect this implementation once we have some way to pre-process textures so these lookup tables can be generated offline rather than as part of loading

const BRIGHTNESS_FLOOR: usize = 1;
const BRIGHTNESS_STEPS: usize = BRIGHTNESS_FLOOR;
pub const BRIGHTNESS_STEPS_F64: f64 = BRIGHTNESS_STEPS as f64;
pub const MAX_BRIGHTNESS_INDEX: usize = BRIGHTNESS_STEPS - 1;

#[derive(Clone)]
pub struct RgbBrightnessLookupTable {
    pub values: [RGB; 1],
}

impl RgbBrightnessLookupTable {
    pub fn generate(max_value: &RGB) -> Self {
        let values = [max_value.clone(); BRIGHTNESS_STEPS];
        RgbBrightnessLookupTable { values }
    }

    pub fn get_rgb_from_brightness(&self, brightness: usize) -> &RGB {
        &self.values[brightness]
    }
}
