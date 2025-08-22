//! Environmental simulation

/// Environmental conditions for simulation
#[derive(Debug, Clone)]
pub struct Environment {
    /// Temperature in Celsius
    pub temperature_c: f64,
    /// Atmospheric pressure in kPa
    pub pressure_kpa: f64,
    /// Humidity percentage (0-100)
    pub humidity_percent: f64,
    /// Wind speed in m/s
    pub wind_speed_mps: f64,
    /// Wind direction in degrees
    pub wind_direction_deg: f64,
    /// Altitude in meters
    pub altitude_m: f64,
}

impl Environment {
    /// Create standard atmospheric conditions
    pub fn standard() -> Self {
        Self {
            temperature_c: 15.0,
            pressure_kpa: 101.325,
            humidity_percent: 50.0,
            wind_speed_mps: 0.0,
            wind_direction_deg: 0.0,
            altitude_m: 0.0,
        }
    }

    /// Calculate air density
    pub fn air_density(&self) -> f64 {
        // Simplified air density calculation
        let temp_k = self.temperature_c + 273.15;
        (self.pressure_kpa * 1000.0) / (287.0 * temp_k)
    }

    /// Calculate speed of sound
    pub fn speed_of_sound(&self) -> f64 {
        let temp_k = self.temperature_c + 273.15;
        (1.4 * 287.0 * temp_k).sqrt()
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self::standard()
    }
}
