//! Penetration mechanics

/// Penetration effect placeholder
#[derive(Debug, Clone)]
pub struct PenetrationEffect {
    pub depth_mm: f64,
    pub hole_diameter_mm: f64,
}

impl PenetrationEffect {
    pub fn new(depth_mm: f64, hole_diameter_mm: f64) -> Self {
        Self { depth_mm, hole_diameter_mm }
    }
}
