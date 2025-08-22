//! Targeting systems

/// Targeting system placeholder
#[derive(Debug, Clone)]
pub struct TargetingSystem {
    pub name: String,
    pub acquisition_time_s: f64,
    pub tracking_accuracy: f64,
}

impl TargetingSystem {
    pub fn new(name: String) -> Self {
        Self {
            name,
            acquisition_time_s: 1.0,
            tracking_accuracy: 0.9,
        }
    }
}
