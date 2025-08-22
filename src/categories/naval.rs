//! Naval weapons

/// Placeholder for naval weapons
#[derive(Debug, Clone)]
pub struct NavalWeapon {
    pub name: String,
    pub caliber_mm: f64,
}

impl NavalWeapon {
    pub fn new(name: String, caliber_mm: f64) -> Self {
        Self { name, caliber_mm }
    }
}
