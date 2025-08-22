//! Non-lethal weapons

/// Placeholder for non-lethal weapons
#[derive(Debug, Clone)]
pub struct NonLethalWeapon {
    pub name: String,
    pub effect_type: String,
}

impl NonLethalWeapon {
    pub fn new(name: String, effect_type: String) -> Self {
        Self { name, effect_type }
    }
}
