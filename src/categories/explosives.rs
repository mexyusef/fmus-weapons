//! Explosive weapons

/// Placeholder for explosive weapons
#[derive(Debug, Clone)]
pub struct ExplosiveWeapon {
    pub name: String,
    pub explosive_weight_kg: f64,
}

impl ExplosiveWeapon {
    pub fn new(name: String, explosive_weight_kg: f64) -> Self {
        Self { name, explosive_weight_kg }
    }
}
