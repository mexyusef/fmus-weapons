//! Blast effects from explosives

/// Blast effect data
#[derive(Debug, Clone)]
pub struct BlastEffect {
    /// Peak overpressure (kPa)
    pub peak_overpressure_kpa: f64,
    /// Blast radius (meters)
    pub blast_radius_m: f64,
    /// Impulse (Pa·s)
    pub impulse_pas: f64,
    /// Duration (milliseconds)
    pub duration_ms: f64,
}

impl BlastEffect {
    /// Calculate blast effect from explosive parameters
    pub fn calculate(explosive_mass_kg: f64, distance_m: f64) -> Self {
        // Simplified blast calculation using TNT equivalent
        let scaled_distance = distance_m / explosive_mass_kg.powf(1.0/3.0);
        
        let peak_overpressure = if scaled_distance < 1.0 {
            1000.0 / scaled_distance.powf(2.0)
        } else {
            100.0 / scaled_distance.powf(1.5)
        };
        
        let blast_radius = explosive_mass_kg.powf(1.0/3.0) * 10.0;
        let impulse = peak_overpressure * 0.1;
        let duration = explosive_mass_kg.powf(1.0/3.0) * 2.0;
        
        Self {
            peak_overpressure_kpa: peak_overpressure,
            blast_radius_m: blast_radius,
            impulse_pas: impulse,
            duration_ms: duration,
        }
    }
}
