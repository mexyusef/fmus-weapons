//! Artillery weapons

/// Placeholder for artillery weapons
#[derive(Debug, Clone)]
pub struct ArtilleryWeapon {
    pub name: String,
    pub caliber_mm: f64,
    pub max_range_m: f64,
}

impl ArtilleryWeapon {
    pub fn new(name: String, caliber_mm: f64, max_range_m: f64) -> Self {
        Self { name, caliber_mm, max_range_m }
    }
}
