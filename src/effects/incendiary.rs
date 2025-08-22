//! Incendiary effects

/// Incendiary effect placeholder
#[derive(Debug, Clone)]
pub struct IncendiaryEffect {
    pub burn_temperature_c: f64,
    pub burn_duration_s: f64,
}

impl IncendiaryEffect {
    pub fn new(burn_temperature_c: f64, burn_duration_s: f64) -> Self {
        Self { burn_temperature_c, burn_duration_s }
    }
}
