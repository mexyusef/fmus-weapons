//! Sighting systems and optics for weapons

use std::fmt::Debug;

/// Types of sighting systems
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SightType {
    /// Iron sights (front and rear post)
    IronSights,
    /// Red dot sight
    RedDot,
    /// Holographic sight
    Holographic,
    /// Low power variable optic (LPVO)
    LPVO,
    /// Fixed power scope
    FixedScope,
    /// Variable power scope
    VariableScope,
    /// Thermal imaging sight
    Thermal,
    /// Night vision sight
    NightVision,
    /// Laser sight
    Laser,
    /// Reflex sight
    Reflex,
}

/// Reticle types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReticleType {
    /// Simple crosshair
    Crosshair,
    /// Mil-dot reticle
    MilDot,
    /// BDC (Bullet Drop Compensator)
    BDC,
    /// Red dot
    Dot,
    /// Circle dot
    CircleDot,
    /// Chevron
    Chevron,
    /// Duplex
    Duplex,
    /// Christmas tree
    ChristmasTree,
}

/// Sight mounting system
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountType {
    /// Picatinny rail mount
    Picatinny,
    /// Weaver rail mount
    Weaver,
    /// Dovetail mount
    Dovetail,
    /// Integrated mount
    Integrated,
    /// Claw mount
    Claw,
    /// Quick detach mount
    QuickDetach,
}

/// Sighting system component
#[derive(Debug, Clone)]
pub struct SightingSystem {
    /// Type of sight
    pub sight_type: SightType,
    /// Reticle type
    pub reticle: ReticleType,
    /// Mounting system
    pub mount_type: MountType,
    /// Magnification range (min, max)
    pub magnification: (f64, f64),
    /// Field of view in degrees
    pub field_of_view_deg: f64,
    /// Eye relief in millimeters
    pub eye_relief_mm: f64,
    /// Weight in grams
    pub weight_g: f64,
    /// Battery life in hours (if applicable)
    pub battery_life_hours: Option<u32>,
    /// Is currently zeroed
    pub zeroed: bool,
    /// Zero distance in meters
    pub zero_distance_m: f64,
    /// Windage adjustment in MOA
    pub windage_adjustment_moa: f64,
    /// Elevation adjustment in MOA
    pub elevation_adjustment_moa: f64,
    /// Maximum adjustment range in MOA
    pub max_adjustment_moa: f64,
}

impl SightingSystem {
    /// Create a new sighting system
    pub fn new(
        sight_type: SightType,
        reticle: ReticleType,
        mount_type: MountType,
        magnification: (f64, f64),
    ) -> Self {
        Self {
            sight_type,
            reticle,
            mount_type,
            magnification,
            field_of_view_deg: Self::calculate_fov(magnification.0),
            eye_relief_mm: Self::calculate_eye_relief(sight_type),
            weight_g: Self::calculate_weight(sight_type, magnification.1),
            battery_life_hours: Self::get_battery_life(sight_type),
            zeroed: false,
            zero_distance_m: 100.0,
            windage_adjustment_moa: 0.0,
            elevation_adjustment_moa: 0.0,
            max_adjustment_moa: Self::get_max_adjustment(sight_type),
        }
    }

    /// Calculate field of view based on magnification
    fn calculate_fov(magnification: f64) -> f64 {
        // Simplified calculation: higher magnification = narrower FOV
        120.0 / magnification
    }

    /// Calculate eye relief based on sight type
    fn calculate_eye_relief(sight_type: SightType) -> f64 {
        match sight_type {
            SightType::IronSights => 0.0,
            SightType::RedDot | SightType::Holographic | SightType::Reflex => 50.0,
            SightType::LPVO => 90.0,
            SightType::FixedScope | SightType::VariableScope => 100.0,
            SightType::Thermal | SightType::NightVision => 25.0,
            SightType::Laser => 0.0,
        }
    }

    /// Calculate weight based on sight type and magnification
    fn calculate_weight(sight_type: SightType, max_magnification: f64) -> f64 {
        let base_weight = match sight_type {
            SightType::IronSights => 50.0,
            SightType::RedDot => 150.0,
            SightType::Holographic => 200.0,
            SightType::Reflex => 100.0,
            SightType::LPVO => 400.0,
            SightType::FixedScope => 300.0,
            SightType::VariableScope => 500.0,
            SightType::Thermal => 800.0,
            SightType::NightVision => 600.0,
            SightType::Laser => 80.0,
        };

        // Add weight for higher magnification
        base_weight + (max_magnification - 1.0) * 50.0
    }

    /// Get battery life for electronic sights
    fn get_battery_life(sight_type: SightType) -> Option<u32> {
        match sight_type {
            SightType::RedDot => Some(50000),
            SightType::Holographic => Some(1000),
            SightType::Thermal => Some(8),
            SightType::NightVision => Some(40),
            SightType::Laser => Some(4),
            _ => None,
        }
    }

    /// Get maximum adjustment range
    fn get_max_adjustment(sight_type: SightType) -> f64 {
        match sight_type {
            SightType::IronSights => 20.0,
            SightType::RedDot | SightType::Holographic | SightType::Reflex => 100.0,
            SightType::LPVO | SightType::FixedScope | SightType::VariableScope => 80.0,
            SightType::Thermal | SightType::NightVision => 60.0,
            SightType::Laser => 0.0,
        }
    }

    /// Zero the sight at a specific distance
    pub fn zero(&mut self, distance_m: f64) -> Result<(), String> {
        if distance_m <= 0.0 {
            return Err("Zero distance must be positive".to_string());
        }

        self.zero_distance_m = distance_m;
        self.zeroed = true;
        self.windage_adjustment_moa = 0.0;
        self.elevation_adjustment_moa = 0.0;
        Ok(())
    }

    /// Adjust windage
    pub fn adjust_windage(&mut self, moa: f64) -> Result<(), String> {
        let new_adjustment = self.windage_adjustment_moa + moa;
        if new_adjustment.abs() > self.max_adjustment_moa {
            return Err("Adjustment exceeds maximum range".to_string());
        }
        self.windage_adjustment_moa = new_adjustment;
        Ok(())
    }

    /// Adjust elevation
    pub fn adjust_elevation(&mut self, moa: f64) -> Result<(), String> {
        let new_adjustment = self.elevation_adjustment_moa + moa;
        if new_adjustment.abs() > self.max_adjustment_moa {
            return Err("Adjustment exceeds maximum range".to_string());
        }
        self.elevation_adjustment_moa = new_adjustment;
        Ok(())
    }

    /// Get accuracy factor provided by this sight
    pub fn accuracy_factor(&self) -> f64 {
        if !self.zeroed {
            return 0.5; // Unzeroed sight significantly reduces accuracy
        }

        let base_factor = match self.sight_type {
            SightType::IronSights => 1.0,
            SightType::RedDot | SightType::Holographic | SightType::Reflex => 1.2,
            SightType::LPVO => 1.5,
            SightType::FixedScope => 1.8,
            SightType::VariableScope => 2.0,
            SightType::Thermal | SightType::NightVision => 1.3,
            SightType::Laser => 1.1,
        };

        // Magnification bonus (diminishing returns)
        let mag_factor = 1.0 + (self.magnification.1 - 1.0).sqrt() * 0.1;

        base_factor * mag_factor
    }

    /// Check if sight requires batteries and if they're functional
    pub fn is_functional(&self) -> bool {
        match self.sight_type {
            SightType::IronSights => true,
            _ => self.battery_life_hours.map_or(true, |_| true), // Simplified - assume batteries are good
        }
    }

    /// Get effective range bonus from this sight
    pub fn range_multiplier(&self) -> f64 {
        match self.sight_type {
            SightType::IronSights => 1.0,
            SightType::RedDot | SightType::Holographic | SightType::Reflex => 1.1,
            SightType::LPVO => 1.3,
            SightType::FixedScope => 1.5,
            SightType::VariableScope => 1.8,
            SightType::Thermal | SightType::NightVision => 1.2,
            SightType::Laser => 1.05,
        }
    }
}

impl Default for SightingSystem {
    fn default() -> Self {
        Self::new(
            SightType::IronSights,
            ReticleType::Crosshair,
            MountType::Integrated,
            (1.0, 1.0),
        )
    }
}
