//! Physical and mathematical constants

/// Gravitational acceleration (m/s²)
pub const GRAVITY: f64 = 9.80665;

/// Speed of light in vacuum (m/s)
pub const SPEED_OF_LIGHT: f64 = 299_792_458.0;

/// Standard atmospheric pressure (Pa)
pub const STANDARD_PRESSURE: f64 = 101_325.0;

/// Standard temperature (K)
pub const STANDARD_TEMPERATURE: f64 = 288.15;

/// Air density at sea level (kg/m³)
pub const AIR_DENSITY_SEA_LEVEL: f64 = 1.225;

/// Speed of sound at 20°C (m/s)
pub const SPEED_OF_SOUND_20C: f64 = 343.0;

/// Mathematical constants
pub const PI: f64 = std::f64::consts::PI;
pub const E: f64 = std::f64::consts::E;

/// Conversion factors
pub const METERS_PER_FOOT: f64 = 0.3048;
pub const FEET_PER_METER: f64 = 3.28084;
pub const INCHES_PER_METER: f64 = 39.3701;
pub const METERS_PER_INCH: f64 = 0.0254;

/// Energy conversion
pub const JOULES_PER_FOOT_POUND: f64 = 1.35582;
pub const FOOT_POUNDS_PER_JOULE: f64 = 0.737562;
