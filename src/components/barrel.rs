//! Barrel components for weapons

use std::fmt::Debug;

/// Barrel profile types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarrelProfile {
    /// Standard military profile
    Government,
    /// Heavy barrel for sustained fire
    Heavy,
    /// Lightweight profile
    Pencil,
    /// Competition profile
    Match,
    /// Fluted for weight reduction
    Fluted,
    /// Bull barrel for accuracy
    Bull,
}

/// Barrel material types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarrelMaterial {
    /// Chrome-moly steel
    ChromeMoly,
    /// Stainless steel
    Stainless,
    /// Carbon fiber wrapped
    CarbonFiber,
    /// Chrome-lined steel
    ChromeLined,
    /// Nitride treated
    Nitride,
}

/// Barrel twist rate (1 in X inches)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TwistRate {
    /// Inches per full rotation
    pub inches_per_turn: f64,
}

/// Barrel component
#[derive(Debug, Clone)]
pub struct Barrel {
    /// Length in millimeters
    pub length_mm: f64,
    /// Internal diameter in millimeters
    pub bore_diameter_mm: f64,
    /// Barrel profile
    pub profile: BarrelProfile,
    /// Material construction
    pub material: BarrelMaterial,
    /// Twist rate for rifling
    pub twist_rate: TwistRate,
    /// Number of rifling grooves
    pub groove_count: u32,
    /// Weight in grams
    pub weight_g: f64,
    /// Has muzzle device threading
    pub threaded_muzzle: bool,
    /// Thread pitch (if threaded)
    pub thread_pitch: Option<String>,
}

impl Barrel {
    /// Create a new barrel
    pub fn new(
        length_mm: f64,
        bore_diameter_mm: f64,
        profile: BarrelProfile,
        material: BarrelMaterial,
        twist_rate: TwistRate,
    ) -> Self {
        Self {
            length_mm,
            bore_diameter_mm,
            profile,
            material,
            twist_rate,
            groove_count: 6, // Default rifling
            weight_g: Self::calculate_weight(length_mm, profile),
            threaded_muzzle: false,
            thread_pitch: None,
        }
    }

    /// Calculate approximate barrel weight based on length and profile
    fn calculate_weight(length_mm: f64, profile: BarrelProfile) -> f64 {
        let base_weight_per_mm = match profile {
            BarrelProfile::Pencil => 2.0,
            BarrelProfile::Government => 3.5,
            BarrelProfile::Heavy => 5.0,
            BarrelProfile::Match => 4.0,
            BarrelProfile::Fluted => 3.0,
            BarrelProfile::Bull => 6.0,
        };
        length_mm * base_weight_per_mm
    }

    /// Get the barrel's effective accuracy factor
    pub fn accuracy_factor(&self) -> f64 {
        let material_factor = match self.material {
            BarrelMaterial::ChromeMoly => 1.0,
            BarrelMaterial::Stainless => 1.1,
            BarrelMaterial::CarbonFiber => 1.15,
            BarrelMaterial::ChromeLined => 0.95,
            BarrelMaterial::Nitride => 1.05,
        };

        let profile_factor = match self.profile {
            BarrelProfile::Match => 1.2,
            BarrelProfile::Bull => 1.15,
            BarrelProfile::Heavy => 1.1,
            BarrelProfile::Government => 1.0,
            BarrelProfile::Fluted => 1.05,
            BarrelProfile::Pencil => 0.9,
        };

        material_factor * profile_factor
    }

    /// Calculate muzzle velocity factor based on barrel length
    pub fn velocity_factor(&self) -> f64 {
        // Longer barrels generally provide higher velocity
        // This is a simplified model
        let base_length = 400.0; // 400mm reference
        1.0 + (self.length_mm - base_length) / 1000.0 * 0.1
    }
}

impl Default for Barrel {
    fn default() -> Self {
        Self::new(
            406.0, // 16 inch barrel
            5.56,  // 5.56mm bore
            BarrelProfile::Government,
            BarrelMaterial::ChromeMoly,
            TwistRate { inches_per_turn: 7.0 },
        )
    }
}
