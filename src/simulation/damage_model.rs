//! Damage modeling

/// Damage model result
#[derive(Debug, Clone)]
pub struct DamageResult {
    pub total_damage: f64,
    pub penetration_achieved: bool,
    pub secondary_effects: Vec<String>,
}

impl DamageResult {
    pub fn new(total_damage: f64, penetration_achieved: bool) -> Self {
        Self {
            total_damage,
            penetration_achieved,
            secondary_effects: Vec::new(),
        }
    }
}
