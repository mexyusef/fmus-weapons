//! Small caliber ammunition (up to 12.7mm)

use crate::core::ammunition::{Ammunition, AmmoCharacteristics};
use crate::core::{DamageEffect, DamageType};

/// Common small caliber ammunition types
#[derive(Debug, Clone)]
pub enum SmallCaliberAmmo {
    /// 5.56x45mm NATO
    NATO556,
    /// 7.62x51mm NATO
    NATO762,
    /// 7.62x39mm (AK-47)
    Soviet762x39,
    /// 9x19mm Parabellum
    Parabellum9mm,
    /// .45 ACP
    ACP45,
    /// .40 S&W
    SW40,
    /// .380 ACP
    ACP380,
    /// .22 LR
    LR22,
    /// 5.45x39mm (AK-74)
    Soviet545x39,
    /// .308 Winchester
    Winchester308,
    /// .300 Blackout
    Blackout300,
    /// 6.5 Creedmoor
    Creedmoor65,
}

impl SmallCaliberAmmo {
    /// Get ammunition characteristics for this caliber
    pub fn characteristics(&self) -> AmmoCharacteristics {
        match self {
            SmallCaliberAmmo::NATO556 => AmmoCharacteristics {
                name: "5.56x45mm NATO".to_string(),
                caliber_mm: 5.56,
                weight_g: 12.31,
                muzzle_velocity_mps: 940.0,
                effective_range_m: 500.0,
                maximum_range_m: 3600.0,
                penetration_mm_at_100m: Some(3.0),
                ballistic_coefficient: 0.151,
                damage_effects: vec![
                    DamageEffect::kinetic(55.0, 3.0, 500.0)
                ],
            },
            SmallCaliberAmmo::NATO762 => AmmoCharacteristics {
                name: "7.62x51mm NATO".to_string(),
                caliber_mm: 7.62,
                weight_g: 25.4,
                muzzle_velocity_mps: 838.0,
                effective_range_m: 800.0,
                maximum_range_m: 4600.0,
                penetration_mm_at_100m: Some(8.0),
                ballistic_coefficient: 0.243,
                damage_effects: vec![
                    DamageEffect::kinetic(80.0, 8.0, 800.0)
                ],
            },
            SmallCaliberAmmo::Soviet762x39 => AmmoCharacteristics {
                name: "7.62x39mm".to_string(),
                caliber_mm: 7.62,
                weight_g: 16.2,
                muzzle_velocity_mps: 715.0,
                effective_range_m: 400.0,
                maximum_range_m: 3000.0,
                penetration_mm_at_100m: Some(6.0),
                ballistic_coefficient: 0.295,
                damage_effects: vec![
                    DamageEffect::kinetic(70.0, 6.0, 400.0)
                ],
            },
            SmallCaliberAmmo::Parabellum9mm => AmmoCharacteristics {
                name: "9x19mm Parabellum".to_string(),
                caliber_mm: 9.0,
                weight_g: 8.0,
                muzzle_velocity_mps: 350.0,
                effective_range_m: 50.0,
                maximum_range_m: 1800.0,
                penetration_mm_at_100m: Some(1.5),
                ballistic_coefficient: 0.165,
                damage_effects: vec![
                    DamageEffect::kinetic(35.0, 1.5, 50.0)
                ],
            },
            SmallCaliberAmmo::ACP45 => AmmoCharacteristics {
                name: ".45 ACP".to_string(),
                caliber_mm: 11.43,
                weight_g: 15.0,
                muzzle_velocity_mps: 253.0,
                effective_range_m: 50.0,
                maximum_range_m: 1500.0,
                penetration_mm_at_100m: Some(2.0),
                ballistic_coefficient: 0.162,
                damage_effects: vec![
                    DamageEffect::kinetic(45.0, 2.0, 50.0)
                ],
            },
            SmallCaliberAmmo::SW40 => AmmoCharacteristics {
                name: ".40 S&W".to_string(),
                caliber_mm: 10.16,
                weight_g: 11.7,
                muzzle_velocity_mps: 312.0,
                effective_range_m: 50.0,
                maximum_range_m: 1600.0,
                penetration_mm_at_100m: Some(1.8),
                ballistic_coefficient: 0.155,
                damage_effects: vec![
                    DamageEffect::kinetic(40.0, 1.8, 50.0)
                ],
            },
            SmallCaliberAmmo::ACP380 => AmmoCharacteristics {
                name: ".380 ACP".to_string(),
                caliber_mm: 9.0,
                weight_g: 6.2,
                muzzle_velocity_mps: 290.0,
                effective_range_m: 25.0,
                maximum_range_m: 1400.0,
                penetration_mm_at_100m: Some(1.0),
                ballistic_coefficient: 0.128,
                damage_effects: vec![
                    DamageEffect::kinetic(25.0, 1.0, 25.0)
                ],
            },
            SmallCaliberAmmo::LR22 => AmmoCharacteristics {
                name: ".22 LR".to_string(),
                caliber_mm: 5.6,
                weight_g: 2.6,
                muzzle_velocity_mps: 320.0,
                effective_range_m: 100.0,
                maximum_range_m: 1500.0,
                penetration_mm_at_100m: Some(0.5),
                ballistic_coefficient: 0.125,
                damage_effects: vec![
                    DamageEffect::kinetic(15.0, 0.5, 100.0)
                ],
            },
            SmallCaliberAmmo::Soviet545x39 => AmmoCharacteristics {
                name: "5.45x39mm".to_string(),
                caliber_mm: 5.45,
                weight_g: 10.2,
                muzzle_velocity_mps: 880.0,
                effective_range_m: 500.0,
                maximum_range_m: 3150.0,
                penetration_mm_at_100m: Some(2.8),
                ballistic_coefficient: 0.168,
                damage_effects: vec![
                    DamageEffect::kinetic(50.0, 2.8, 500.0)
                ],
            },
            SmallCaliberAmmo::Winchester308 => AmmoCharacteristics {
                name: ".308 Winchester".to_string(),
                caliber_mm: 7.62,
                weight_g: 24.3,
                muzzle_velocity_mps: 853.0,
                effective_range_m: 800.0,
                maximum_range_m: 4600.0,
                penetration_mm_at_100m: Some(7.5),
                ballistic_coefficient: 0.248,
                damage_effects: vec![
                    DamageEffect::kinetic(78.0, 7.5, 800.0)
                ],
            },
            SmallCaliberAmmo::Blackout300 => AmmoCharacteristics {
                name: ".300 Blackout".to_string(),
                caliber_mm: 7.62,
                weight_g: 19.4,
                muzzle_velocity_mps: 700.0,
                effective_range_m: 300.0,
                maximum_range_m: 2200.0,
                penetration_mm_at_100m: Some(5.0),
                ballistic_coefficient: 0.200,
                damage_effects: vec![
                    DamageEffect::kinetic(65.0, 5.0, 300.0)
                ],
            },
            SmallCaliberAmmo::Creedmoor65 => AmmoCharacteristics {
                name: "6.5 Creedmoor".to_string(),
                caliber_mm: 6.5,
                weight_g: 20.7,
                muzzle_velocity_mps: 838.0,
                effective_range_m: 1000.0,
                maximum_range_m: 4500.0,
                penetration_mm_at_100m: Some(6.5),
                ballistic_coefficient: 0.264,
                damage_effects: vec![
                    DamageEffect::kinetic(75.0, 6.5, 1000.0)
                ],
            },
        }
    }
}

impl Ammunition for SmallCaliberAmmo {
    fn name(&self) -> &str {
        match self {
            SmallCaliberAmmo::NATO556 => "5.56x45mm NATO",
            SmallCaliberAmmo::NATO762 => "7.62x51mm NATO",
            SmallCaliberAmmo::Soviet762x39 => "7.62x39mm",
            SmallCaliberAmmo::Parabellum9mm => "9x19mm Parabellum",
            SmallCaliberAmmo::ACP45 => ".45 ACP",
            SmallCaliberAmmo::SW40 => ".40 S&W",
            SmallCaliberAmmo::ACP380 => ".380 ACP",
            SmallCaliberAmmo::LR22 => ".22 LR",
            SmallCaliberAmmo::Soviet545x39 => "5.45x39mm",
            SmallCaliberAmmo::Winchester308 => ".308 Winchester",
            SmallCaliberAmmo::Blackout300 => ".300 Blackout",
            SmallCaliberAmmo::Creedmoor65 => "6.5 Creedmoor",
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
        // This is a simplified implementation
        // In a real implementation, we'd store the effects
        &[]
    }

    fn penetration_at_range(&self, range_m: f64) -> Option<f64> {
        let characteristics = self.characteristics();
        characteristics.penetration_mm_at_100m.map(|pen_100m| {
            // Simple penetration degradation model
            let range_factor = (100.0 / range_m).min(1.0);
            pen_100m * range_factor
        })
    }

    fn velocity_at_range(&self, range_m: f64) -> f64 {
        let muzzle_velocity = self.muzzle_velocity_mps();
        let bc = self.ballistic_coefficient();
        
        // Simplified ballistic calculation
        // In reality, this would use more complex atmospheric models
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
