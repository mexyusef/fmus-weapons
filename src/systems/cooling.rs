//! Cooling systems

/// Cooling system placeholder
#[derive(Debug, Clone)]
pub struct CoolingSystem {
    pub name: String,
    pub heat_dissipation_rate: f64,
}

impl CoolingSystem {
    pub fn new(name: String, heat_dissipation_rate: f64) -> Self {
        Self { name, heat_dissipation_rate }
    }
}
