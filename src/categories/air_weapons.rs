//! Air-dropped weapons

/// Placeholder for air weapons
#[derive(Debug, Clone)]
pub struct AirWeapon {
    pub name: String,
    pub weight_kg: f64,
}

impl AirWeapon {
    pub fn new(name: String, weight_kg: f64) -> Self {
        Self { name, weight_kg }
    }
}
