//! Radiation effects

/// Radiation effect placeholder
#[derive(Debug, Clone)]
pub struct RadiationEffect {
    pub dose_rate_sv_h: f64,
    pub contamination_radius_m: f64,
}

impl RadiationEffect {
    pub fn new(dose_rate_sv_h: f64, contamination_radius_m: f64) -> Self {
        Self { dose_rate_sv_h, contamination_radius_m }
    }
}
