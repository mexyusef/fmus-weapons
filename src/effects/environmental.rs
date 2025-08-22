//! Environmental effects from weapon usage
//!
//! This module models how weapons affect the environment around them,
//! including sound, light, smoke, and other environmental factors.

use std::fmt;

/// Environmental effects that weapons can produce
#[derive(Debug, Clone, PartialEq)]
pub enum EnvironmentalEffect {
    /// Sound produced by the weapon
    Sound {
        /// Sound level in decibels
        level_db: f64,
        /// Duration of the sound in seconds
        duration_sec: f64,
    },
    /// Muzzle flash from firing
    MuzzleFlash {
        /// Intensity of the flash (0.0 to 1.0)
        intensity: f64,
        /// Duration of the flash in seconds
        duration_sec: f64,
    },
    /// Smoke produced by firing or explosions
    Smoke {
        /// Volume of smoke in cubic meters
        volume_m3: f64,
        /// Duration the smoke persists in seconds
        duration_sec: f64,
    },
    /// Explosion effects
    Explosion {
        /// Blast radius in meters
        blast_radius_m: f64,
        /// Overpressure in kilopascals
        overpressure_kpa: f64,
    },
    /// Heat signature
    Heat {
        /// Temperature increase in Celsius
        temperature_c: f64,
        /// Duration of heat signature in seconds
        duration_sec: f64,
    },
    /// Electromagnetic pulse
    EMP {
        /// Radius of effect in meters
        radius_m: f64,
        /// Strength of the pulse
        strength: f64,
    },
    /// Debris and fragmentation
    Debris {
        /// Maximum range of debris in meters
        max_range_m: f64,
        /// Number of fragments
        fragment_count: u32,
    },
    /// Ground disturbance
    GroundDisturbance {
        /// Crater radius in meters
        crater_radius_m: f64,
        /// Crater depth in meters
        crater_depth_m: f64,
    },
}

impl EnvironmentalEffect {
    /// Get the effective radius of the environmental effect
    pub fn effective_radius(&self) -> f64 {
        match self {
            EnvironmentalEffect::Sound { level_db, .. } => {
                // Sound travels far, but effective hearing damage radius
                (level_db - 85.0).max(0.0) * 10.0
            }
            EnvironmentalEffect::MuzzleFlash { intensity, .. } => {
                // Visible range of muzzle flash
                intensity * 100.0
            }
            EnvironmentalEffect::Smoke { volume_m3, .. } => {
                // Approximate radius from volume (sphere)
                (volume_m3 * 3.0 / (4.0 * std::f64::consts::PI)).powf(1.0/3.0)
            }
            EnvironmentalEffect::Explosion { blast_radius_m, .. } => {
                *blast_radius_m
            }
            EnvironmentalEffect::Heat { temperature_c, .. } => {
                // Heat detection radius
                temperature_c / 10.0
            }
            EnvironmentalEffect::EMP { radius_m, .. } => {
                *radius_m
            }
            EnvironmentalEffect::Debris { max_range_m, .. } => {
                *max_range_m
            }
            EnvironmentalEffect::GroundDisturbance { crater_radius_m, .. } => {
                *crater_radius_m
            }
        }
    }

    /// Get the duration of the effect
    pub fn duration(&self) -> f64 {
        match self {
            EnvironmentalEffect::Sound { duration_sec, .. } => *duration_sec,
            EnvironmentalEffect::MuzzleFlash { duration_sec, .. } => *duration_sec,
            EnvironmentalEffect::Smoke { duration_sec, .. } => *duration_sec,
            EnvironmentalEffect::Explosion { .. } => 0.1, // Instantaneous
            EnvironmentalEffect::Heat { duration_sec, .. } => *duration_sec,
            EnvironmentalEffect::EMP { .. } => 0.001, // Very brief
            EnvironmentalEffect::Debris { .. } => 5.0, // Time for debris to settle
            EnvironmentalEffect::GroundDisturbance { .. } => f64::INFINITY, // Permanent
        }
    }

    /// Check if the effect is detectable at a given distance
    pub fn is_detectable_at_distance(&self, distance_m: f64) -> bool {
        distance_m <= self.effective_radius()
    }

    /// Get the intensity of the effect at a given distance
    pub fn intensity_at_distance(&self, distance_m: f64) -> f64 {
        let effective_radius = self.effective_radius();
        if distance_m > effective_radius {
            return 0.0;
        }

        // Linear falloff for most effects
        let falloff = 1.0 - (distance_m / effective_radius);
        
        match self {
            EnvironmentalEffect::Sound { level_db, .. } => {
                // Sound follows inverse square law
                let intensity_ratio = (effective_radius / distance_m.max(1.0)).powi(2);
                level_db * intensity_ratio.min(1.0)
            }
            EnvironmentalEffect::Explosion { overpressure_kpa, .. } => {
                // Blast pressure follows inverse cube law
                let intensity_ratio = (effective_radius / distance_m.max(1.0)).powi(3);
                overpressure_kpa * intensity_ratio.min(1.0)
            }
            _ => falloff,
        }
    }
}

impl fmt::Display for EnvironmentalEffect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EnvironmentalEffect::Sound { level_db, duration_sec } => {
                write!(f, "Sound: {:.1} dB for {:.2}s", level_db, duration_sec)
            }
            EnvironmentalEffect::MuzzleFlash { intensity, duration_sec } => {
                write!(f, "Muzzle Flash: {:.1}% intensity for {:.3}s", intensity * 100.0, duration_sec)
            }
            EnvironmentalEffect::Smoke { volume_m3, duration_sec } => {
                write!(f, "Smoke: {:.1} m³ for {:.1}s", volume_m3, duration_sec)
            }
            EnvironmentalEffect::Explosion { blast_radius_m, overpressure_kpa } => {
                write!(f, "Explosion: {:.1}m radius, {:.1} kPa", blast_radius_m, overpressure_kpa)
            }
            EnvironmentalEffect::Heat { temperature_c, duration_sec } => {
                write!(f, "Heat: +{:.1}°C for {:.1}s", temperature_c, duration_sec)
            }
            EnvironmentalEffect::EMP { radius_m, strength } => {
                write!(f, "EMP: {:.1}m radius, strength {:.1}", radius_m, strength)
            }
            EnvironmentalEffect::Debris { max_range_m, fragment_count } => {
                write!(f, "Debris: {} fragments up to {:.1}m", fragment_count, max_range_m)
            }
            EnvironmentalEffect::GroundDisturbance { crater_radius_m, crater_depth_m } => {
                write!(f, "Crater: {:.1}m radius, {:.1}m deep", crater_radius_m, crater_depth_m)
            }
        }
    }
}

/// Environmental conditions that can affect weapon performance
#[derive(Debug, Clone, PartialEq)]
pub struct EnvironmentalConditions {
    /// Temperature in Celsius
    pub temperature_c: f64,
    /// Humidity as a percentage (0-100)
    pub humidity_percent: f64,
    /// Wind speed in m/s
    pub wind_speed_mps: f64,
    /// Wind direction in degrees (0-360)
    pub wind_direction_deg: f64,
    /// Atmospheric pressure in kPa
    pub pressure_kpa: f64,
    /// Visibility in meters
    pub visibility_m: f64,
    /// Precipitation type
    pub precipitation: PrecipitationType,
}

/// Types of precipitation
#[derive(Debug, Clone, PartialEq)]
pub enum PrecipitationType {
    None,
    LightRain,
    HeavyRain,
    Snow,
    Hail,
    Fog,
}

impl Default for EnvironmentalConditions {
    fn default() -> Self {
        Self {
            temperature_c: 20.0,
            humidity_percent: 50.0,
            wind_speed_mps: 0.0,
            wind_direction_deg: 0.0,
            pressure_kpa: 101.325,
            visibility_m: 10000.0,
            precipitation: PrecipitationType::None,
        }
    }
}

impl EnvironmentalConditions {
    /// Create standard sea level conditions
    pub fn sea_level() -> Self {
        Self::default()
    }

    /// Create high altitude conditions
    pub fn high_altitude() -> Self {
        Self {
            temperature_c: -20.0,
            humidity_percent: 20.0,
            pressure_kpa: 70.0,
            ..Self::default()
        }
    }

    /// Create desert conditions
    pub fn desert() -> Self {
        Self {
            temperature_c: 40.0,
            humidity_percent: 10.0,
            visibility_m: 5000.0,
            ..Self::default()
        }
    }

    /// Create arctic conditions
    pub fn arctic() -> Self {
        Self {
            temperature_c: -40.0,
            humidity_percent: 80.0,
            wind_speed_mps: 15.0,
            precipitation: PrecipitationType::Snow,
            visibility_m: 1000.0,
            ..Self::default()
        }
    }

    /// Calculate air density factor (affects ballistics)
    pub fn air_density_factor(&self) -> f64 {
        // Simplified air density calculation
        let standard_pressure = 101.325;
        let standard_temp = 288.15; // 15°C in Kelvin
        let temp_kelvin = self.temperature_c + 273.15;
        
        (self.pressure_kpa / standard_pressure) * (standard_temp / temp_kelvin)
    }

    /// Calculate wind effect on projectile
    pub fn wind_effect(&self, range_m: f64, projectile_bc: f64) -> (f64, f64) {
        // Simplified wind drift calculation
        let wind_factor = self.wind_speed_mps / projectile_bc;
        let drift_m = wind_factor * (range_m / 100.0).powi(2);
        
        let wind_rad = self.wind_direction_deg.to_radians();
        let drift_x = drift_m * wind_rad.sin();
        let drift_y = drift_m * wind_rad.cos();
        
        (drift_x, drift_y)
    }
}
