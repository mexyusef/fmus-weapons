//! Artillery shells and projectiles

use crate::core::ammunition::{Ammunition, AmmoCharacteristics};
use crate::core::{DamageEffect, DamageType};

/// Artillery shell types
#[derive(Debug, Clone)]
pub enum ArtilleryShell {
    /// High Explosive shell
    HighExplosive,
    /// Armor Piercing shell
    ArmorPiercing,
    /// High Explosive Anti-Tank
    HEAT,
    /// Smoke shell
    Smoke,
    /// Illumination shell
    Illumination,
    /// Cluster munition
    Cluster,
}

impl ArtilleryShell {
    pub fn characteristics(&self) -> AmmoCharacteristics {
        match self {
            ArtilleryShell::HighExplosive => AmmoCharacteristics {
                name: "155mm HE Shell".to_string(),
                caliber_mm: 155.0,
                weight_g: 43000.0,
                muzzle_velocity_mps: 827.0,
                effective_range_m: 30000.0,
                maximum_range_m: 40000.0,
                penetration_mm_at_100m: None,
                ballistic_coefficient: 3.0,
                damage_effects: vec![
                    DamageEffect::explosive(5000.0, 0.0, 30000.0)
                ],
            },
            _ => AmmoCharacteristics {
                name: "Generic Shell".to_string(),
                caliber_mm: 155.0,
                weight_g: 43000.0,
                muzzle_velocity_mps: 827.0,
                effective_range_m: 30000.0,
                maximum_range_m: 40000.0,
                penetration_mm_at_100m: None,
                ballistic_coefficient: 3.0,
                damage_effects: vec![],
            },
        }
    }
}

impl Ammunition for ArtilleryShell {
    fn name(&self) -> &str {
        match self {
            ArtilleryShell::HighExplosive => "155mm HE Shell",
            ArtilleryShell::ArmorPiercing => "155mm AP Shell",
            ArtilleryShell::HEAT => "155mm HEAT Shell",
            ArtilleryShell::Smoke => "155mm Smoke Shell",
            ArtilleryShell::Illumination => "155mm Illumination Shell",
            ArtilleryShell::Cluster => "155mm Cluster Shell",
        }
    }

    fn caliber_mm(&self) -> f64 {
        self.characteristics().caliber_mm
    }

    fn weight_g(&self) -> f64 {
        self.characteristics().weight_g
    }

    fn muzzle_velocity_mps(&self) -> f64 {
        self.characteristics().muzzle_velocity_mps
    }

    fn effective_range_m(&self) -> f64 {
        self.characteristics().effective_range_m
    }

    fn maximum_range_m(&self) -> f64 {
        self.characteristics().maximum_range_m
    }

    fn ballistic_coefficient(&self) -> f64 {
        self.characteristics().ballistic_coefficient
    }

    fn damage_effects(&self) -> &[DamageEffect] {
        &[]
    }

    fn penetration_at_range(&self, _range_m: f64) -> Option<f64> {
        None
    }

    fn velocity_at_range(&self, range_m: f64) -> f64 {
        let muzzle_velocity = self.muzzle_velocity_mps();
        let bc = self.ballistic_coefficient();
        let drag_factor = (-0.0001 * range_m / bc).exp();
        muzzle_velocity * drag_factor
    }

    fn energy_at_range(&self, range_m: f64) -> f64 {
        let velocity = self.velocity_at_range(range_m);
        let mass_kg = self.weight_g() / 1000.0;
        0.5 * mass_kg * velocity * velocity
    }

    fn time_of_flight(&self, range_m: f64) -> f64 {
        let avg_velocity = (self.muzzle_velocity_mps() + self.velocity_at_range(range_m)) / 2.0;
        range_m / avg_velocity
    }
}
