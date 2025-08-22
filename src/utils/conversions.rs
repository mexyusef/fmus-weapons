//! Unit conversion utilities

use super::constants::*;

/// Convert degrees to radians
pub fn degrees_to_radians(degrees: f64) -> f64 {
    degrees * PI / 180.0
}

/// Convert radians to degrees
pub fn radians_to_degrees(radians: f64) -> f64 {
    radians * 180.0 / PI
}

/// Convert Celsius to Fahrenheit
pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

/// Convert Fahrenheit to Celsius
pub fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

/// Convert Celsius to Kelvin
pub fn celsius_to_kelvin(celsius: f64) -> f64 {
    celsius + 273.15
}

/// Convert Kelvin to Celsius
pub fn kelvin_to_celsius(kelvin: f64) -> f64 {
    kelvin - 273.15
}

/// Convert energy from Joules to foot-pounds
pub fn joules_to_foot_pounds(joules: f64) -> f64 {
    joules * FOOT_POUNDS_PER_JOULE
}

/// Convert energy from foot-pounds to Joules
pub fn foot_pounds_to_joules(foot_pounds: f64) -> f64 {
    foot_pounds * JOULES_PER_FOOT_POUND
}

/// Convert pressure from kPa to PSI
pub fn kpa_to_psi(kpa: f64) -> f64 {
    kpa * 0.145038
}

/// Convert pressure from PSI to kPa
pub fn psi_to_kpa(psi: f64) -> f64 {
    psi / 0.145038
}
