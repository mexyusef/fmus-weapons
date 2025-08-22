//! Explosive ammunition and warheads

/// Placeholder for explosive ammunition
#[derive(Debug, Clone)]
pub struct ExplosiveAmmo {
    pub name: String,
}

impl ExplosiveAmmo {
    pub fn new(name: String) -> Self {
        Self { name }
    }
}
