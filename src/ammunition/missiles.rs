//! Guided missile ammunition

/// Placeholder for missile ammunition
#[derive(Debug, Clone)]
pub struct MissileAmmo {
    pub name: String,
}

impl MissileAmmo {
    pub fn new(name: String) -> Self {
        Self { name }
    }
}
