//! Deployment traits and functionality for weapons that require setup

use std::time::Duration;
use crate::core::{DeploymentError, DeploymentStatus};

/// Trait for weapons that need to be deployed before use
pub trait Deployable {
    /// Get the time required to set up the weapon
    fn setup_time(&self) -> Duration;

    /// Get the time required to tear down the weapon
    fn teardown_time(&self) -> Duration;

    /// Deploy the weapon
    fn deploy(&mut self) -> Result<DeploymentStatus, DeploymentError>;

    /// Undeploy (pack up) the weapon
    fn undeploy(&mut self) -> Result<(), DeploymentError>;

    /// Check if the weapon is currently deployed
    fn is_deployed(&self) -> bool;

    /// Get the current deployment status
    fn deployment_status(&self) -> DeploymentStatus;

    /// Get the minimum space required for deployment in square meters
    fn space_required(&self) -> f64;

    /// Get the crew required for optimal deployment
    fn deployment_crew(&self) -> u8;

    /// Get the list of required equipment for deployment
    fn required_equipment(&self) -> Vec<String>;

    /// Calculate deployment time with the given crew count
    fn calculate_deployment_time(&self, crew_count: u8) -> Duration {
        // Base deployment time
        let base_time = self.setup_time();

        // Optimal crew
        let optimal_crew = self.deployment_crew();

        // If crew count is at least optimal, use base time
        if crew_count >= optimal_crew {
            return base_time;
        }

        // Calculate time penalty based on crew shortage
        let crew_ratio = crew_count as f64 / optimal_crew as f64;
        let adjusted_seconds = (base_time.as_secs_f64() / crew_ratio) as u64;

        Duration::from_secs(adjusted_seconds)
    }

    /// Check if the terrain is suitable for deployment
    fn is_terrain_suitable(&self, terrain_type: &str, slope_degrees: f64) -> bool {
        // Default implementation - override for specific requirements
        match terrain_type {
            "mud" | "swamp" | "water" => false,
            _ => slope_degrees <= 15.0, // Most equipment needs relatively flat ground
        }
    }
}

/// Represents terrain conditions for deployment
#[derive(Debug, Clone)]
pub struct TerrainCondition {
    /// Type of terrain (e.g., "rocky", "sand", "grass")
    pub terrain_type: String,
    /// Slope in degrees
    pub slope_degrees: f64,
    /// Firmness factor (0.0 for very soft to 1.0 for very firm)
    pub firmness: f64,
    /// Overhead cover/concealment (0.0 for none to 1.0 for full)
    pub cover: f64,
    /// Line of sight quality (0.0 for none to 1.0 for excellent)
    pub line_of_sight: f64,
}

/// Deployment data for a weapon
#[derive(Debug, Clone)]
pub struct DeploymentData {
    /// Current deployment status
    pub status: DeploymentStatus,
    /// Time when the weapon was last deployed
    pub deployment_time: Option<String>,
    /// Location description
    pub location: Option<String>,
    /// Coordinates (latitude, longitude, altitude)
    pub coordinates: Option<(f64, f64, f64)>,
    /// Terrain conditions
    pub terrain: Option<TerrainCondition>,
    /// Current crew assigned
    pub crew_count: u8,
    /// Is the position fortified
    pub is_fortified: bool,
    /// Deployed accessories (e.g., "camouflage net", "ammunition supplies")
    pub accessories: Vec<String>,
}

/// Data about a deployment position
#[derive(Debug, Clone)]
pub struct DeploymentPosition {
    /// Position name or designation
    pub name: String,
    /// Coordinates (latitude, longitude, altitude)
    pub coordinates: (f64, f64, f64),
    /// Elevation in degrees
    pub elevation_degrees: f64,
    /// Azimuth in degrees
    pub azimuth_degrees: f64,
    /// Terrain conditions
    pub terrain: TerrainCondition,
    /// Field of fire arc (start_degrees, end_degrees)
    pub field_of_fire: (f64, f64),
    /// Concealment rating (0.0 to 1.0)
    pub concealment: f64,
    /// Cover/protection rating (0.0 to 1.0)
    pub cover: f64,
    /// Firing positions available
    pub firing_positions: u8,
    /// Notes about the position
    pub notes: Option<String>,
}

/// For weapons that can be emplaced in fixed positions
pub trait Emplaceable: Deployable {
    /// Emplace the weapon in a fixed position
    fn emplace(&mut self, position: &DeploymentPosition) -> Result<(), DeploymentError>;

    /// Displace from the current position
    fn displace(&mut self) -> Result<(), DeploymentError>;

    /// Check if the weapon is currently emplaced
    fn is_emplaced(&self) -> bool;

    /// Get the current emplacement position
    fn emplacement_position(&self) -> Option<&DeploymentPosition>;

    /// Get the time required to emplace the weapon
    fn emplacement_time(&self) -> Duration;

    /// Get the time required to displace the weapon
    fn displacement_time(&self) -> Duration;

    /// Add fortification to the emplacement
    fn fortify(&mut self, fortification_type: &str) -> Result<(), DeploymentError>;

    /// Calculate effectiveness at the current position (0.0 to 1.0)
    fn position_effectiveness(&self) -> f64;
}

/// For weapons that can be mounted on vehicles or other platforms
pub trait Mountable {
    /// Mount the weapon on a platform
    fn mount(&mut self, platform: &str) -> Result<(), DeploymentError>;

    /// Dismount the weapon from the current platform
    fn dismount(&mut self) -> Result<(), DeploymentError>;

    /// Check if the weapon is currently mounted
    fn is_mounted(&self) -> bool;

    /// Get the current platform
    fn current_platform(&self) -> Option<&str>;

    /// Get the time required to mount the weapon
    fn mounting_time(&self) -> Duration;

    /// Get the time required to dismount the weapon
    fn dismounting_time(&self) -> Duration;

    /// Get compatible platforms for this weapon
    fn compatible_platforms(&self) -> Vec<String>;

    /// Check if a specific platform is compatible
    fn is_platform_compatible(&self, platform: &str) -> bool;

    /// Calculate the stability factor on the current platform (0.0 to 1.0)
    fn platform_stability(&self) -> f64;
}

/// For weapons that can be carried by personnel
pub trait Carryable {
    /// Get the number of personnel required to carry the weapon
    fn carriers_required(&self) -> u8;

    /// Get the weight when being carried in kilograms
    fn carried_weight_kg(&self) -> f64;

    /// Get the time required to transition from carried to deployed
    fn deploy_from_carried_time(&self) -> Duration;

    /// Get the time required to transition from deployed to carried
    fn stow_for_carrying_time(&self) -> Duration;

    /// Check if the weapon is currently being carried
    fn is_being_carried(&self) -> bool;

    /// Calculate the mobility factor when carried (0.0 to 1.0)
    fn carried_mobility(&self) -> f64;

    /// Get the maximum movement speed when carried in m/s
    fn max_carried_speed_mps(&self) -> f64;
}

/// For weapons that can be airdropped
pub trait Airdroppable {
    /// Get the minimum safe drop altitude in meters
    fn min_drop_altitude_m(&self) -> f64;

    /// Get the maximum safe drop altitude in meters
    fn max_drop_altitude_m(&self) -> f64;

    /// Get the chute deployment timing in seconds after release
    fn chute_deployment_time_sec(&self) -> f64;

    /// Get the descent rate in meters per second
    fn descent_rate_mps(&self) -> f64;

    /// Get the time required to prepare for airdrop
    fn airdrop_preparation_time(&self) -> Duration;

    /// Get the time required to make the weapon operational after landing
    fn operationalize_after_drop_time(&self) -> Duration;

    /// Check if the weapon can be dropped in current configuration
    fn is_airdrop_ready(&self) -> bool;

    /// Get the drop package weight in kilograms
    fn airdrop_package_weight_kg(&self) -> f64;

    /// Get compatible aircraft for airdrop
    fn compatible_drop_aircraft(&self) -> Vec<String>;
}

/// For amphibious deployable weapons
pub trait WaterDeployable: Deployable {
    /// Get the maximum water depth for deployment in meters
    fn max_water_depth_m(&self) -> f64;

    /// Get the time required to deploy in water
    fn water_deployment_time(&self) -> Duration;

    /// Check if the weapon is waterproofed
    fn is_waterproofed(&self) -> bool;

    /// Get the maximum current speed for safe deployment in m/s
    fn max_current_speed_mps(&self) -> f64;

    /// Get the flotation equipment required
    fn required_flotation_equipment(&self) -> Vec<String>;

    /// Check if the weapon can be deployed in saltwater
    fn is_saltwater_compatible(&self) -> bool;

    /// Calculate effectiveness when deployed in water (0.0 to 1.0)
    fn water_deployment_effectiveness(&self) -> f64;
}
