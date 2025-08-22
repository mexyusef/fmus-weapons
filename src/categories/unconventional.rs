//! Unconventional weapons

/// Placeholder for unconventional weapons
#[derive(Debug, Clone)]
pub struct UnconventionalWeapon {
    pub name: String,
    pub classification: String,
}

impl UnconventionalWeapon {
    pub fn new(name: String, classification: String) -> Self {
        Self { name, classification }
    }
}
