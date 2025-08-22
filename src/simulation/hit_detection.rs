//! Hit detection systems

/// Hit detection result
#[derive(Debug, Clone)]
pub struct HitResult {
    pub hit: bool,
    pub distance_m: f64,
    pub impact_angle_deg: f64,
}

impl HitResult {
    pub fn new(hit: bool, distance_m: f64, impact_angle_deg: f64) -> Self {
        Self { hit, distance_m, impact_angle_deg }
    }
}
