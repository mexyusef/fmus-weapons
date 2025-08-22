//! Small arms module
//!
//! Defines traits and implementations for handguns, rifles, shotguns, and submachine guns

use std::collections::HashMap;
use crate::core::{Weapon, WeaponCharacteristics, WeaponCategory, WeaponStats, WeaponInfo, WeaponPerformance};
use crate::core::{FiringOutcome, MaintenanceReport, WeaponError};
use crate::core::ammunition::{Ammunition, Magazine, AmmoStorage};

/// Firing modes available for small arms
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FiringMode {
    /// Single shot
    Single,
    /// Burst fire (fixed number of rounds)
    Burst,
    /// Fully automatic
    Automatic,
}

/// Represents a small arm weapon
#[derive(Debug)]
pub struct SmallArm<T: Ammunition + Clone> {
    /// Basic weapon characteristics
    pub characteristics: WeaponCharacteristics,
    /// Current firing mode
    pub current_mode: FiringMode,
    /// Available firing modes
    pub available_modes: Vec<FiringMode>,
    /// Rate of fire in rounds per minute
    pub rate_of_fire: u32,
    /// Burst size (if burst mode is available)
    pub burst_size: Option<u32>,
    /// Magazine capacity
    pub magazine_capacity: usize,
    /// Current magazine
    pub current_magazine: Option<Magazine<T>>,
    /// Ammunition storage
    pub ammo_storage: AmmoStorage<T>,
    /// Barrel length in mm
    pub barrel_length_mm: f64,
    /// Performance statistics
    pub performance: WeaponPerformance,
    /// Sighting system
    pub sighting_system: String,
    /// Effective range in meters
    pub effective_range_m: f64,
    /// Maximum range in meters
    pub maximum_range_m: f64,
    /// Muzzle velocity bonus/penalty in m/s (due to barrel length)
    pub muzzle_velocity_modifier: f64,
    /// Suppressor attached
    pub has_suppressor: bool,
    /// Accessories and attachments
    pub attachments: HashMap<String, bool>,
}

impl<T: Ammunition + Clone> SmallArm<T> {
    /// Create a new small arm
    pub fn new(
        characteristics: WeaponCharacteristics,
        available_modes: Vec<FiringMode>,
        rate_of_fire: u32,
        magazine_capacity: usize,
        barrel_length_mm: f64,
        performance: WeaponPerformance,
        sighting_system: String,
        effective_range_m: f64,
        maximum_range_m: f64,
    ) -> Self {
        Self {
            characteristics,
            current_mode: available_modes.first().copied().unwrap_or(FiringMode::Single),
            available_modes,
            rate_of_fire,
            burst_size: None,
            magazine_capacity,
            current_magazine: None,
            ammo_storage: AmmoStorage::new(),
            barrel_length_mm,
            performance,
            sighting_system,
            effective_range_m,
            maximum_range_m,
            muzzle_velocity_modifier: 0.0,
            has_suppressor: false,
            attachments: HashMap::new(),
        }
    }

    /// Set the firing mode
    pub fn set_firing_mode(&mut self, mode: FiringMode) -> Result<(), String> {
        if self.available_modes.contains(&mode) {
            self.current_mode = mode;
            Ok(())
        } else {
            Err(format!("Firing mode {:?} not available for this weapon", mode))
        }
    }

    /// Set burst size
    pub fn set_burst_size(&mut self, size: u32) -> Result<(), String> {
        if self.available_modes.contains(&FiringMode::Burst) {
            self.burst_size = Some(size);
            Ok(())
        } else {
            Err("Burst mode not available for this weapon".to_string())
        }
    }

    /// Load a magazine
    pub fn load_magazine(&mut self, magazine: Magazine<T>) -> Result<(), String> {
        if magazine.capacity > self.magazine_capacity {
            return Err(format!(
                "Magazine capacity {} exceeds weapon capacity {}",
                magazine.capacity, self.magazine_capacity
            ));
        }

        // Store current magazine in storage if one is loaded
        if let Some(current_mag) = self.current_magazine.take() {
            self.ammo_storage.add_magazine(current_mag);
        }

        self.current_magazine = Some(magazine);
        Ok(())
    }

    /// Unload the current magazine
    pub fn unload_magazine(&mut self) -> Option<Magazine<T>> {
        self.current_magazine.take()
    }

    /// Check if weapon is loaded
    pub fn is_loaded(&self) -> bool {
        self.current_magazine.as_ref().map_or(false, |mag| !mag.is_empty())
    }

    /// Get rounds in current magazine
    pub fn rounds_in_magazine(&self) -> usize {
        self.current_magazine.as_ref().map_or(0, |mag| mag.current_count)
    }

    /// Calculate actual muzzle velocity for current ammunition
    pub fn actual_muzzle_velocity(&self) -> Option<f64> {
        self.current_magazine.as_ref().map(|mag| {
            let base_velocity = mag.ammo_type.muzzle_velocity_mps();

            // Apply barrel length modifier
            let standard_barrel = 400.0; // mm, reference length
            let length_factor = (self.barrel_length_mm / standard_barrel).sqrt();

            // Apply suppressor modifier if present
            let suppressor_modifier = if self.has_suppressor { 0.85 } else { 1.0 };

            base_velocity * length_factor * suppressor_modifier + self.muzzle_velocity_modifier
        })
    }

    /// Attach an accessory
    pub fn attach_accessory(&mut self, name: &str) {
        self.attachments.insert(name.to_string(), true);

        // Apply effects of accessories
        match name {
            "suppressor" => {
                self.has_suppressor = true;
                self.performance.accuracy.rating += 0.05;
                self.performance.handling -= 0.1;
            },
            "foregrip" => {
                self.performance.accuracy.rating += 0.1;
                self.performance.handling += 0.15;
            },
            "bipod" => {
                self.performance.accuracy.rating += 0.2;
                self.performance.handling -= 0.05;
                self.performance.mobility -= 0.1;
            },
            "laser_sight" => {
                self.performance.accuracy.rating += 0.15;
            },
            "extended_barrel" => {
                self.barrel_length_mm += 100.0;
                self.muzzle_velocity_modifier += 50.0;
                self.performance.accuracy.rating += 0.1;
                self.performance.handling -= 0.1;
                self.performance.mobility -= 0.05;
            },
            _ => {}
        }
    }

    /// Remove an accessory
    pub fn remove_accessory(&mut self, name: &str) {
        if self.attachments.remove(name).is_some() {
            // Undo effects of accessories
            match name {
                "suppressor" => {
                    self.has_suppressor = false;
                    self.performance.accuracy.rating -= 0.05;
                    self.performance.handling += 0.1;
                },
                "foregrip" => {
                    self.performance.accuracy.rating -= 0.1;
                    self.performance.handling -= 0.15;
                },
                "bipod" => {
                    self.performance.accuracy.rating -= 0.2;
                    self.performance.handling += 0.05;
                    self.performance.mobility += 0.1;
                },
                "laser_sight" => {
                    self.performance.accuracy.rating -= 0.15;
                },
                "extended_barrel" => {
                    self.barrel_length_mm -= 100.0;
                    self.muzzle_velocity_modifier -= 50.0;
                    self.performance.accuracy.rating -= 0.1;
                    self.performance.handling += 0.1;
                    self.performance.mobility += 0.05;
                },
                _ => {}
            }
        }
    }
}

impl<T: Ammunition + Clone + std::fmt::Debug> Weapon for SmallArm<T> {
    fn name(&self) -> &str {
        &self.characteristics.name
    }

    fn weight_kg(&self) -> f64 {
        let base_weight = self.characteristics.weight_kg;

        // Add magazine weight if present
        let magazine_weight = self.current_magazine
            .as_ref()
            .map_or(0.0, |mag| mag.total_weight_g() / 1000.0);

        // Add attachment weights
        let attachment_weight = self.attachments.iter()
            .map(|(name, &attached)| {
                if attached {
                    match name.as_str() {
                        "suppressor" => 0.5,
                        "foregrip" => 0.2,
                        "bipod" => 0.4,
                        "laser_sight" => 0.15,
                        "extended_barrel" => 0.3,
                        _ => 0.0,
                    }
                } else {
                    0.0
                }
            })
            .sum::<f64>();

        base_weight + magazine_weight + attachment_weight
    }

    fn length_mm(&self) -> f64 {
        let base_length = self.characteristics.length_mm;

        // Add length for suppressor
        let suppressor_length = if self.has_suppressor { 200.0 } else { 0.0 };

        // Adjust for extended barrel
        let barrel_extension = if self.attachments.get("extended_barrel").copied().unwrap_or(false) {
            100.0
        } else {
            0.0
        };

        base_length + suppressor_length + barrel_extension
    }

    fn fire(&mut self) -> Result<FiringOutcome, WeaponError> {
        if !self.is_loaded() {
            return Err(WeaponError::NotLoaded);
        }

        let rounds_to_fire = match self.current_mode {
            FiringMode::Single => 1,
            FiringMode::Burst => self.burst_size.unwrap_or(3),
            FiringMode::Automatic => 1, // Automatic fire is handled differently
        };

        let available_rounds = self.rounds_in_magazine();
        let actual_fired = rounds_to_fire.min(available_rounds as u32);

        if let Some(magazine) = &mut self.current_magazine {
            magazine.remove_rounds(actual_fired as usize);
        }

        Ok(FiringOutcome {
            rounds_fired: actual_fired,
            hit_probability: 0.8,
            effective_range_m: 500.0,
            muzzle_velocity_mps: 900.0,
        })
    }

    fn reload(&mut self) -> Result<(), WeaponError> {
        // Check if we have spare magazines
        if self.ammo_storage.magazines.is_empty() {
            return Err(WeaponError::NoAmmo);
        }

        // Store current magazine if any
        if let Some(current_mag) = self.current_magazine.take() {
            if current_mag.current_count > 0 {
                self.ammo_storage.add_magazine(current_mag);
            }
        }

        // Find fullest magazine
        let fullest_index = self.ammo_storage.magazines.iter()
            .enumerate()
            .max_by_key(|(_, mag)| mag.current_count)
            .map(|(i, _)| i);

        if let Some(index) = fullest_index {
            let magazine = self.ammo_storage.remove_magazine(index).unwrap();
            self.current_magazine = Some(magazine);
            Ok(())
        } else {
            Err(WeaponError::NoAmmo)
        }
    }

    fn maintenance(&mut self) -> Result<MaintenanceReport, WeaponError> {
        // Improve reliability and condition
        let old_condition = self.condition;
        self.condition = (self.condition + 0.3).min(1.0);

        Ok(MaintenanceReport {
            condition_before: old_condition,
            condition_after: self.condition,
            parts_replaced: vec![],
            time_spent_hours: 1.0,
            cost: 50.0,
        })
    }

    fn designation(&self) -> &str {
        &self.characteristics.designation
    }

    fn category(&self) -> WeaponCategory {
        self.characteristics.category
    }

    fn stats(&self) -> WeaponStats {
        WeaponStats {
            weight_kg: self.characteristics.weight_kg,
            length_mm: self.characteristics.length_mm,
            barrel_length_mm: self.characteristics.barrel_length_mm,
            rate_of_fire_rpm: self.characteristics.rate_of_fire_rpm,
            effective_range_m: self.characteristics.effective_range_m,
            maximum_range_m: self.characteristics.maximum_range_m,
            muzzle_velocity_mps: self.characteristics.muzzle_velocity_mps,
            accuracy: self.characteristics.accuracy,
            explosive_yield_kg: None,
        }
    }

    fn info(&self) -> WeaponInfo {
        WeaponInfo {
            name: self.characteristics.name.clone(),
            designation: self.characteristics.designation.clone(),
            category: self.characteristics.category,
            manufacturer: self.characteristics.manufacturer.clone(),
            country_of_origin: self.characteristics.country_of_origin.clone(),
            year_introduced: self.characteristics.year_introduced,
            description: format!("A {} manufactured by {}",
                               self.characteristics.name,
                               self.characteristics.manufacturer),
        }
    }


}

/// Trait for handguns
pub trait Handgun: Weapon {
    /// Check if weapon can be used one-handed
    fn is_one_handed(&self) -> bool;

    /// Calculate draw time in seconds
    fn draw_time(&self) -> f64;

    /// Check if weapon has a safety
    fn has_safety(&self) -> bool;

    /// Toggle the safety
    fn toggle_safety(&mut self) -> bool;
}

/// Trait for rifles
pub trait Rifle: Weapon {
    /// Get effective range in meters
    fn effective_range(&self) -> f64;

    /// Check if weapon has select fire capability
    fn has_select_fire(&self) -> bool;

    /// Calculate time to shoulder the weapon in seconds
    fn shoulder_time(&self) -> f64;

    /// Calculate MOA (minute of angle) accuracy
    fn moa_accuracy(&self) -> f64;
}

/// Trait for shotguns
pub trait Shotgun: Weapon {
    /// Get the gauge of the shotgun
    fn gauge(&self) -> f64;

    /// Get the choke type
    fn choke_type(&self) -> &str;

    /// Calculate pattern spread at a given distance
    fn pattern_spread(&self, distance_m: f64) -> f64;

    /// Get pellet count per shell
    fn pellet_count(&self) -> u32;
}

/// Trait for submachine guns
pub trait SubmachineGun: Weapon {
    /// Get cyclical rate of fire in rounds per minute
    fn cyclical_rate(&self) -> u32;

    /// Calculate recoil impulse
    fn recoil_impulse(&self) -> f64;

    /// Calculate controllability during automatic fire (0-1 scale)
    fn full_auto_controllability(&self) -> f64;
}

/// Pistol implementation
#[derive(Debug)]
pub struct Pistol<T: Ammunition + Clone> {
    /// Base small arm functionality
    pub small_arm: SmallArm<T>,
    /// Is the safety on
    pub safety_on: bool,
    /// Has double action capability
    pub double_action: bool,
    /// Trigger pull weight in Newtons
    pub trigger_pull_n: f64,
    /// Draw type (hip, shoulder, appendix, etc.)
    pub draw_type: String,
    /// Is concealable
    pub concealable: bool,
}

impl<T: Ammunition + Clone> Pistol<T> {
    /// Create a new pistol
    pub fn new(small_arm: SmallArm<T>, double_action: bool, trigger_pull_n: f64) -> Self {
        Self {
            small_arm,
            safety_on: true,
            double_action,
            trigger_pull_n,
            draw_type: "Hip".to_string(),
            concealable: false,
        }
    }

    /// Set draw type
    pub fn set_draw_type(&mut self, draw_type: &str) {
        self.draw_type = draw_type.to_string();
    }

    /// Set concealability
    pub fn set_concealable(&mut self, concealable: bool) {
        self.concealable = concealable;
    }
}

impl<T: Ammunition + Clone + std::fmt::Debug> Weapon for Pistol<T> {
    fn name(&self) -> &str {
        self.small_arm.name()
    }

    fn weight_kg(&self) -> f64 {
        self.small_arm.weight_kg()
    }

    fn length_mm(&self) -> f64 {
        self.small_arm.length_mm()
    }

    fn fire(&mut self) -> Result<FiringOutcome, WeaponError> {
        if self.safety_on {
            return Err(WeaponError::SafetyOn);
        }
        self.small_arm.fire()
    }

    fn reload(&mut self) -> Result<(), WeaponError> {
        self.small_arm.reload()
    }

    fn maintenance(&mut self) -> Result<MaintenanceReport, WeaponError> {
        self.small_arm.maintenance()
    }

    fn designation(&self) -> &str {
        self.small_arm.designation()
    }

    fn category(&self) -> WeaponCategory {
        self.small_arm.category()
    }

    fn stats(&self) -> WeaponStats {
        self.small_arm.stats()
    }

    fn info(&self) -> WeaponInfo {
        self.small_arm.info()
    }

    fn is_loaded(&self) -> bool {
        self.small_arm.is_loaded()
    }

    fn is_operational(&self) -> bool {
        self.small_arm.is_operational()
    }

    fn condition(&self) -> f64 {
        self.small_arm.condition()
    }
}

impl<T: Ammunition + Clone + std::fmt::Debug> Handgun for Pistol<T> {
    fn is_one_handed(&self) -> bool {
        // Most pistols can be fired one-handed, but larger ones might be better with two
        self.small_arm.characteristics.weight_kg < 1.0
    }

    fn draw_time(&self) -> f64 {
        // Base draw time depends on draw type
        let base_time = match self.draw_type.as_str() {
            "Hip" => 1.2,
            "Shoulder" => 1.5,
            "Appendix" => 1.0,
            "Ankle" => 2.5,
            _ => 1.2,
        };

        // Adjust for concealability
        let conceal_factor = if self.concealable { 1.2 } else { 1.0 };

        // Adjust for safety
        let safety_factor = if self.safety_on { 1.2 } else { 1.0 };

        base_time * conceal_factor * safety_factor
    }

    fn has_safety(&self) -> bool {
        true
    }

    fn toggle_safety(&mut self) -> bool {
        self.safety_on = !self.safety_on;
        self.safety_on
    }
}

/// Rifle implementation
#[derive(Debug)]
pub struct AssaultRifle<T: Ammunition + Clone> {
    /// Base small arm functionality
    pub small_arm: SmallArm<T>,
    /// Has adjustable gas system
    pub adjustable_gas: bool,
    /// Current gas setting (0-10 scale)
    pub gas_setting: u32,
    /// Stock type
    pub stock_type: String,
    /// Stock extended
    pub stock_extended: bool,
}

impl<T: Ammunition + Clone> AssaultRifle<T> {
    /// Create a new assault rifle
    pub fn new(small_arm: SmallArm<T>, adjustable_gas: bool, stock_type: &str) -> Self {
        Self {
            small_arm,
            adjustable_gas,
            gas_setting: 5,
            stock_type: stock_type.to_string(),
            stock_extended: true,
        }
    }

    /// Adjust gas system
    pub fn adjust_gas(&mut self, setting: u32) -> Result<(), String> {
        if !self.adjustable_gas {
            return Err("This rifle does not have an adjustable gas system".to_string());
        }

        if setting > 10 {
            return Err("Gas setting must be between 0 and 10".to_string());
        }

        self.gas_setting = setting;
        Ok(())
    }

    /// Toggle stock extension
    pub fn toggle_stock(&mut self) -> bool {
        if self.stock_type == "Fixed" {
            return true; // Fixed stocks are always extended
        }

        self.stock_extended = !self.stock_extended;
        self.stock_extended
    }

    /// Calculate effective length with stock configuration
    pub fn effective_length_mm(&self) -> f64 {
        let base_length = self.small_arm.length_mm();

        if self.stock_type == "Folding" && !self.stock_extended {
            base_length - 250.0 // Approximate folded stock reduction
        } else if self.stock_type == "Collapsible" && !self.stock_extended {
            base_length - 150.0 // Approximate collapsed stock reduction
        } else {
            base_length
        }
    }
}

impl<T: Ammunition + Clone + std::fmt::Debug> Weapon for AssaultRifle<T> {
    fn name(&self) -> &str {
        self.small_arm.name()
    }

    fn weight_kg(&self) -> f64 {
        self.small_arm.weight_kg()
    }

    fn length_mm(&self) -> f64 {
        self.effective_length_mm()
    }

    fn fire(&mut self) -> Result<FiringOutcome, WeaponError> {
        self.small_arm.fire()
    }

    fn reload(&mut self) -> Result<(), WeaponError> {
        self.small_arm.reload()
    }

    fn maintenance(&mut self) -> Result<MaintenanceReport, WeaponError> {
        self.small_arm.maintenance()
    }

    fn designation(&self) -> &str {
        self.small_arm.designation()
    }

    fn category(&self) -> WeaponCategory {
        self.small_arm.category()
    }

    fn stats(&self) -> WeaponStats {
        self.small_arm.stats()
    }

    fn info(&self) -> WeaponInfo {
        self.small_arm.info()
    }

    fn is_loaded(&self) -> bool {
        self.small_arm.is_loaded()
    }

    fn is_operational(&self) -> bool {
        self.small_arm.is_operational()
    }

    fn condition(&self) -> f64 {
        self.small_arm.condition()
    }
}

impl<T: Ammunition + Clone + std::fmt::Debug> Rifle for AssaultRifle<T> {
    fn effective_range(&self) -> f64 {
        self.small_arm.effective_range_m
    }

    fn has_select_fire(&self) -> bool {
        self.small_arm.available_modes.len() > 1
    }

    fn shoulder_time(&self) -> f64 {
        // Base shoulder time
        let base_time = 1.5;

        // Adjust for stock state
        let stock_factor = if self.stock_extended {
            1.0
        } else {
            1.3 // Harder to shoulder without extended stock
        };

        // Adjust for rifle length
        let length_factor = self.small_arm.length_mm() / 800.0; // Normalized to typical assault rifle

        base_time * stock_factor * length_factor
    }

    fn moa_accuracy(&self) -> f64 {
        // Base MOA depends on rifle quality
        let base_moa = 4.0 - (self.small_arm.performance.accuracy.rating * 3.0);

        // Adjust for barrel length
        let barrel_factor = 400.0 / self.small_arm.barrel_length_mm; // Longer barrel is better

        // Adjust for stock state
        let stock_factor = if self.stock_extended { 1.0 } else { 1.5 }; // Worse accuracy without stock

        base_moa * barrel_factor * stock_factor
    }
}
