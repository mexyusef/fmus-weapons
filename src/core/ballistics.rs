//! Ballistics modeling and trajectory calculations

use std::fmt::Debug;
use crate::core::{BallisticsError, Trajectory};

/// Initial conditions for a ballistic trajectory calculation
#[derive(Debug, Clone)]
pub struct FiringConditions {
    /// Initial velocity in meters per second
    pub velocity_mps: f64,
    /// Launch angle in degrees
    pub angle_degrees: f64,
    /// Height above ground in meters
    pub height_m: f64,
    /// Wind speed in meters per second
    pub wind_speed_mps: Option<f64>,
    /// Wind direction in degrees
    pub wind_direction_degrees: Option<f64>,
    /// Air temperature in Celsius
    pub temperature_c: Option<f64>,
    /// Air pressure in hPa
    pub pressure_hpa: Option<f64>,
    /// Relative humidity percentage
    pub humidity_percent: Option<f64>,
    /// Projectile mass in grams
    pub projectile_mass_g: f64,
    /// Projectile diameter in millimeters
    pub projectile_diameter_mm: f64,
    /// Ballistic coefficient
    pub ballistic_coefficient: Option<f64>,
    /// Drag model to use
    pub drag_model: DragModel,
}

/// Trajectory detailed data
#[derive(Debug, Clone)]
pub struct TrajectoryData {
    /// Basic trajectory information
    pub base: Trajectory,
    /// Time points in seconds
    pub time_points: Vec<f64>,
    /// Position points (x, y, z) in meters
    pub position_points: Vec<(f64, f64, f64)>,
    /// Velocity points (vx, vy, vz) in meters per second
    pub velocity_points: Vec<(f64, f64, f64)>,
    /// Energy points in joules
    pub energy_points: Vec<f64>,
    /// Drop points in meters
    pub drop_points: Vec<f64>,
    /// Drift points in meters
    pub drift_points: Vec<f64>,
}

/// Drag models for ballistic calculations
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragModel {
    /// Point mass model
    PointMass,
    /// G1 drag model
    G1,
    /// G7 drag model
    G7,
    /// Custom drag model with ballistic coefficient
    Custom,
}

/// Impact information
#[derive(Debug, Clone)]
pub struct Impact {
    /// Impact velocity in meters per second
    pub velocity_mps: f64,
    /// Impact energy in joules
    pub energy_j: f64,
    /// Impact angle in degrees
    pub angle_degrees: f64,
    /// Penetration in millimeters of RHA equivalent
    pub penetration_mm: Option<f64>,
    /// Terminal effectiveness (0.0 to 1.0)
    pub effectiveness: f64,
    /// Cavitation information if applicable
    pub cavitation: Option<Cavitation>,
    /// Fragmentation information if applicable
    pub fragmentation: Option<Fragmentation>,
}

/// Cavitation information
#[derive(Debug, Clone)]
pub struct Cavitation {
    /// Temporary cavity diameter in millimeters
    pub temporary_cavity_mm: f64,
    /// Permanent cavity diameter in millimeters
    pub permanent_cavity_mm: f64,
    /// Cavity depth in millimeters
    pub depth_mm: f64,
}

/// Fragmentation information
#[derive(Debug, Clone)]
pub struct Fragmentation {
    /// Number of fragments
    pub fragment_count: u32,
    /// Fragment dispersion radius in meters
    pub dispersion_radius_m: f64,
    /// Average fragment velocity in meters per second
    pub avg_fragment_velocity_mps: f64,
    /// Average fragment mass in grams
    pub avg_fragment_mass_g: f64,
}

/// The core trait for ballistic calculations
pub trait Ballistics {
    /// Calculate trajectory from initial conditions
    fn calculate_trajectory(&self, initial_conditions: &FiringConditions) -> Result<Trajectory, BallisticsError>;

    /// Calculate a detailed trajectory with multiple data points
    fn calculate_detailed_trajectory(&self, initial_conditions: &FiringConditions, step_count: u32) -> Result<TrajectoryData, BallisticsError>;

    /// Calculate impact characteristics
    fn calculate_impact(&self, trajectory: &Trajectory, target_distance_m: f64) -> Result<Impact, BallisticsError>;

    /// Calculate required elevation for a specific distance
    fn calculate_elevation_for_distance(&self, distance_m: f64, initial_velocity_mps: f64, projectile_mass_g: f64) -> Result<f64, BallisticsError>;

    /// Calculate maximum range
    fn calculate_maximum_range(&self, initial_velocity_mps: f64, projectile_mass_g: f64) -> Result<f64, BallisticsError>;

    /// Calculate the effect of crosswind
    fn calculate_windage(&self, initial_conditions: &FiringConditions, distance_m: f64) -> Result<f64, BallisticsError>;

    /// Calculate bullet drop at a specific distance
    fn calculate_drop(&self, initial_conditions: &FiringConditions, distance_m: f64) -> Result<f64, BallisticsError>;

    /// Calculate time of flight to a specific distance
    fn calculate_time_of_flight(&self, initial_conditions: &FiringConditions, distance_m: f64) -> Result<f64, BallisticsError>;

    /// Calculate remaining velocity at a specific distance
    fn calculate_velocity_at_distance(&self, initial_conditions: &FiringConditions, distance_m: f64) -> Result<f64, BallisticsError>;

    /// Calculate energy at a specific distance
    fn calculate_energy_at_distance(&self, initial_conditions: &FiringConditions, distance_m: f64) -> Result<f64, BallisticsError>;
}

/// Simplified ballistics implementation for small arms
pub struct SmallArmsBallistics {
    /// Gravity constant in m/s²
    pub gravity: f64,
    /// Standard air density in kg/m³
    pub air_density: f64,
}

impl Default for SmallArmsBallistics {
    fn default() -> Self {
        Self {
            gravity: 9.81,
            air_density: 1.225,
        }
    }
}

impl Ballistics for SmallArmsBallistics {
    fn calculate_trajectory(&self, initial_conditions: &FiringConditions) -> Result<Trajectory, BallisticsError> {
        // Simple implementation for demonstration
        // In a real implementation, this would use proper physics equations

        let angle_rad = initial_conditions.angle_degrees.to_radians();
        let v0 = initial_conditions.velocity_mps;
        let g = self.gravity;

        // Calculate time of flight for flat ground (simplified)
        let t_flight = 2.0 * v0 * angle_rad.sin() / g;

        // Calculate maximum height
        let max_height = v0.powi(2) * angle_rad.sin().powi(2) / (2.0 * g);

        // Calculate maximum range
        let max_range = v0.powi(2) * (2.0 * angle_rad).sin() / g;

        // Impact velocity (simplified, no air resistance)
        let impact_velocity = v0;

        // Wind drift (very simplified)
        let drift = if let Some(wind_speed) = initial_conditions.wind_speed_mps {
            wind_speed * t_flight * 0.1  // Simplified factor
        } else {
            0.0
        };

        Ok(Trajectory {
            max_height,
            time_of_flight: t_flight,
            impact_velocity,
            drift,
        })
    }

    fn calculate_detailed_trajectory(&self, initial_conditions: &FiringConditions, step_count: u32) -> Result<TrajectoryData, BallisticsError> {
        // Get basic trajectory
        let base = self.calculate_trajectory(initial_conditions)?;

        // For demonstration, create a simple arc trajectory
        let v0 = initial_conditions.velocity_mps;
        let angle_rad = initial_conditions.angle_degrees.to_radians();
        let g = self.gravity;

        // Calculate maximum range (simplified)
        let max_range = v0.powi(2) * (2.0 * angle_rad).sin() / g;

        // Generate time points
        let time_points: Vec<f64> = (0..=step_count)
            .map(|i| base.time_of_flight * (i as f64 / step_count as f64))
            .collect();

        // Generate position points
        let position_points: Vec<(f64, f64, f64)> = time_points.iter()
            .map(|&t| {
                let x = v0 * angle_rad.cos() * t;  // Horizontal position
                let y = initial_conditions.height_m + v0 * angle_rad.sin() * t - 0.5 * g * t.powi(2);  // Vertical position
                let z = 0.0;  // In a more advanced model, this would include drift
                (x, y, z)
            })
            .collect();

        // Generate velocity points
        let velocity_points: Vec<(f64, f64, f64)> = time_points.iter()
            .map(|&t| {
                let vx = v0 * angle_rad.cos();  // Horizontal velocity (constant in vacuum)
                let vy = v0 * angle_rad.sin() - g * t;  // Vertical velocity
                let vz = 0.0;
                (vx, vy, vz)
            })
            .collect();

        // Generate energy points
        let mass_kg = initial_conditions.projectile_mass_g / 1000.0;
        let energy_points: Vec<f64> = velocity_points.iter()
            .map(|&(vx, vy, vz)| {
                // Energy = 1/2 * m * v²
                let v_squared = vx.powi(2) + vy.powi(2) + vz.powi(2);
                0.5 * mass_kg * v_squared
            })
            .collect();

        // Generate drop points
        let drop_points: Vec<f64> = position_points.iter()
            .map(|&(_x, y, _z)| initial_conditions.height_m - y)
            .collect();

        // Generate drift points
        let drift_points: Vec<f64> = time_points.iter()
            .map(|&t| {
                if let Some(wind_speed) = initial_conditions.wind_speed_mps {
                    wind_speed * t * 0.1  // Simplified drift calculation
                } else {
                    0.0
                }
            })
            .collect();

        Ok(TrajectoryData {
            base,
            time_points,
            position_points,
            velocity_points,
            energy_points,
            drop_points,
            drift_points,
        })
    }

    fn calculate_impact(&self, trajectory: &Trajectory, target_distance_m: f64) -> Result<Impact, BallisticsError> {
        // Simple implementation for demonstration
        // This would use the trajectory to calculate impact characteristics

        // In a real implementation, this would be much more sophisticated
        // with calculations based on the projectile type, target material, etc.

        let impact_energy = 0.5 * (trajectory.impact_velocity.powi(2));  // Simplified

        Ok(Impact {
            velocity_mps: trajectory.impact_velocity,
            energy_j: impact_energy,
            angle_degrees: 0.0,  // Simplified
            penetration_mm: Some(impact_energy / 1000.0),  // Very simplified penetration estimate
            effectiveness: 0.8,  // Placeholder
            cavitation: None,  // Not calculated in this simple model
            fragmentation: None,  // Not calculated in this simple model
        })
    }

    fn calculate_elevation_for_distance(&self, distance_m: f64, initial_velocity_mps: f64, _projectile_mass_g: f64) -> Result<f64, BallisticsError> {
        // Simple implementation for demonstration
        // Uses the ballistic equation to solve for angle

        let g = self.gravity;

        // Calculate angle using the simplified range equation: R = v²sin(2θ)/g
        // Solving for θ gives: θ = 0.5 * arcsin(Rg/v²)

        let v_squared = initial_velocity_mps.powi(2);
        let arg = (distance_m * g) / v_squared;

        if arg > 1.0 {
            return Err(BallisticsError::TargetUnreachable);
        }

        let angle_rad = 0.5 * f64::asin(arg);
        let angle_deg = angle_rad.to_degrees();

        Ok(angle_deg)
    }

    fn calculate_maximum_range(&self, initial_velocity_mps: f64, _projectile_mass_g: f64) -> Result<f64, BallisticsError> {
        // Maximum range occurs at 45 degrees in a vacuum
        // R = v²/g

        let g = self.gravity;
        let max_range = initial_velocity_mps.powi(2) / g;

        Ok(max_range)
    }

    fn calculate_windage(&self, initial_conditions: &FiringConditions, distance_m: f64) -> Result<f64, BallisticsError> {
        // Simple implementation for demonstration

        if let Some(wind_speed) = initial_conditions.wind_speed_mps {
            // Calculate time to target (simplified)
            let angle_rad = initial_conditions.angle_degrees.to_radians();
            let v0 = initial_conditions.velocity_mps;
            let time_to_target = distance_m / (v0 * angle_rad.cos());

            // Calculate drift
            let drift = wind_speed * time_to_target * 0.1;  // Simplified

            Ok(drift)
        } else {
            Ok(0.0)  // No wind
        }
    }

    fn calculate_drop(&self, initial_conditions: &FiringConditions, distance_m: f64) -> Result<f64, BallisticsError> {
        // Simple implementation for demonstration

        let g = self.gravity;
        let v0 = initial_conditions.velocity_mps;
        let angle_rad = initial_conditions.angle_degrees.to_radians();

        // Calculate time to target (simplified)
        let time_to_target = distance_m / (v0 * angle_rad.cos());

        // Calculate drop
        let drop = 0.5 * g * time_to_target.powi(2);

        Ok(drop)
    }

    fn calculate_time_of_flight(&self, initial_conditions: &FiringConditions, distance_m: f64) -> Result<f64, BallisticsError> {
        // Simple implementation for demonstration

        let v0 = initial_conditions.velocity_mps;
        let angle_rad = initial_conditions.angle_degrees.to_radians();

        // Time = distance / (velocity * cos(angle))
        let time = distance_m / (v0 * angle_rad.cos());

        Ok(time)
    }

    fn calculate_velocity_at_distance(&self, initial_conditions: &FiringConditions, distance_m: f64) -> Result<f64, BallisticsError> {
        // Simple implementation for demonstration
        // In a real model, this would account for air resistance

        // For demonstration, apply a simple velocity decay
        let v0 = initial_conditions.velocity_mps;
        let decay_factor = 1.0 - (distance_m / 1000.0) * 0.1;  // Simplified decay
        let velocity = v0 * decay_factor.max(0.5);  // Don't let it drop below 50%

        Ok(velocity)
    }

    fn calculate_energy_at_distance(&self, initial_conditions: &FiringConditions, distance_m: f64) -> Result<f64, BallisticsError> {
        // Get velocity at distance
        let velocity = self.calculate_velocity_at_distance(initial_conditions, distance_m)?;

        // Calculate energy: E = 0.5 * m * v²
        let mass_kg = initial_conditions.projectile_mass_g / 1000.0;
        let energy = 0.5 * mass_kg * velocity.powi(2);

        Ok(energy)
    }
}

/// Artillery ballistics for high-angle fire
pub struct ArtilleryBallistics {
    /// Gravity constant in m/s²
    pub gravity: f64,
    /// Standard air density in kg/m³
    pub air_density: f64,
    /// Earth's radius in meters
    pub earth_radius_m: f64,
}

impl Default for ArtilleryBallistics {
    fn default() -> Self {
        Self {
            gravity: 9.81,
            air_density: 1.225,
            earth_radius_m: 6_371_000.0,
        }
    }
}

// Implementation details would be similar to SmallArmsBallistics but with
// adjustments for high-angle fire, coriolis effect, etc.

/// Bomb ballistics for air-dropped munitions
pub struct BombBallistics {
    /// Gravity constant in m/s²
    pub gravity: f64,
    /// Standard air density in kg/m³
    pub air_density: f64,
}

impl Default for BombBallistics {
    fn default() -> Self {
        Self {
            gravity: 9.81,
            air_density: 1.225,
        }
    }
}

// Implementation details would be similar to SmallArmsBallistics but with
// adjustments for air-dropped munitions, initial aircraft velocity, etc.
