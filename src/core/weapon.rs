//! Core weapon trait and supporting types

use std::fmt::{Debug, Display};
use crate::core::{FiringOutcome, MaintenanceReport, WeaponError};

/// Basic weapon characteristics
#[derive(Debug, Clone)]
pub struct WeaponCharacteristics {
    /// Name of the weapon
    pub name: String,
    /// Official designation
    pub designation: String,
    /// Weapon category
    pub category: WeaponCategory,
    /// Weight in kilograms
    pub weight_kg: f64,
    /// Overall length in millimeters
    pub length_mm: f64,
    /// Width in millimeters
    pub width_mm: f64,
    /// Height in millimeters
    pub height_mm: f64,
    /// Country of origin
    pub country_of_origin: String,
    /// Year of introduction
    pub year_introduced: Option<u32>,
    /// Manufacturer
    pub manufacturer: String,
}

/// Categories of weapons
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WeaponCategory {
    /// Handguns (pistols, revolvers)
    Pistol,
    /// Rifles, carbines, assault rifles
    Rifle,
    /// Shotguns
    Shotgun,
    /// Submachine guns
    SubmachineGun,
    /// Light machine guns
    LightMachineGun,
    /// General purpose machine guns
    GeneralPurposeMachineGun,
    /// Heavy machine guns
    HeavyMachineGun,
    /// Anti-tank rifles
    AntiTankRifle,
    /// Sniper rifles
    SniperRifle,
    /// Designated marksman rifles
    DesignatedMarksmanRifle,
    /// Grenade launchers
    GrenadeLauncher,
    /// Rocket launchers (RPG)
    RocketLauncher,
    /// Anti-tank guided missiles
    AntiTankGuidedMissile,
    /// Man-portable air-defense systems
    ManPortableAirDefenseSystem,
    /// Hand grenades
    HandGrenade,
    /// Land mines
    LandMine,
    /// Claymore mines
    ClaymoreMine,
    /// Improvised explosive devices
    ImprovisedExplosiveDevice,
    /// Mortars
    Mortar,
    /// Howitzers
    Howitzer,
    /// Field guns
    FieldGun,
    /// Rocket artillery
    RocketArtillery,
    /// General purpose bombs
    GeneralPurposeBomb,
    /// Guided bombs
    GuidedBomb,
    /// Penetration bombs (bunker busters)
    PenetrationBomb,
    /// Fragmentation bombs
    FragmentationBomb,
    /// Cluster bombs
    ClusterBomb,
    /// Incendiary bombs
    IncendiaryBomb,
    /// Tank guns
    TankGun,
    /// Autocannons
    Autocannon,
    /// Naval guns
    NavalGun,
    /// Anti-aircraft guns
    AntiAircraftGun,
    /// Close-in weapon systems
    CloseInWeaponSystem,
    /// Laser weapons
    LaserWeapon,
    /// Electromagnetic pulse weapons
    ElectromagneticPulseWeapon,
    /// Combat knives and bayonets
    Melee,
    /// Other weapons not categorized above
    Other,
}

impl Display for WeaponCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WeaponCategory::Pistol => write!(f, "Pistol"),
            WeaponCategory::Rifle => write!(f, "Rifle"),
            WeaponCategory::Shotgun => write!(f, "Shotgun"),
            WeaponCategory::SubmachineGun => write!(f, "Submachine Gun"),
            WeaponCategory::LightMachineGun => write!(f, "Light Machine Gun"),
            WeaponCategory::GeneralPurposeMachineGun => write!(f, "General Purpose Machine Gun"),
            WeaponCategory::HeavyMachineGun => write!(f, "Heavy Machine Gun"),
            WeaponCategory::AntiTankRifle => write!(f, "Anti-Tank Rifle"),
            WeaponCategory::SniperRifle => write!(f, "Sniper Rifle"),
            WeaponCategory::DesignatedMarksmanRifle => write!(f, "Designated Marksman Rifle"),
            WeaponCategory::GrenadeLauncher => write!(f, "Grenade Launcher"),
            WeaponCategory::RocketLauncher => write!(f, "Rocket Launcher"),
            WeaponCategory::AntiTankGuidedMissile => write!(f, "Anti-Tank Guided Missile"),
            WeaponCategory::ManPortableAirDefenseSystem => write!(f, "Man-Portable Air-Defense System"),
            WeaponCategory::HandGrenade => write!(f, "Hand Grenade"),
            WeaponCategory::LandMine => write!(f, "Land Mine"),
            WeaponCategory::ClaymoreMine => write!(f, "Claymore Mine"),
            WeaponCategory::ImprovisedExplosiveDevice => write!(f, "Improvised Explosive Device"),
            WeaponCategory::Mortar => write!(f, "Mortar"),
            WeaponCategory::Howitzer => write!(f, "Howitzer"),
            WeaponCategory::FieldGun => write!(f, "Field Gun"),
            WeaponCategory::RocketArtillery => write!(f, "Rocket Artillery"),
            WeaponCategory::GeneralPurposeBomb => write!(f, "General Purpose Bomb"),
            WeaponCategory::GuidedBomb => write!(f, "Guided Bomb"),
            WeaponCategory::PenetrationBomb => write!(f, "Penetration Bomb"),
            WeaponCategory::FragmentationBomb => write!(f, "Fragmentation Bomb"),
            WeaponCategory::ClusterBomb => write!(f, "Cluster Bomb"),
            WeaponCategory::IncendiaryBomb => write!(f, "Incendiary Bomb"),
            WeaponCategory::TankGun => write!(f, "Tank Gun"),
            WeaponCategory::Autocannon => write!(f, "Autocannon"),
            WeaponCategory::NavalGun => write!(f, "Naval Gun"),
            WeaponCategory::AntiAircraftGun => write!(f, "Anti-Aircraft Gun"),
            WeaponCategory::CloseInWeaponSystem => write!(f, "Close-In Weapon System"),
            WeaponCategory::LaserWeapon => write!(f, "Laser Weapon"),
            WeaponCategory::ElectromagneticPulseWeapon => write!(f, "Electromagnetic Pulse Weapon"),
            WeaponCategory::Melee => write!(f, "Melee Weapon"),
            WeaponCategory::Other => write!(f, "Other Weapon"),
        }
    }
}

/// Information about a weapon
#[derive(Debug, Clone)]
pub struct WeaponInfo {
    /// Name of the weapon
    pub name: String,
    /// Official military designation
    pub designation: String,
    /// Country of origin
    pub country: String,
    /// Year introduced
    pub year: Option<u16>,
    /// Manufacturer
    pub manufacturer: String,
    /// Variants of this weapon
    pub variants: Vec<String>,
}

/// Basic weapon stats
#[derive(Debug, Clone)]
pub struct WeaponStats {
    /// Weight in kilograms
    pub weight_kg: f64,
    /// Length in meters
    pub length_m: f64,
    /// Barrel length in meters (if applicable)
    pub barrel_length_m: Option<f64>,
    /// Caliber or diameter of projectile
    pub caliber: String,
    /// Effective range in meters
    pub effective_range_m: f64,
    /// Maximum range in meters
    pub maximum_range_m: f64,
    /// Rate of fire in rounds per minute (if applicable)
    pub rate_of_fire_rpm: Option<u32>,
    /// Muzzle velocity in meters per second (if applicable)
    pub muzzle_velocity_mps: Option<f64>,
    /// Magazine capacity (if applicable)
    pub magazine_capacity: Option<u32>,
    /// Number of barrels
    pub barrel_count: u8,
    /// Current reliability rating (0.0 to 1.0)
    pub reliability: f64,
    /// Current accuracy rating (0.0 to 1.0)
    pub accuracy: f64,
    /// Explosive yield in TNT equivalent (if applicable)
    pub explosive_yield_kg: Option<f64>,
}

/// The core trait that all weapons implement
pub trait Weapon: Debug {
    /// Get the name of the weapon
    fn name(&self) -> &str;

    /// Get the official designation of the weapon
    fn designation(&self) -> &str;

    /// Get the category of the weapon
    fn category(&self) -> WeaponCategory;

    /// Fire the weapon
    fn fire(&mut self) -> Result<FiringOutcome, WeaponError>;

    /// Reload the weapon
    fn reload(&mut self) -> Result<(), WeaponError>;

    /// Perform maintenance on the weapon
    fn maintenance(&mut self) -> Result<MaintenanceReport, WeaponError>;

    /// Get the weapon's statistics
    fn stats(&self) -> WeaponStats;

    /// Get detailed information about the weapon
    fn info(&self) -> WeaponInfo;

    /// Check if the weapon is loaded
    fn is_loaded(&self) -> bool;

    /// Check if the weapon is operational
    fn is_operational(&self) -> bool;

    /// Get the condition of the weapon (0.0 to 1.0)
    fn condition(&self) -> f64;

    /// Get the weight of the weapon in kilograms
    fn weight_kg(&self) -> f64;

    /// Get the length of the weapon in millimeters
    fn length_mm(&self) -> f64;
}

/// For weapons with magazines
pub trait MagazineFed {
    /// Get the current number of rounds in the magazine
    fn rounds_remaining(&self) -> u32;

    /// Get the total magazine capacity
    fn magazine_capacity(&self) -> u32;

    /// Change the magazine
    fn change_magazine(&mut self) -> Result<(), WeaponError>;

    /// Check if a magazine is loaded
    fn has_magazine(&self) -> bool;
}

/// For weapons that require ammunition
pub trait Reloadable {
    /// Load a specific type of ammunition
    fn load_ammo(&mut self, ammo_type: &str, quantity: u32) -> Result<(), WeaponError>;

    /// Check if the weapon accepts a specific type of ammunition
    fn accepts_ammo(&self, ammo_type: &str) -> bool;

    /// Get the currently loaded ammunition type
    fn loaded_ammo_type(&self) -> Option<String>;
}

/// For weapons that can fire automatically
pub trait Automatic {
    /// Switch between fire modes
    fn switch_fire_mode(&mut self, mode: FireMode) -> Result<(), WeaponError>;

    /// Get the current fire mode
    fn fire_mode(&self) -> FireMode;

    /// Get all available fire modes
    fn available_fire_modes(&self) -> Vec<FireMode>;

    /// Fire a burst with a specific number of rounds
    fn fire_burst(&mut self, rounds: u32) -> Result<FiringOutcome, WeaponError>;
}

/// Fire modes for automatic weapons
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FireMode {
    /// Single shot
    Single,
    /// Burst fire (fixed number of rounds)
    Burst(u8),
    /// Fully automatic
    Automatic,
}

/// For weapons that are crew-served
pub trait CrewServed {
    /// Get the minimum number of crew members required
    fn min_crew(&self) -> u8;

    /// Get the optimal number of crew members
    fn optimal_crew(&self) -> u8;

    /// Calculate the efficiency based on current crew count
    fn calculate_efficiency(&self, crew_count: u8) -> f64;

    /// Check if the weapon has enough crew to operate
    fn has_sufficient_crew(&self, crew_count: u8) -> bool;
}

/// For weapons capable of indirect fire
pub trait IndirectFire {
    /// Set the elevation angle in degrees
    fn set_elevation(&mut self, degrees: f64) -> Result<(), WeaponError>;

    /// Set the azimuth (direction) in degrees
    fn set_azimuth(&mut self, degrees: f64) -> Result<(), WeaponError>;

    /// Get the current elevation in degrees
    fn elevation(&self) -> f64;

    /// Get the current azimuth in degrees
    fn azimuth(&self) -> f64;

    /// Calculate the elevation needed for a specific distance
    fn calculate_elevation_for_distance(&self, distance_m: f64) -> Result<f64, WeaponError>;
}

/// For explosive ordnance
pub trait ExplosiveOrdnance {
    /// Get the explosive yield in kilograms of TNT equivalent
    fn explosive_yield_kg(&self) -> f64;

    /// Get the blast radius in meters
    fn blast_radius_m(&self) -> f64;

    /// Get the type of explosive used
    fn explosive_type(&self) -> &str;

    /// Calculate damage at a specific distance from the blast center
    fn calculate_damage_at_distance(&self, distance_m: f64) -> f64;

    /// Arm the explosive
    fn arm(&mut self) -> Result<(), WeaponError>;

    /// Disarm the explosive
    fn disarm(&mut self) -> Result<(), WeaponError>;

    /// Check if the explosive is armed
    fn is_armed(&self) -> bool;
}

/// For guided weapons
pub trait Guided {
    /// Get the guidance type
    fn guidance_type(&self) -> GuidanceType;

    /// Set a target for the guided weapon
    fn set_target(&mut self, target: Target) -> Result<(), WeaponError>;

    /// Calculate the probability of hit
    fn probability_of_hit(&self) -> f64;

    /// Check if the weapon has a lock on the target
    fn has_target_lock(&self) -> bool;

    /// Calculate time to target
    fn time_to_target(&self) -> Option<f64>;
}

/// Types of guidance systems
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuidanceType {
    /// Laser guidance
    Laser,
    /// Infrared (heat-seeking) guidance
    Infrared,
    /// Radar guidance
    Radar,
    /// Wire guidance
    Wire,
    /// GPS guidance
    GPS,
    /// Inertial Navigation System guidance
    INS,
    /// Television guidance
    Television,
    /// Command guidance
    Command,
    /// Multiple guidance types (hybrid)
    Multiple,
}

/// Target information for guided weapons
#[derive(Debug, Clone)]
pub struct Target {
    /// Target coordinates
    pub coordinates: Option<(f64, f64, f64)>,
    /// Distance to target in meters
    pub distance_m: f64,
    /// Target velocity vector (if moving)
    pub velocity: Option<(f64, f64, f64)>,
    /// Target type/classification
    pub target_type: TargetType,
    /// Target dimensions (length, width, height)
    pub dimensions: Option<(f64, f64, f64)>,
}

/// Types of targets
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetType {
    /// Individual person
    Personnel,
    /// Light vehicle
    LightVehicle,
    /// Armored vehicle
    ArmoredVehicle,
    /// Main battle tank
    Tank,
    /// Building or structure
    Building,
    /// Bunker or fortification
    Bunker,
    /// Aircraft
    Aircraft,
    /// Vessel or ship
    Naval,
    /// Area target
    Area,
    /// Other target types
    Other,
}
