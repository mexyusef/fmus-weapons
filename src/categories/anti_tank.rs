//! Anti-tank weapons

/// Placeholder for anti-tank weapons
#[derive(Debug, Clone)]
pub struct AntiTankWeapon {
    pub name: String,
    pub penetration_mm: f64,
}

impl AntiTankWeapon {
    pub fn new(name: String, penetration_mm: f64) -> Self {
        Self { name, penetration_mm }
    }
}
