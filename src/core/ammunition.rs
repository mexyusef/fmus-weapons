//! Ammunition types and traits for various weapon systems

use std::collections::HashMap;
use crate::core::damage::{DamageEffect};

/// Generic ammunition characteristics
#[derive(Debug, Clone)]
pub struct AmmoCharacteristics {
    /// Name of the ammunition
    pub name: String,
    /// Caliber in millimeters
    pub caliber_mm: f64,
    /// Weight in grams
    pub weight_g: f64,
    /// Muzzle velocity in m/s
    pub muzzle_velocity_mps: f64,
    /// Effective range in meters
    pub effective_range_m: f64,
    /// Maximum range in meters
    pub maximum_range_m: f64,
    /// Penetration value in mm of RHA at 100m
    pub penetration_mm_at_100m: Option<f64>,
    /// Ballistic coefficient
    pub ballistic_coefficient: f64,
    /// Damage effects
    pub damage_effects: Vec<DamageEffect>,
}

/// Ammunition trait for all types of ammunition
pub trait Ammunition {
    /// Get the name of the ammunition
    fn name(&self) -> &str;

    /// Get the caliber of the ammunition in millimeters
    fn caliber_mm(&self) -> f64;

    /// Get the weight of the ammunition in grams
    fn weight_g(&self) -> f64;

    /// Get the muzzle velocity of the ammunition in meters per second
    fn muzzle_velocity_mps(&self) -> f64;

    /// Get the effective range of the ammunition in meters
    fn effective_range_m(&self) -> f64;

    /// Get the maximum range of the ammunition in meters
    fn maximum_range_m(&self) -> f64;

    /// Get the ballistic coefficient of the ammunition
    fn ballistic_coefficient(&self) -> f64;

    /// Get the penetration value at a specific range
    fn penetration_at_range(&self, range_m: f64) -> Option<f64>;

    /// Calculate the velocity at a specific range
    fn velocity_at_range(&self, range_m: f64) -> f64;

    /// Calculate the energy at a specific range in joules
    fn energy_at_range(&self, range_m: f64) -> f64;

    /// Calculate time of flight to target
    fn time_of_flight(&self, range_m: f64) -> f64;

    /// Get the damage effects of the ammunition
    fn damage_effects(&self) -> &[DamageEffect];
}

/// Default implementation of the Ammunition trait
impl Ammunition for AmmoCharacteristics {
    fn name(&self) -> &str {
        &self.name
    }

    fn caliber_mm(&self) -> f64 {
        self.caliber_mm
    }

    fn weight_g(&self) -> f64 {
        self.weight_g
    }

    fn muzzle_velocity_mps(&self) -> f64 {
        self.muzzle_velocity_mps
    }

    fn effective_range_m(&self) -> f64 {
        self.effective_range_m
    }

    fn maximum_range_m(&self) -> f64 {
        self.maximum_range_m
    }

    fn ballistic_coefficient(&self) -> f64 {
        self.ballistic_coefficient
    }

    fn penetration_at_range(&self, range_m: f64) -> Option<f64> {
        if let Some(pen_at_100m) = self.penetration_mm_at_100m {
            // Simple model for penetration decay with distance
            let ratio = if range_m <= 100.0 {
                1.0 + (1.0 - range_m / 100.0) * 0.1
            } else {
                let decay_factor = 0.8_f64.powf((range_m - 100.0) / 100.0);
                decay_factor
            };

            Some(pen_at_100m * ratio)
        } else {
            None
        }
    }

    fn velocity_at_range(&self, range_m: f64) -> f64 {
        // Simplified velocity decay model
        // In reality, this would use more complex ballistic models
        let decay_factor = (-range_m / 1000.0 * (1.0 / self.ballistic_coefficient)).exp();
        self.muzzle_velocity_mps * decay_factor
    }

    fn energy_at_range(&self, range_m: f64) -> f64 {
        // E = 0.5 * m * v^2
        // Convert weight from grams to kg
        let mass_kg = self.weight_g / 1000.0;
        let velocity = self.velocity_at_range(range_m);

        0.5 * mass_kg * velocity * velocity
    }

    fn time_of_flight(&self, range_m: f64) -> f64 {
        let avg_velocity = (self.muzzle_velocity_mps + self.velocity_at_range(range_m)) / 2.0;
        range_m / avg_velocity
    }

    fn damage_effects(&self) -> &[DamageEffect] {
        &self.damage_effects
    }
}

/// Ammunition types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AmmoType {
    /// Standard ball ammunition
    Ball,
    /// Armor piercing
    ArmorPiercing,
    /// Armor piercing incendiary
    ArmorPiercingIncendiary,
    /// Armor piercing discarding sabot
    APDS,
    /// Armor piercing fin stabilized discarding sabot
    APFSDS,
    /// High explosive
    HighExplosive,
    /// High explosive anti-tank
    HEAT,
    /// High explosive squash head
    HESH,
    /// Canister/Shotgun
    Canister,
    /// Tracer
    Tracer,
    /// Illumination
    Illumination,
    /// Smoke
    Smoke,
    /// Incendiary
    Incendiary,
    /// Flechette
    Flechette,
}

/// Trait for small arms ammunition
pub trait SmallArmsAmmo: Ammunition {
    /// Get the type of small arms ammunition
    fn ammo_type(&self) -> AmmoType;

    /// Check if this ammunition is subsonic
    fn is_subsonic(&self) -> bool;

    /// Get the sectional density of the bullet
    fn sectional_density(&self) -> f64;

    /// Calculate the drop at a specific distance in centimeters
    fn drop_at_distance(&self, distance_m: f64) -> f64;

    /// Calculate the drift due to wind at a specific distance
    fn wind_drift(&self, distance_m: f64, wind_speed_mps: f64, wind_angle_degrees: f64) -> f64;
}

/// Trait for artillery ammunition
pub trait ArtilleryAmmo: Ammunition {
    /// Get the type of artillery ammunition
    fn ammo_type(&self) -> AmmoType;

    /// Get the explosive filler weight in kilograms
    fn explosive_weight_kg(&self) -> f64;

    /// Calculate the blast radius in meters
    fn blast_radius_m(&self) -> f64;

    /// Calculate casualty radius in meters
    fn casualty_radius_m(&self) -> f64;

    /// Calculate fragmentation count
    fn fragmentation_count(&self) -> u32;

    /// Get the fuze type
    fn fuze_type(&self) -> &str;

    /// Calculate the flight time for a given range and elevation
    fn flight_time(&self, distance_m: f64, elevation_degrees: f64) -> f64;
}

/// Trait for rocket and missile ammunition
pub trait RocketAmmo: Ammunition {
    /// Get the propellant weight in kilograms
    fn propellant_weight_kg(&self) -> f64;

    /// Get the warhead weight in kilograms
    fn warhead_weight_kg(&self) -> f64;

    /// Get the propulsion type
    fn propulsion_type(&self) -> &str;

    /// Calculate the flight time for a given range
    fn flight_time(&self, distance_m: f64) -> f64;

    /// Get the guidance system, if any
    fn guidance_system(&self) -> Option<&str>;

    /// Check if this rocket has a proximity fuze
    fn has_proximity_fuze(&self) -> bool;

    /// Get the minimum engagement range in meters
    fn minimum_engagement_range_m(&self) -> f64;
}

/// Magazine or ammunition container
#[derive(Debug, Clone)]
pub struct Magazine<T: Ammunition> {
    /// Name of the magazine
    pub name: String,
    /// Capacity of the magazine
    pub capacity: usize,
    /// Current count of rounds
    pub current_count: usize,
    /// Type of ammunition in the magazine
    pub ammo_type: T,
    /// Weight of the magazine when empty in grams
    pub empty_weight_g: f64,
}

impl<T: Ammunition + Clone> Magazine<T> {
    /// Create a new full magazine
    pub fn new(name: String, capacity: usize, ammo_type: T, empty_weight_g: f64) -> Self {
        Self {
            name,
            capacity,
            current_count: capacity,
            ammo_type,
            empty_weight_g,
        }
    }

    /// Create a new magazine with a specific load
    pub fn with_load(name: String, capacity: usize, current_count: usize, ammo_type: T, empty_weight_g: f64) -> Self {
        Self {
            name,
            capacity,
            current_count: current_count.min(capacity),
            ammo_type,
            empty_weight_g,
        }
    }

    /// Get the total weight of the magazine in grams
    pub fn total_weight_g(&self) -> f64 {
        self.empty_weight_g + (self.current_count as f64 * self.ammo_type.weight_g())
    }

    /// Check if the magazine is empty
    pub fn is_empty(&self) -> bool {
        self.current_count == 0
    }

    /// Check if the magazine is full
    pub fn is_full(&self) -> bool {
        self.current_count == self.capacity
    }

    /// Get the fill percentage
    pub fn fill_percentage(&self) -> f64 {
        (self.current_count as f64 / self.capacity as f64) * 100.0
    }

    /// Add rounds to the magazine
    pub fn add_rounds(&mut self, count: usize) -> usize {
        let space_available = self.capacity - self.current_count;
        let added = count.min(space_available);
        self.current_count += added;
        added
    }

    /// Remove rounds from the magazine
    pub fn remove_rounds(&mut self, count: usize) -> usize {
        let removed = count.min(self.current_count);
        self.current_count -= removed;
        removed
    }
}

/// Ammunition storage and management
#[derive(Debug)]
pub struct AmmoStorage<T: Ammunition + Clone> {
    /// Available ammunition types and their counts
    pub ammunition: HashMap<String, (T, usize)>,
    /// Available magazines
    pub magazines: Vec<Magazine<T>>,
    /// Maximum capacity for each ammunition type
    pub capacity: HashMap<String, usize>,
}

impl<T: Ammunition + Clone> AmmoStorage<T> {
    /// Create a new empty ammunition storage
    pub fn new() -> Self {
        Self {
            ammunition: HashMap::new(),
            magazines: Vec::new(),
            capacity: HashMap::new(),
        }
    }

    /// Add ammunition to storage
    pub fn add_ammunition(&mut self, ammo: T, count: usize) -> usize {
        let ammo_name = ammo.name().to_string();

        // Check capacity
        let max_capacity = *self.capacity.get(&ammo_name).unwrap_or(&usize::MAX);
        let current_count = self.ammunition.get(&ammo_name).map_or(0, |(_, c)| *c);

        let space_available = max_capacity.saturating_sub(current_count);
        let to_add = count.min(space_available);

        if to_add > 0 {
            self.ammunition
                .entry(ammo_name)
                .and_modify(|(_, c)| *c += to_add)
                .or_insert((ammo, to_add));
        }

        to_add
    }

    /// Remove ammunition from storage
    pub fn remove_ammunition(&mut self, ammo_name: &str, count: usize) -> usize {
        if let Some((_, current_count)) = self.ammunition.get_mut(ammo_name) {
            let to_remove = count.min(*current_count);
            *current_count -= to_remove;

            // Remove entry if count reaches zero
            if *current_count == 0 {
                self.ammunition.remove(ammo_name);
            }

            to_remove
        } else {
            0
        }
    }

    /// Add a magazine to storage
    pub fn add_magazine(&mut self, magazine: Magazine<T>) {
        self.magazines.push(magazine);
    }

    /// Remove a magazine from storage
    pub fn remove_magazine(&mut self, index: usize) -> Option<Magazine<T>> {
        if index < self.magazines.len() {
            Some(self.magazines.remove(index))
        } else {
            None
        }
    }

    /// Get total weight of all stored ammunition in kilograms
    pub fn total_weight_kg(&self) -> f64 {
        let ammo_weight: f64 = self.ammunition
            .values()
            .map(|(ammo, count)| ammo.weight_g() * (*count as f64))
            .sum();

        let magazine_weight: f64 = self.magazines
            .iter()
            .map(|mag| mag.total_weight_g())
            .sum();

        // Convert from grams to kilograms
        (ammo_weight + magazine_weight) / 1000.0
    }

    /// Set capacity for an ammunition type
    pub fn set_capacity(&mut self, ammo_name: &str, capacity: usize) {
        self.capacity.insert(ammo_name.to_string(), capacity);
    }

    /// Get available ammunition count by name
    pub fn get_ammo_count(&self, ammo_name: &str) -> usize {
        self.ammunition.get(ammo_name).map_or(0, |(_, count)| *count)
    }

    /// Load a magazine from storage
    pub fn load_magazine(&mut self, magazine_index: usize, ammo_name: &str, count: usize) -> usize {
        // Check if we have the ammunition
        let available = self.get_ammo_count(ammo_name);
        if available == 0 || magazine_index >= self.magazines.len() {
            return 0;
        }

        // Calculate how many rounds to load
        let magazine_capacity = self.magazines[magazine_index].capacity;
        let magazine_current = self.magazines[magazine_index].current_count;
        let to_load = count.min(available).min(magazine_capacity - magazine_current);

        // Remove from storage
        self.remove_ammunition(ammo_name, to_load);

        // Add to magazine
        self.magazines[magazine_index].current_count += to_load;

        to_load
    }
}
