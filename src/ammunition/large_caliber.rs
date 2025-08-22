//! Large caliber ammunition (40mm and above)

use crate::core::ammunition::{Ammunition, AmmoCharacteristics};
use crate::core::{DamageEffect, DamageType};

/// Large caliber ammunition types
#[derive(Debug, Clone)]
pub enum LargeCaliberAmmo {
    /// 57mm cannon round
    Cannon57mm,
    /// 76mm naval gun
    Naval76mm,
    /// 105mm tank gun
    Tank105mm,
    /// 120mm tank gun
    Tank120mm,
    /// 155mm artillery
    Artillery155mm,
}

impl LargeCaliberAmmo {
    pub fn characteristics(&self) -> AmmoCharacteristics {
        match self {
            LargeCaliberAmmo::Cannon57mm => AmmoCharacteristics {
                name: "57mm Cannon".to_string(),
                caliber_mm: 57.0,
                weight_g: 2800.0,
                muzzle_velocity_mps: 1000.0,
                effective_range_m: 8000.0,
                maximum_range_m: 12000.0,
                penetration_mm_at_100m: Some(120.0),
                ballistic_coefficient: 1.2,
                damage_effects: vec![
                    DamageEffect::kinetic(1000.0, 120.0, 8000.0)
                ],
            },
            LargeCaliberAmmo::Naval76mm => AmmoCharacteristics {
                name: "76mm Naval".to_string(),
                caliber_mm: 76.0,
                weight_g: 5900.0,
                muzzle_velocity_mps: 925.0,
                effective_range_m: 15000.0,
                maximum_range_m: 20000.0,
                penetration_mm_at_100m: Some(150.0),
                ballistic_coefficient: 1.5,
                damage_effects: vec![
                    DamageEffect::kinetic(1500.0, 150.0, 15000.0)
                ],
            },
            LargeCaliberAmmo::Tank105mm => AmmoCharacteristics {
                name: "105mm Tank Gun".to_string(),
                caliber_mm: 105.0,
                weight_g: 20500.0,
                muzzle_velocity_mps: 1478.0,
                effective_range_m: 3000.0,
                maximum_range_m: 8000.0,
                penetration_mm_at_100m: Some(400.0),
                ballistic_coefficient: 2.0,
                damage_effects: vec![
                    DamageEffect::kinetic(3000.0, 400.0, 3000.0)
                ],
            },
            LargeCaliberAmmo::Tank120mm => AmmoCharacteristics {
                name: "120mm Tank Gun".to_string(),
                caliber_mm: 120.0,
                weight_g: 22300.0,
                muzzle_velocity_mps: 1670.0,
                effective_range_m: 4000.0,
                maximum_range_m: 8000.0,
                penetration_mm_at_100m: Some(500.0),
                ballistic_coefficient: 2.5,
                damage_effects: vec![
                    DamageEffect::kinetic(4000.0, 500.0, 4000.0)
                ],
            },
            LargeCaliberAmmo::Artillery155mm => AmmoCharacteristics {
                name: "155mm Artillery".to_string(),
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
        }
    }
}

impl Ammunition for LargeCaliberAmmo {
    fn name(&self) -> &str {
        match self {
            LargeCaliberAmmo::Cannon57mm => "57mm Cannon",
            LargeCaliberAmmo::Naval76mm => "76mm Naval",
            LargeCaliberAmmo::Tank105mm => "105mm Tank Gun",
            LargeCaliberAmmo::Tank120mm => "120mm Tank Gun",
            LargeCaliberAmmo::Artillery155mm => "155mm Artillery",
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

    fn penetration_at_range(&self, range_m: f64) -> Option<f64> {
        let characteristics = self.characteristics();
        characteristics.penetration_mm_at_100m.map(|pen_100m| {
            let range_factor = (100.0 / range_m).min(1.0);
            pen_100m * range_factor
        })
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
