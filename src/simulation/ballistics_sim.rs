//! Ballistics simulation
//!
//! This module provides detailed ballistics simulation including
//! trajectory calculation, environmental effects, and impact prediction.

use crate::effects::EnvironmentalConditions;
use std::f64::consts::PI;

/// Ballistics simulation engine
#[derive(Debug)]
pub struct BallisticsSimulator {
    /// Simulation parameters
    parameters: BallisticsParameters,
    /// Current projectile state
    state: ProjectileState,
}

/// Parameters for ballistics simulation
#[derive(Debug, Clone)]
pub struct BallisticsParameters {
    /// Time step for simulation in seconds
    pub time_step: f64,
    /// Maximum simulation time in seconds
    pub max_time: f64,
    /// Projectile characteristics
    pub projectile: ProjectileCharacteristics,
    /// Environmental conditions
    pub environment: EnvironmentalConditions,
}

/// Projectile characteristics
#[derive(Debug, Clone)]
pub struct ProjectileCharacteristics {
    /// Mass in kilograms
    pub mass_kg: f64,
    /// Diameter in meters
    pub diameter_m: f64,
    /// Ballistic coefficient
    pub ballistic_coefficient: f64,
    /// Initial velocity in m/s
    pub initial_velocity: f64,
    /// Launch angle in degrees
    pub launch_angle_deg: f64,
    /// Launch azimuth in degrees
    pub launch_azimuth_deg: f64,
}

/// Current state of the projectile
#[derive(Debug, Clone)]
pub struct ProjectileState {
    /// Position (x, y, z) in meters
    pub position: (f64, f64, f64),
    /// Velocity (vx, vy, vz) in m/s
    pub velocity: (f64, f64, f64),
    /// Current time in seconds
    pub time: f64,
    /// Flight status
    pub status: FlightStatus,
}

/// Flight status of the projectile
#[derive(Debug, Clone, PartialEq)]
pub enum FlightStatus {
    /// Projectile is in flight
    InFlight,
    /// Projectile has impacted the ground
    GroundImpact,
    /// Projectile has reached maximum range
    MaxRange,
    /// Simulation timeout
    Timeout,
}

/// Trajectory point
#[derive(Debug, Clone)]
pub struct TrajectoryPoint {
    /// Time in seconds
    pub time: f64,
    /// Position (x, y, z) in meters
    pub position: (f64, f64, f64),
    /// Velocity (vx, vy, vz) in m/s
    pub velocity: (f64, f64, f64),
    /// Speed in m/s
    pub speed: f64,
    /// Energy in Joules
    pub energy: f64,
}

/// Complete trajectory data
#[derive(Debug, Clone)]
pub struct Trajectory {
    /// All trajectory points
    pub points: Vec<TrajectoryPoint>,
    /// Maximum height reached
    pub max_height: f64,
    /// Total range
    pub range: f64,
    /// Time of flight
    pub time_of_flight: f64,
    /// Impact velocity
    pub impact_velocity: f64,
    /// Impact energy
    pub impact_energy: f64,
}

impl BallisticsSimulator {
    /// Create a new ballistics simulator
    pub fn new(parameters: BallisticsParameters) -> Self {
        let initial_state = ProjectileState::new(&parameters);
        
        Self {
            parameters,
            state: initial_state,
        }
    }

    /// Calculate complete trajectory
    pub fn calculate_trajectory(&mut self) -> Trajectory {
        let mut trajectory_points = Vec::new();
        let mut max_height = 0.0;
        
        // Reset state
        self.state = ProjectileState::new(&self.parameters);
        
        while self.state.status == FlightStatus::InFlight &&
              self.state.time < self.parameters.max_time {
            
            // Record current state
            let speed = (self.state.velocity.0.powi(2) + 
                        self.state.velocity.1.powi(2) + 
                        self.state.velocity.2.powi(2)).sqrt();
            
            let energy = 0.5 * self.parameters.projectile.mass_kg * speed.powi(2);
            
            trajectory_points.push(TrajectoryPoint {
                time: self.state.time,
                position: self.state.position,
                velocity: self.state.velocity,
                speed,
                energy,
            });
            
            // Update maximum height
            max_height = max_height.max(self.state.position.2);
            
            // Step simulation
            self.step_simulation();
        }
        
        // Calculate final metrics
        let range = (self.state.position.0.powi(2) + self.state.position.1.powi(2)).sqrt();
        let impact_velocity = (self.state.velocity.0.powi(2) + 
                              self.state.velocity.1.powi(2) + 
                              self.state.velocity.2.powi(2)).sqrt();
        let impact_energy = 0.5 * self.parameters.projectile.mass_kg * impact_velocity.powi(2);
        
        Trajectory {
            points: trajectory_points,
            max_height,
            range,
            time_of_flight: self.state.time,
            impact_velocity,
            impact_energy,
        }
    }

    /// Step the simulation forward by one time step
    fn step_simulation(&mut self) {
        // Calculate forces acting on the projectile
        let forces = self.calculate_forces();
        
        // Calculate acceleration (F = ma)
        let acceleration = (
            forces.0 / self.parameters.projectile.mass_kg,
            forces.1 / self.parameters.projectile.mass_kg,
            forces.2 / self.parameters.projectile.mass_kg,
        );
        
        // Update velocity (v = v0 + at)
        self.state.velocity.0 += acceleration.0 * self.parameters.time_step;
        self.state.velocity.1 += acceleration.1 * self.parameters.time_step;
        self.state.velocity.2 += acceleration.2 * self.parameters.time_step;
        
        // Update position (x = x0 + vt)
        self.state.position.0 += self.state.velocity.0 * self.parameters.time_step;
        self.state.position.1 += self.state.velocity.1 * self.parameters.time_step;
        self.state.position.2 += self.state.velocity.2 * self.parameters.time_step;
        
        // Update time
        self.state.time += self.parameters.time_step;
        
        // Check flight status
        self.update_flight_status();
    }

    /// Calculate forces acting on the projectile
    fn calculate_forces(&self) -> (f64, f64, f64) {
        let mut forces = (0.0, 0.0, 0.0);
        
        // Gravity
        forces.2 -= self.parameters.projectile.mass_kg * 9.81;
        
        // Air resistance (drag)
        let speed = (self.state.velocity.0.powi(2) + 
                    self.state.velocity.1.powi(2) + 
                    self.state.velocity.2.powi(2)).sqrt();
        
        if speed > 0.0 {
            let air_density = self.calculate_air_density();
            let drag_coefficient = self.calculate_drag_coefficient(speed);
            let cross_sectional_area = PI * (self.parameters.projectile.diameter_m / 2.0).powi(2);
            
            let drag_force = 0.5 * air_density * speed.powi(2) * drag_coefficient * cross_sectional_area;
            
            // Apply drag opposite to velocity direction
            let velocity_unit = (
                self.state.velocity.0 / speed,
                self.state.velocity.1 / speed,
                self.state.velocity.2 / speed,
            );
            
            forces.0 -= drag_force * velocity_unit.0;
            forces.1 -= drag_force * velocity_unit.1;
            forces.2 -= drag_force * velocity_unit.2;
        }
        
        // Wind effects
        let wind_force = self.calculate_wind_force();
        forces.0 += wind_force.0;
        forces.1 += wind_force.1;
        forces.2 += wind_force.2;
        
        forces
    }

    /// Calculate air density based on environmental conditions
    fn calculate_air_density(&self) -> f64 {
        // Standard air density at sea level: 1.225 kg/m³
        let standard_density = 1.225;
        let density_factor = self.parameters.environment.air_density_factor();
        standard_density * density_factor
    }

    /// Calculate drag coefficient based on speed
    fn calculate_drag_coefficient(&self, speed: f64) -> f64 {
        // Simplified drag coefficient calculation
        // In reality, this would be much more complex and depend on projectile shape
        let mach_number = speed / 343.0; // Speed of sound at 20°C
        
        if mach_number < 0.8 {
            0.3 // Subsonic
        } else if mach_number < 1.2 {
            0.5 // Transonic
        } else {
            0.4 // Supersonic
        }
    }

    /// Calculate wind force effects
    fn calculate_wind_force(&self) -> (f64, f64, f64) {
        let wind_speed = self.parameters.environment.wind_speed_mps;
        let wind_direction = self.parameters.environment.wind_direction_deg.to_radians();
        
        // Wind velocity components
        let wind_velocity = (
            wind_speed * wind_direction.cos(),
            wind_speed * wind_direction.sin(),
            0.0, // Assume horizontal wind
        );
        
        // Relative velocity between projectile and air
        let relative_velocity = (
            self.state.velocity.0 - wind_velocity.0,
            self.state.velocity.1 - wind_velocity.1,
            self.state.velocity.2 - wind_velocity.2,
        );
        
        let relative_speed = (relative_velocity.0.powi(2) + 
                             relative_velocity.1.powi(2) + 
                             relative_velocity.2.powi(2)).sqrt();
        
        if relative_speed > 0.0 {
            let air_density = self.calculate_air_density();
            let cross_sectional_area = PI * (self.parameters.projectile.diameter_m / 2.0).powi(2);
            
            // Simplified wind force calculation
            let wind_force_magnitude = 0.1 * air_density * relative_speed * cross_sectional_area;
            
            let relative_unit = (
                relative_velocity.0 / relative_speed,
                relative_velocity.1 / relative_speed,
                relative_velocity.2 / relative_speed,
            );
            
            (
                wind_force_magnitude * relative_unit.0,
                wind_force_magnitude * relative_unit.1,
                wind_force_magnitude * relative_unit.2,
            )
        } else {
            (0.0, 0.0, 0.0)
        }
    }

    /// Update flight status based on current state
    fn update_flight_status(&mut self) {
        // Check if projectile has hit the ground
        if self.state.position.2 <= 0.0 {
            self.state.status = FlightStatus::GroundImpact;
            return;
        }
        
        // Check if simulation has timed out
        if self.state.time >= self.parameters.max_time {
            self.state.status = FlightStatus::Timeout;
            return;
        }
        
        // Check if projectile has reached maximum reasonable range
        let range = (self.state.position.0.powi(2) + self.state.position.1.powi(2)).sqrt();
        if range > 50000.0 { // 50 km maximum range
            self.state.status = FlightStatus::MaxRange;
            return;
        }
    }

    /// Get current projectile state
    pub fn get_state(&self) -> &ProjectileState {
        &self.state
    }
}

impl ProjectileState {
    /// Create initial projectile state from parameters
    pub fn new(parameters: &BallisticsParameters) -> Self {
        let launch_angle_rad = parameters.projectile.launch_angle_deg.to_radians();
        let launch_azimuth_rad = parameters.projectile.launch_azimuth_deg.to_radians();
        
        let initial_velocity = (
            parameters.projectile.initial_velocity * launch_angle_rad.cos() * launch_azimuth_rad.cos(),
            parameters.projectile.initial_velocity * launch_angle_rad.cos() * launch_azimuth_rad.sin(),
            parameters.projectile.initial_velocity * launch_angle_rad.sin(),
        );
        
        Self {
            position: (0.0, 0.0, 0.0), // Start at origin
            velocity: initial_velocity,
            time: 0.0,
            status: FlightStatus::InFlight,
        }
    }
}

impl Default for BallisticsParameters {
    fn default() -> Self {
        Self {
            time_step: 0.01, // 10ms
            max_time: 60.0,  // 1 minute
            projectile: ProjectileCharacteristics::default(),
            environment: EnvironmentalConditions::default(),
        }
    }
}

impl Default for ProjectileCharacteristics {
    fn default() -> Self {
        Self {
            mass_kg: 0.004,        // 4 grams (typical small caliber)
            diameter_m: 0.00556,   // 5.56mm
            ballistic_coefficient: 0.3,
            initial_velocity: 900.0, // 900 m/s
            launch_angle_deg: 0.0,   // Horizontal
            launch_azimuth_deg: 0.0, // Due east
        }
    }
}
