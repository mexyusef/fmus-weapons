//! Target effects from weapon impacts
//!
//! This module models the effects that weapons have on their targets,
//! including physical damage, psychological effects, and tactical impacts.

use std::fmt;

/// Effects that weapons can have on targets
#[derive(Debug, Clone, PartialEq)]
pub enum TargetEffect {
    /// Physical damage to the target
    PhysicalDamage {
        /// Amount of damage
        damage: f64,
        /// Type of damage
        damage_type: PhysicalDamageType,
        /// Area affected in square meters
        area_m2: f64,
    },
    /// Suppression effect (psychological/tactical)
    Suppression {
        /// Radius of suppression effect in meters
        radius_m: f64,
        /// Duration of suppression in seconds
        duration_sec: f64,
    },
    /// Stunning or disorientation
    Stun {
        /// Severity of stun (0.0 to 1.0)
        severity: f64,
        /// Duration in seconds
        duration_sec: f64,
    },
    /// Knockback or displacement
    Knockback {
        /// Force in Newtons
        force_n: f64,
        /// Direction in degrees
        direction_deg: f64,
    },
    /// Penetration through target
    Penetration {
        /// Depth of penetration in millimeters
        depth_mm: f64,
        /// Exit velocity if it penetrates completely
        exit_velocity_mps: Option<f64>,
    },
    /// Fragmentation within target
    InternalFragmentation {
        /// Number of fragments
        fragment_count: u32,
        /// Spread radius in millimeters
        spread_radius_mm: f64,
    },
    /// Incapacitation effect
    Incapacitation {
        /// Probability of incapacitation (0.0 to 1.0)
        probability: f64,
        /// Duration if incapacitated
        duration_sec: f64,
    },
    /// Armor degradation
    ArmorDegradation {
        /// Amount of armor value lost
        degradation: f64,
        /// Area of armor affected
        area_m2: f64,
    },
}

/// Types of physical damage
#[derive(Debug, Clone, PartialEq)]
pub enum PhysicalDamageType {
    /// Kinetic impact damage
    Kinetic,
    /// Thermal damage from heat
    Thermal,
    /// Chemical damage
    Chemical,
    /// Radiation damage
    Radiation,
    /// Electrical damage
    Electrical,
    /// Blast overpressure damage
    Blast,
    /// Fragmentation damage
    Fragmentation,
}

impl TargetEffect {
    /// Calculate the effectiveness of the effect against a target
    pub fn effectiveness_against_target(&self, target_type: TargetType) -> f64 {
        match (self, target_type) {
            (TargetEffect::PhysicalDamage { damage_type, .. }, target) => {
                match (damage_type, target) {
                    (PhysicalDamageType::Kinetic, TargetType::SoftTarget) => 1.0,
                    (PhysicalDamageType::Kinetic, TargetType::ArmoredTarget) => 0.3,
                    (PhysicalDamageType::Kinetic, TargetType::HardTarget) => 0.1,
                    (PhysicalDamageType::Blast, TargetType::SoftTarget) => 0.8,
                    (PhysicalDamageType::Blast, TargetType::ArmoredTarget) => 0.6,
                    (PhysicalDamageType::Blast, TargetType::HardTarget) => 0.4,
                    (PhysicalDamageType::Thermal, TargetType::SoftTarget) => 0.9,
                    (PhysicalDamageType::Thermal, TargetType::ArmoredTarget) => 0.2,
                    (PhysicalDamageType::Thermal, TargetType::HardTarget) => 0.1,
                    _ => 0.5, // Default effectiveness
                }
            }
            (TargetEffect::Suppression { .. }, TargetType::SoftTarget) => 1.0,
            (TargetEffect::Suppression { .. }, TargetType::ArmoredTarget) => 0.7,
            (TargetEffect::Suppression { .. }, TargetType::HardTarget) => 0.3,
            (TargetEffect::Stun { .. }, TargetType::SoftTarget) => 1.0,
            (TargetEffect::Stun { .. }, TargetType::ArmoredTarget) => 0.5,
            (TargetEffect::Stun { .. }, TargetType::HardTarget) => 0.1,
            _ => 0.5, // Default effectiveness
        }
    }

    /// Get the duration of the effect
    pub fn duration(&self) -> f64 {
        match self {
            TargetEffect::PhysicalDamage { .. } => f64::INFINITY, // Permanent
            TargetEffect::Suppression { duration_sec, .. } => *duration_sec,
            TargetEffect::Stun { duration_sec, .. } => *duration_sec,
            TargetEffect::Knockback { .. } => 1.0, // Brief
            TargetEffect::Penetration { .. } => 0.0, // Instantaneous
            TargetEffect::InternalFragmentation { .. } => 0.0, // Instantaneous
            TargetEffect::Incapacitation { duration_sec, .. } => *duration_sec,
            TargetEffect::ArmorDegradation { .. } => f64::INFINITY, // Permanent
        }
    }

    /// Check if the effect is lethal
    pub fn is_lethal(&self) -> bool {
        match self {
            TargetEffect::PhysicalDamage { damage, .. } => *damage > 100.0,
            TargetEffect::Penetration { depth_mm, .. } => *depth_mm > 50.0,
            TargetEffect::InternalFragmentation { fragment_count, .. } => *fragment_count > 10,
            TargetEffect::Incapacitation { probability, .. } => *probability > 0.8,
            _ => false,
        }
    }
}

impl fmt::Display for TargetEffect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TargetEffect::PhysicalDamage { damage, damage_type, area_m2 } => {
                write!(f, "{:?} Damage: {:.1} over {:.2} m²", damage_type, damage, area_m2)
            }
            TargetEffect::Suppression { radius_m, duration_sec } => {
                write!(f, "Suppression: {:.1}m radius for {:.1}s", radius_m, duration_sec)
            }
            TargetEffect::Stun { severity, duration_sec } => {
                write!(f, "Stun: {:.1}% severity for {:.1}s", severity * 100.0, duration_sec)
            }
            TargetEffect::Knockback { force_n, direction_deg } => {
                write!(f, "Knockback: {:.1}N at {:.1}°", force_n, direction_deg)
            }
            TargetEffect::Penetration { depth_mm, exit_velocity_mps } => {
                match exit_velocity_mps {
                    Some(vel) => write!(f, "Penetration: {:.1}mm, exit velocity {:.1} m/s", depth_mm, vel),
                    None => write!(f, "Penetration: {:.1}mm (stopped)", depth_mm),
                }
            }
            TargetEffect::InternalFragmentation { fragment_count, spread_radius_mm } => {
                write!(f, "Internal Fragmentation: {} fragments, {:.1}mm spread", fragment_count, spread_radius_mm)
            }
            TargetEffect::Incapacitation { probability, duration_sec } => {
                write!(f, "Incapacitation: {:.1}% chance for {:.1}s", probability * 100.0, duration_sec)
            }
            TargetEffect::ArmorDegradation { degradation, area_m2 } => {
                write!(f, "Armor Degradation: -{:.1} over {:.2} m²", degradation, area_m2)
            }
        }
    }
}

/// Types of targets
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TargetType {
    /// Unarmored personnel, light vehicles
    SoftTarget,
    /// Armored personnel, light armor
    ArmoredTarget,
    /// Bunkers, heavy armor, structures
    HardTarget,
}

/// Target characteristics that affect damage calculation
#[derive(Debug, Clone)]
pub struct TargetCharacteristics {
    /// Type of target
    pub target_type: TargetType,
    /// Armor thickness in millimeters
    pub armor_thickness_mm: f64,
    /// Armor type
    pub armor_type: ArmorType,
    /// Size of the target in square meters
    pub size_m2: f64,
    /// Mobility factor (0.0 = stationary, 1.0 = highly mobile)
    pub mobility: f64,
    /// Concealment factor (0.0 = fully exposed, 1.0 = fully concealed)
    pub concealment: f64,
}

/// Types of armor
#[derive(Debug, Clone, PartialEq)]
pub enum ArmorType {
    /// No armor
    None,
    /// Soft body armor (kevlar, etc.)
    SoftArmor,
    /// Hard plates (ceramic, steel)
    HardPlates,
    /// Vehicle armor (steel, composite)
    VehicleArmor,
    /// Reactive armor
    ReactiveArmor,
    /// Composite armor
    CompositeArmor,
}

impl ArmorType {
    /// Get the effectiveness multiplier against different damage types
    pub fn effectiveness_against(&self, damage_type: &PhysicalDamageType) -> f64 {
        match (self, damage_type) {
            (ArmorType::None, _) => 0.0,
            (ArmorType::SoftArmor, PhysicalDamageType::Kinetic) => 0.3,
            (ArmorType::SoftArmor, PhysicalDamageType::Fragmentation) => 0.8,
            (ArmorType::HardPlates, PhysicalDamageType::Kinetic) => 0.9,
            (ArmorType::HardPlates, PhysicalDamageType::Fragmentation) => 0.95,
            (ArmorType::VehicleArmor, PhysicalDamageType::Kinetic) => 0.8,
            (ArmorType::VehicleArmor, PhysicalDamageType::Blast) => 0.6,
            (ArmorType::ReactiveArmor, PhysicalDamageType::Kinetic) => 0.95,
            (ArmorType::CompositeArmor, PhysicalDamageType::Kinetic) => 0.85,
            (ArmorType::CompositeArmor, PhysicalDamageType::Thermal) => 0.7,
            _ => 0.5, // Default effectiveness
        }
    }
}

impl Default for TargetCharacteristics {
    fn default() -> Self {
        Self {
            target_type: TargetType::SoftTarget,
            armor_thickness_mm: 0.0,
            armor_type: ArmorType::None,
            size_m2: 1.0,
            mobility: 0.0,
            concealment: 0.0,
        }
    }
}

/// Calculate the overall effect on a target
pub fn calculate_target_effects(
    effects: &[TargetEffect],
    target: &TargetCharacteristics,
) -> TargetEffectResult {
    let mut total_damage = 0.0;
    let mut max_penetration = 0.0;
    let mut suppression_duration = 0.0;
    let mut incapacitation_probability = 0.0;

    for effect in effects {
        let effectiveness = effect.effectiveness_against_target(target.target_type);
        
        match effect {
            TargetEffect::PhysicalDamage { damage, damage_type, .. } => {
                let armor_effectiveness = target.armor_type.effectiveness_against(damage_type);
                let actual_damage = damage * effectiveness * (1.0 - armor_effectiveness);
                total_damage += actual_damage;
            }
            TargetEffect::Penetration { depth_mm, .. } => {
                let actual_penetration = depth_mm * effectiveness;
                max_penetration = max_penetration.max(actual_penetration);
            }
            TargetEffect::Suppression { duration_sec, .. } => {
                suppression_duration = suppression_duration.max(duration_sec * effectiveness);
            }
            TargetEffect::Incapacitation { probability, .. } => {
                incapacitation_probability = (incapacitation_probability + probability * effectiveness).min(1.0);
            }
            _ => {} // Handle other effects as needed
        }
    }

    TargetEffectResult {
        total_damage,
        max_penetration_mm: max_penetration,
        suppression_duration_sec: suppression_duration,
        incapacitation_probability,
        is_lethal: total_damage > 100.0 || max_penetration > target.armor_thickness_mm + 50.0,
    }
}

/// Result of target effect calculations
#[derive(Debug, Clone)]
pub struct TargetEffectResult {
    /// Total damage dealt
    pub total_damage: f64,
    /// Maximum penetration achieved
    pub max_penetration_mm: f64,
    /// Duration of suppression effect
    pub suppression_duration_sec: f64,
    /// Probability of incapacitation
    pub incapacitation_probability: f64,
    /// Whether the effect is likely lethal
    pub is_lethal: bool,
}
