//! Magazine and feeding systems for weapons

use std::fmt::Debug;
use crate::core::ammunition::Ammunition;

/// Magazine types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MagazineType {
    /// Detachable box magazine
    DetachableBox,
    /// Fixed internal magazine
    Internal,
    /// Drum magazine
    Drum,
    /// Helical magazine
    Helical,
    /// Belt-fed system
    BeltFed,
    /// Tube magazine
    Tube,
    /// Rotary magazine
    Rotary,
    /// Clip-fed system
    Clip,
}

/// Magazine material
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MagazineMaterial {
    /// Steel construction
    Steel,
    /// Aluminum
    Aluminum,
    /// Polymer/plastic
    Polymer,
    /// Composite materials
    Composite,
}

/// Magazine component
#[derive(Debug, Clone)]
pub struct WeaponMagazine<T: Ammunition + Clone> {
    /// Type of magazine
    pub magazine_type: MagazineType,
    /// Material construction
    pub material: MagazineMaterial,
    /// Maximum capacity
    pub capacity: usize,
    /// Current ammunition count
    pub current_count: usize,
    /// Ammunition stored
    pub ammunition: Vec<T>,
    /// Weight when empty (grams)
    pub empty_weight_g: f64,
    /// Spring tension factor (affects reliability)
    pub spring_tension: f64,
    /// Is currently inserted in weapon
    pub inserted: bool,
    /// Reliability factor
    pub reliability_factor: f64,
}

impl<T: Ammunition + Clone> WeaponMagazine<T> {
    /// Create a new magazine
    pub fn new(
        magazine_type: MagazineType,
        material: MagazineMaterial,
        capacity: usize,
        empty_weight_g: f64,
    ) -> Self {
        Self {
            magazine_type,
            material,
            capacity,
            current_count: 0,
            ammunition: Vec::with_capacity(capacity),
            empty_weight_g,
            spring_tension: 1.0,
            inserted: false,
            reliability_factor: Self::calculate_reliability(magazine_type, material),
        }
    }

    /// Calculate reliability factor based on type and material
    fn calculate_reliability(magazine_type: MagazineType, material: MagazineMaterial) -> f64 {
        let type_factor = match magazine_type {
            MagazineType::Internal => 1.1,
            MagazineType::DetachableBox => 1.0,
            MagazineType::Rotary => 1.05,
            MagazineType::Tube => 0.95,
            MagazineType::Drum => 0.9,
            MagazineType::Helical => 0.85,
            MagazineType::BeltFed => 0.95,
            MagazineType::Clip => 0.8,
        };

        let material_factor = match material {
            MagazineMaterial::Steel => 1.0,
            MagazineMaterial::Aluminum => 0.98,
            MagazineMaterial::Composite => 1.02,
            MagazineMaterial::Polymer => 0.95,
        };

        type_factor * material_factor
    }

    /// Load ammunition into the magazine
    pub fn load(&mut self, ammo: T) -> Result<(), String> {
        if self.current_count >= self.capacity {
            return Err("Magazine is full".to_string());
        }

        self.ammunition.push(ammo);
        self.current_count += 1;
        Ok(())
    }

    /// Load multiple rounds
    pub fn load_multiple(&mut self, ammo: Vec<T>) -> Result<usize, String> {
        let mut loaded = 0;
        for round in ammo {
            if self.load(round).is_ok() {
                loaded += 1;
            } else {
                break;
            }
        }
        Ok(loaded)
    }

    /// Extract one round from the magazine
    pub fn extract_round(&mut self) -> Option<T> {
        if self.current_count == 0 {
            return None;
        }

        // Most magazines feed from the top
        let round = match self.magazine_type {
            MagazineType::Tube => self.ammunition.remove(0), // FIFO for tube magazines
            _ => self.ammunition.pop(), // LIFO for most others
        };

        self.current_count -= 1;
        Some(round)
    }

    /// Check if magazine is empty
    pub fn is_empty(&self) -> bool {
        self.current_count == 0
    }

    /// Check if magazine is full
    pub fn is_full(&self) -> bool {
        self.current_count >= self.capacity
    }

    /// Get remaining capacity
    pub fn remaining_capacity(&self) -> usize {
        self.capacity - self.current_count
    }

    /// Get current weight including ammunition
    pub fn current_weight_g(&self) -> f64 {
        let ammo_weight: f64 = self.ammunition.iter()
            .map(|a| a.weight_g())
            .sum();
        self.empty_weight_g + ammo_weight
    }

    /// Clear all ammunition
    pub fn clear(&mut self) {
        self.ammunition.clear();
        self.current_count = 0;
    }

    /// Get feeding reliability at current load
    pub fn feeding_reliability(&self) -> f64 {
        let load_factor = if self.current_count == 0 {
            0.0 // Can't feed if empty
        } else if self.current_count == 1 {
            0.9 // Last round can be problematic
        } else {
            1.0
        };

        // Spring tension affects reliability
        let spring_factor = if self.spring_tension < 0.8 {
            0.9 // Weak spring
        } else if self.spring_tension > 1.2 {
            0.95 // Over-tensioned spring
        } else {
            1.0
        };

        self.reliability_factor * load_factor * spring_factor
    }

    /// Simulate wear on the magazine
    pub fn apply_wear(&mut self, cycles: u32) {
        let wear_per_cycle = match self.material {
            MagazineMaterial::Steel => 0.00001,
            MagazineMaterial::Aluminum => 0.00002,
            MagazineMaterial::Composite => 0.000005,
            MagazineMaterial::Polymer => 0.00003,
        };

        let total_wear = cycles as f64 * wear_per_cycle;
        self.spring_tension = (self.spring_tension - total_wear).max(0.5);
        self.reliability_factor = (self.reliability_factor - total_wear * 0.5).max(0.7);
    }
}

impl<T: Ammunition + Clone> Default for WeaponMagazine<T> {
    fn default() -> Self {
        Self::new(
            MagazineType::DetachableBox,
            MagazineMaterial::Polymer,
            30, // 30-round capacity
            120.0, // 120g empty weight
        )
    }
}
