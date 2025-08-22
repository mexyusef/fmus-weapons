//! Anti-aircraft weapons

/// Placeholder for anti-aircraft weapons
#[derive(Debug, Clone)]
pub struct AntiAircraftWeapon {
    pub name: String,
    pub max_altitude_m: f64,
}

impl AntiAircraftWeapon {
    pub fn new(name: String, max_altitude_m: f64) -> Self {
        Self { name, max_altitude_m }
    }
}
