//! Ammunition trait and related types

use std::fmt::{Debug, Display};

/// Standard ammunition calibers
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Caliber {
    /// 9x19mm Parabellum (common pistol caliber)
    NATO9mm,
    /// .45 ACP
    ACP45,
    /// 5.56x45mm NATO (standard NATO rifle caliber)
    NATO556,
    /// 7.62x39mm (AK-47 caliber)
    Soviet762x39,
    /// 7.62x51mm NATO
    NATO762,
    /// 7.62x54mmR (common Russian caliber)
    Russian762x54R,
    /// .50 BMG (12.7x99mm NATO)
    BMG50,
    /// 12.7x108mm (Russian heavy machine gun)
    Russian127x108,
    /// 14.5x114mm (Russian anti-material)
    Russian145x114,
    /// 20mm
    mm20,
    /// 25mm
    mm25,
    /// 30mm
    mm30,
    /// 40mm (grenade launcher)
    mm40,
    /// 60mm (mortar)
    mm60,
    /// 81mm (mortar)
    mm81,
    /// 105mm (common artillery caliber)
    mm105,
    /// 120mm (tank gun, mortar)
    mm120,
    /// 125mm (Russian tank gun)
    mm125,
    /// 152mm (Russian artillery)
    mm152,
    /// 155mm (NATO artillery)
    mm155,
    /// 203mm (heavy artillery)
    mm203,
    /// 12 Gauge (shotgun)
    Gauge12,
    /// 20 Gauge (shotgun)
    Gauge20,
    /// Other caliber
    Other(String),
}

impl Display for Caliber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Caliber::NATO9mm => write!(f, "9x19mm NATO"),
            Caliber::ACP45 => write!(f, ".45 ACP"),
            Caliber::NATO556 => write!(f, "5.56x45mm NATO"),
            Caliber::Soviet762x39 => write!(f, "7.62x39mm"),
            Caliber::NATO762 => write!(f, "7.62x51mm NATO"),
            Caliber::Russian762x54R => write!(f, "7.62x54mmR"),
            Caliber::BMG50 => write!(f, ".50 BMG (12.7x99mm)"),
            Caliber::Russian127x108 => write!(f, "12.7x108mm"),
            Caliber::Russian145x114 => write!(f, "14.5x114mm"),
            Caliber::mm20 => write!(f, "20mm"),
            Caliber::mm25 => write!(f, "25mm"),
            Caliber::mm30 => write!(f, "30mm"),
            Caliber::mm40 => write!(f, "40mm"),
            Caliber::mm60 => write!(f, "60mm"),
            Caliber::mm81 => write!(f, "81mm"),
            Caliber::mm105 => write!(f, "105mm"),
            Caliber::mm120 => write!(f, "120mm"),
            Caliber::mm125 => write!(f, "125mm"),
            Caliber::mm152 => write!(f, "152mm"),
            Caliber::mm155 => write!(f, "155mm"),
            Caliber::mm203 => write!(f, "203mm"),
            Caliber::Gauge12 => write!(f, "12 Gauge"),
            Caliber::Gauge20 => write!(f, "20 Gauge"),
            Caliber::Other(custom) => write!(f, "{}", custom),
        }
    }
}

// AmmoType enum moved to core/ammunition.rs to avoid duplication

/// Ammunition stats
#[derive(Debug, Clone)]
pub struct AmmoStats {
    /// Weight of a single round in grams
    pub weight_g: f64,
    /// Muzzle velocity in meters per second
    pub muzzle_velocity_mps: f64,
    /// Kinetic energy in joules
    pub energy_j: f64,
    /// Penetration capability in millimeters of RHA
    pub penetration_mm: Option<f64>,
    /// Effective range in meters
    pub effective_range_m: f64,
    /// Explosive content in grams
    pub explosive_content_g: Option<f64>,
    /// Accuracy factor (0.0 to 1.0)
    pub accuracy: f64,
    /// Ballistic coefficient
    pub ballistic_coefficient: Option<f64>,
    /// Sectional density
    pub sectional_density: Option<f64>,
    /// Terminal performance rating (0.0 to 1.0)
    pub terminal_performance: f64,
}

/// Explosive content information
#[derive(Debug, Clone)]
pub struct ExplosiveContent {
    /// Weight of explosive in grams
    pub weight_g: f64,
    /// Type of explosive
    pub explosive_type: String,
    /// TNT equivalent factor
    pub tnt_equivalent: f64,
    /// Detonation velocity in meters per second
    pub detonation_velocity_mps: f64,
}

/// Legacy ammunition trait - use crate::core::ammunition::Ammunition instead
/// This trait is kept for compatibility but should not be used for new implementations

/// For armor-piercing ammunition
pub trait ArmorPiercing {
    /// Get penetration capability in millimeters of RHA
    fn penetration_mm(&self) -> f64;

    /// Calculate penetration at a specific distance
    fn penetration_at_distance(&self, distance_m: f64) -> f64;

    /// Get penetration angle effectiveness (0.0 to 1.0)
    fn angle_effectiveness(&self) -> f64;

    /// Calculate if the round can penetrate specific armor
    fn can_penetrate(&self, armor_thickness_mm: f64, armor_type: &str, angle_degrees: f64) -> bool;
}

/// For explosive ammunition
pub trait ExplosiveAmmo {
    /// Get the explosive yield in TNT equivalent
    fn explosive_yield_kg(&self) -> f64;

    /// Get the blast radius in meters
    fn blast_radius_m(&self) -> f64;

    /// Get the fragmentation radius in meters
    fn fragmentation_radius_m(&self) -> f64;

    /// Get the number of fragments
    fn fragment_count(&self) -> Option<u32>;

    /// Calculate damage at a specific distance from the blast center
    fn calculate_damage_at_distance(&self, distance_m: f64) -> f64;
}

/// For tracer ammunition
pub trait Tracer {
    /// Get the tracer burn time in seconds
    fn burn_time_sec(&self) -> f64;

    /// Get the tracer color
    fn color(&self) -> &str;

    /// Get the visibility rating (0.0 to 1.0)
    fn visibility(&self) -> f64;

    /// Get the burnout distance in meters
    fn burnout_distance_m(&self) -> f64;
}

/// For guided ammunition
pub trait GuidedAmmo {
    /// Get the guidance type
    fn guidance_type(&self) -> &str;

    /// Get the maximum lock range in meters
    fn max_lock_range_m(&self) -> f64;

    /// Get the accuracy in CEP (Circular Error Probable) in meters
    fn accuracy_cep_m(&self) -> f64;

    /// Check if the ammunition can be reprogrammed
    fn is_reprogrammable(&self) -> bool;

    /// Get the tracking method
    fn tracking_method(&self) -> &str;
}

/// For practice ammunition
pub trait PracticeAmmo {
    /// Check if the ammunition is inert
    fn is_inert(&self) -> bool;

    /// Get the color coding
    fn color_coding(&self) -> &str;

    /// Check if the ammunition has a reduced charge
    fn has_reduced_charge(&self) -> bool;

    /// Check if the ammunition has a tracer
    fn has_tracer(&self) -> bool;
}
