//! Medium caliber ammunition (12.7mm to 40mm)

use crate::core::ammunition::{Ammunition, AmmoCharacteristics};
use crate::core::{DamageEffect, DamageType};

/// Common medium caliber ammunition types
#[derive(Debug, Clone)]
pub enum MediumCaliberAmmo {
    /// .50 BMG (12.7x99mm)
    BMG50,
    /// 14.5x114mm
    Soviet145,
    /// 20x102mm (M61 Vulcan)
    NATO20mm,
    /// 25x137mm (M242 Bushmaster)
    NATO25mm,
    /// 30x173mm (GAU-8)
    NATO30mm,
    /// 35x228mm
    NATO35mm,
    /// 40x46mm (M203 grenade)
    Grenade40mm,
}

impl MediumCaliberAmmo {
    /// Get ammunition characteristics for this caliber
    pub fn characteristics(&self) -> AmmoCharacteristics {
        match self {
            MediumCaliberAmmo::BMG50 => AmmoCharacteristics {
                name: ".50 BMG".to_string(),
                caliber_mm: 12.7,
                weight_g: 108.0,
                muzzle_velocity_mps: 928.0,
                effective_range_m: 1800.0,
                maximum_range_m: 6800.0,
                penetration_mm_at_100m: Some(25.0),
                ballistic_coefficient: 0.670,
                damage_effects: vec![
                    DamageEffect::kinetic(150.0, 25.0, 1800.0)
                ],
            },
            MediumCaliberAmmo::Soviet145 => AmmoCharacteristics {
                name: "14.5x114mm".to_string(),
                caliber_mm: 14.5,
                weight_g: 155.0,
                muzzle_velocity_mps: 1006.0,
                effective_range_m: 2000.0,
                maximum_range_m: 7000.0,
                penetration_mm_at_100m: Some(35.0),
                ballistic_coefficient: 0.720,
                damage_effects: vec![
                    DamageEffect::kinetic(200.0, 35.0, 2000.0)
                ],
            },
            MediumCaliberAmmo::NATO20mm => AmmoCharacteristics {
                name: "20x102mm".to_string(),
                caliber_mm: 20.0,
                weight_g: 250.0,
                muzzle_velocity_mps: 1030.0,
                effective_range_m: 2000.0,
                maximum_range_m: 6800.0,
                penetration_mm_at_100m: Some(40.0),
                ballistic_coefficient: 0.800,
                damage_effects: vec![
                    DamageEffect::kinetic(300.0, 40.0, 2000.0)
                ],
            },
            MediumCaliberAmmo::NATO25mm => AmmoCharacteristics {
                name: "25x137mm".to_string(),
                caliber_mm: 25.0,
                weight_g: 395.0,
                muzzle_velocity_mps: 1100.0,
                effective_range_m: 3000.0,
                maximum_range_m: 8000.0,
                penetration_mm_at_100m: Some(60.0),
                ballistic_coefficient: 0.850,
                damage_effects: vec![
                    DamageEffect::kinetic(450.0, 60.0, 3000.0)
                ],
            },
            MediumCaliberAmmo::NATO30mm => AmmoCharacteristics {
                name: "30x173mm".to_string(),
                caliber_mm: 30.0,
                weight_g: 650.0,
                muzzle_velocity_mps: 1013.0,
                effective_range_m: 4000.0,
                maximum_range_m: 9000.0,
                penetration_mm_at_100m: Some(75.0),
                ballistic_coefficient: 0.900,
                damage_effects: vec![
                    DamageEffect::kinetic(600.0, 75.0, 4000.0)
                ],
            },
            MediumCaliberAmmo::NATO35mm => AmmoCharacteristics {
                name: "35x228mm".to_string(),
                caliber_mm: 35.0,
                weight_g: 1100.0,
                muzzle_velocity_mps: 1175.0,
                effective_range_m: 4000.0,
                maximum_range_m: 10000.0,
                penetration_mm_at_100m: Some(90.0),
                ballistic_coefficient: 0.950,
                damage_effects: vec![
                    DamageEffect::kinetic(800.0, 90.0, 4000.0)
                ],
            },
            MediumCaliberAmmo::Grenade40mm => AmmoCharacteristics {
                name: "40x46mm Grenade".to_string(),
                caliber_mm: 40.0,
                weight_g: 230.0,
                muzzle_velocity_mps: 76.0,
                effective_range_m: 350.0,
                maximum_range_m: 400.0,
                penetration_mm_at_100m: None,
                ballistic_coefficient: 0.100,
                damage_effects: vec![
                    DamageEffect {
                        damage_type: DamageType::Blast,
                        severity: 0.8,
                        radius_m: 5.0,
                        duration_sec: 0.1,
                        penetration_mm: None,
                        area_m2: Some(78.5),
                        angle_degrees: None,
                    }
                ],
            },
        }
    }
}

impl Ammunition for MediumCaliberAmmo {
    fn name(&self) -> &str {
        match self {
            MediumCaliberAmmo::BMG50 => ".50 BMG",
            MediumCaliberAmmo::Soviet145 => "14.5x114mm",
            MediumCaliberAmmo::NATO20mm => "20x102mm",
            MediumCaliberAmmo::NATO25mm => "25x137mm",
            MediumCaliberAmmo::NATO30mm => "30x173mm",
            MediumCaliberAmmo::NATO35mm => "35x228mm",
            MediumCaliberAmmo::Grenade40mm => "40x46mm Grenade",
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
