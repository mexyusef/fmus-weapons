//! Stabilization systems

/// Stabilization system placeholder
#[derive(Debug, Clone)]
pub struct StabilizationSystem {
    pub name: String,
    pub stabilization_factor: f64,
}

impl StabilizationSystem {
    pub fn new(name: String, stabilization_factor: f64) -> Self {
        Self { name, stabilization_factor }
    }
}
