use super::Line2D;

impl Line2D {
    pub fn get_angle(&self) -> f64 {
        self.direction().get_angle()
    }
}
