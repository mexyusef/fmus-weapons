//! Error types for the weapons library

use thiserror::Error;

/// Result type alias for weapon operations
pub type Result<T> = std::result::Result<T, WeaponError>;

/// Main error type for weapon operations
#[derive(Error, Debug)]
pub enum WeaponError {
    /// The weapon is not loaded with ammunition
    #[error("Weapon is not loaded")]
    NotLoaded,

    /// The weapon is jammed and cannot fire
    #[error("Weapon is jammed")]
    Jammed,

    /// The weapon overheated and cannot fire
    #[error("Weapon is overheated")]
    Overheated,

    /// The magazine is empty
    #[error("Magazine is empty")]
    EmptyMagazine,

    /// The ammunition is incompatible with this weapon
    #[error("Incompatible ammunition: {0}")]
    IncompatibleAmmo(String),

    /// The weapon is damaged and cannot function properly
    #[error("Weapon is damaged: {0}")]
    Damaged(String),

    /// The safety is on and the weapon cannot fire
    #[error("Safety is on")]
    SafetyOn,

    /// The maximum effective range has been exceeded
    #[error("Target beyond effective range")]
    BeyondEffectiveRange,

    /// General malfunction of the weapon
    #[error("Weapon malfunction: {0}")]
    Malfunction(String),

    /// No ammunition available
    #[error("No ammunition available")]
    NoAmmo,

    /// Weapon is not operational
    #[error("Weapon is not operational")]
    NotOperational,
}

/// Error type for deployment operations
#[derive(Error, Debug)]
pub enum DeploymentError {
    /// Insufficient space to deploy the weapon
    #[error("Insufficient space for deployment")]
    InsufficientSpace,

    /// Unsuitable terrain for deployment
    #[error("Unsuitable terrain: {0}")]
    UnsuitableTerrain(String),

    /// Insufficient crew members to deploy
    #[error("Insufficient crew members")]
    InsufficientCrew,

    /// The weapon is damaged and cannot be deployed
    #[error("Weapon damaged: {0}")]
    WeaponDamaged(String),

    /// The weapon is already deployed
    #[error("Weapon already deployed")]
    AlreadyDeployed,

    /// The weapon is not deployed
    #[error("Weapon not deployed")]
    NotDeployed,

    /// Missing essential components for deployment
    #[error("Missing components: {0}")]
    MissingComponents(String),
}

/// Error type for ammunition operations
#[derive(Error, Debug)]
pub enum AmmoError {
    /// The ammunition is defective
    #[error("Defective ammunition")]
    Defective,

    /// The ammunition type is incompatible
    #[error("Incompatible ammunition type")]
    IncompatibleType,

    /// The ammunition has expired or degraded
    #[error("Expired ammunition")]
    Expired,

    /// The ammunition has been damaged
    #[error("Damaged ammunition: {0}")]
    Damaged(String),
}

/// Error type for ballistic calculations
#[derive(Error, Debug)]
pub enum BallisticsError {
    /// Invalid initial conditions for trajectory calculation
    #[error("Invalid initial conditions: {0}")]
    InvalidInitialConditions(String),

    /// Calculation failed due to numerical issues
    #[error("Calculation failed: {0}")]
    CalculationFailed(String),

    /// Environmental conditions outside of supported range
    #[error("Unsupported environmental conditions: {0}")]
    UnsupportedEnvironment(String),

    /// The target is unreachable with current configuration
    #[error("Target unreachable")]
    TargetUnreachable,
}

/// Error type for simulation operations
#[derive(Error, Debug)]
pub enum SimulationError {
    /// No weapon specified for simulation
    #[error("No weapon specified")]
    NoWeaponSpecified,

    /// No ammunition specified for simulation
    #[error("No ammunition specified")]
    NoAmmoSpecified,

    /// No target specified for simulation
    #[error("No target specified")]
    NoTargetSpecified,

    /// Invalid simulation parameters
    #[error("Invalid simulation parameters: {0}")]
    InvalidParameters(String),

    /// Simulation calculation failed
    #[error("Simulation failed: {0}")]
    SimulationFailed(String),

    /// Other errors during simulation
    #[error("Other simulation error: {0}")]
    Other(String),
}

/// Status of a weapon after firing
#[derive(Debug, Clone, PartialEq)]
pub enum FiringStatus {
    /// The weapon fired successfully
    Success,
    /// The weapon is empty
    Empty,
    /// The weapon jammed
    Jammed,
    /// The weapon malfunctioned
    Malfunction,
    /// The weapon overheated
    Overheated,
}

/// Status of a weapon deployment
#[derive(Debug, Clone, PartialEq)]
pub enum DeploymentStatus {
    /// The weapon is fully deployed and ready
    Deployed,
    /// The weapon is partially deployed
    PartiallyDeployed,
    /// The weapon is stowed/packed
    Stowed,
    /// The weapon is in transit
    InTransit,
}

/// Outcome of firing a weapon
#[derive(Debug, Clone)]
pub struct FiringOutcome {
    /// Status of the weapon after firing
    pub status: FiringStatus,
    /// Number of rounds fired
    pub rounds_fired: u32,
    /// Trajectory of the fired projectile if available
    pub trajectory: Option<Trajectory>,
}

/// Simplified trajectory data
#[derive(Debug, Clone)]
pub struct Trajectory {
    /// Maximum height reached
    pub max_height: f64,
    /// Time of flight
    pub time_of_flight: f64,
    /// Impact velocity
    pub impact_velocity: f64,
    /// Drift due to wind and other factors
    pub drift: f64,
}

/// Maintenance report for a weapon
#[derive(Debug, Clone)]
pub struct MaintenanceReport {
    /// Overall condition (0.0 to 1.0)
    pub condition: f64,
    /// Issues that need attention
    pub issues: Vec<String>,
    /// Estimated remaining service life
    pub remaining_service_life: Option<f64>,
    /// Parts that need replacement
    pub parts_to_replace: Vec<String>,
}
