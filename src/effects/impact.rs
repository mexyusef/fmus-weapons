//! Impact effects from kinetic projectiles

/// Impact effect data
#[derive(Debug, Clone)]
pub struct ImpactEffect {
    /// Energy transferred on impact (Joules)
    pub energy_transfer_j: f64,
    /// Penetration depth (mm)
    pub penetration_mm: f64,
    /// Crater diameter (mm)
    pub crater_diameter_mm: f64,
    /// Spall cone angle (degrees)
    pub spall_angle_deg: f64,
}

impl ImpactEffect {
    /// Calculate impact effect from projectile parameters
    pub fn calculate(
        projectile_mass_kg: f64,
        impact_velocity_mps: f64,
        target_hardness: f64,
    ) -> Self {
        let kinetic_energy = 0.5 * projectile_mass_kg * impact_velocity_mps * impact_velocity_mps;
        let energy_transfer = kinetic_energy * 0.8; // 80% energy transfer
        
        let penetration = (impact_velocity_mps * projectile_mass_kg) / target_hardness;
        let crater_diameter = penetration * 2.5;
        let spall_angle = 45.0 - (target_hardness / 100.0) * 15.0;
        
        Self {
            energy_transfer_j: energy_transfer,
            penetration_mm: penetration,
            crater_diameter_mm: crater_diameter,
            spall_angle_deg: spall_angle,
        }
    }
}
