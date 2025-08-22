//! Rocket ammunition

/// Placeholder for rocket ammunition
#[derive(Debug, Clone)]
pub struct RocketAmmo {
    pub name: String,
}

impl RocketAmmo {
    pub fn new(name: String) -> Self {
        Self { name }
    }
}
