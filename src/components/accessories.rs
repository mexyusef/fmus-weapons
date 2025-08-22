//! Weapon accessories and attachments

use std::fmt::Debug;

/// Types of weapon accessories
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessoryType {
    /// Sound suppressor/silencer
    Suppressor,
    /// Muzzle brake
    MuzzleBrake,
    /// Flash hider
    FlashHider,
    /// Compensator
    Compensator,
    /// Bipod
    Bipod,
    /// Foregrip/vertical grip
    Foregrip,
    /// Tactical light
    TacticalLight,
    /// Laser pointer
    LaserPointer,
    /// Sling attachment
    Sling,
    /// Bayonet
    Bayonet,
    /// Grenade launcher
    GrenadeLauncher,
    /// Cheek rest
    CheekRest,
}

/// Accessory mounting interface
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountInterface {
    /// Picatinny rail
    Picatinny,
    /// M-LOK interface
    MLok,
    /// KeyMod interface
    KeyMod,
    /// Threaded barrel
    Threaded,
    /// Bayonet lug
    BayonetLug,
    /// Sling swivel
    SlingSwivel,
    /// Quick detach
    QuickDetach,
}

/// Weapon accessory component
#[derive(Debug, Clone)]
pub struct Accessory {
    /// Type of accessory
    pub accessory_type: AccessoryType,
    /// Name/model of the accessory
    pub name: String,
    /// Mounting interface required
    pub mount_interface: MountInterface,
    /// Weight in grams
    pub weight_g: f64,
    /// Length in millimeters
    pub length_mm: f64,
    /// Width in millimeters
    pub width_mm: f64,
    /// Height in millimeters
    pub height_mm: f64,
    /// Is currently attached
    pub attached: bool,
    /// Battery life in hours (if applicable)
    pub battery_life_hours: Option<u32>,
    /// Durability rating (0.0 to 1.0)
    pub durability: f64,
}

impl Accessory {
    /// Create a new accessory
    pub fn new(
        accessory_type: AccessoryType,
        name: String,
        mount_interface: MountInterface,
        weight_g: f64,
        length_mm: f64,
    ) -> Self {
        Self {
            accessory_type,
            name,
            mount_interface,
            weight_g,
            length_mm,
            width_mm: Self::default_width(accessory_type),
            height_mm: Self::default_height(accessory_type),
            attached: false,
            battery_life_hours: Self::get_battery_life(accessory_type),
            durability: 1.0,
        }
    }

    /// Get default width for accessory type
    fn default_width(accessory_type: AccessoryType) -> f64 {
        match accessory_type {
            AccessoryType::Suppressor => 40.0,
            AccessoryType::MuzzleBrake | AccessoryType::FlashHider | AccessoryType::Compensator => 25.0,
            AccessoryType::Bipod => 200.0,
            AccessoryType::Foregrip => 30.0,
            AccessoryType::TacticalLight | AccessoryType::LaserPointer => 25.0,
            AccessoryType::Sling => 25.0,
            AccessoryType::Bayonet => 20.0,
            AccessoryType::GrenadeLauncher => 60.0,
            AccessoryType::CheekRest => 80.0,
        }
    }

    /// Get default height for accessory type
    fn default_height(accessory_type: AccessoryType) -> f64 {
        match accessory_type {
            AccessoryType::Suppressor => 40.0,
            AccessoryType::MuzzleBrake | AccessoryType::FlashHider | AccessoryType::Compensator => 25.0,
            AccessoryType::Bipod => 150.0,
            AccessoryType::Foregrip => 100.0,
            AccessoryType::TacticalLight | AccessoryType::LaserPointer => 30.0,
            AccessoryType::Sling => 10.0,
            AccessoryType::Bayonet => 15.0,
            AccessoryType::GrenadeLauncher => 80.0,
            AccessoryType::CheekRest => 40.0,
        }
    }

    /// Get battery life for electronic accessories
    fn get_battery_life(accessory_type: AccessoryType) -> Option<u32> {
        match accessory_type {
            AccessoryType::TacticalLight => Some(2),
            AccessoryType::LaserPointer => Some(4),
            _ => None,
        }
    }

    /// Get the effect this accessory has on weapon accuracy
    pub fn accuracy_effect(&self) -> f64 {
        if !self.attached {
            return 1.0;
        }

        match self.accessory_type {
            AccessoryType::Suppressor => 1.05, // Slight accuracy improvement
            AccessoryType::MuzzleBrake => 1.02,
            AccessoryType::Compensator => 1.03,
            AccessoryType::FlashHider => 1.0,
            AccessoryType::Bipod => 1.3, // Significant accuracy improvement when deployed
            AccessoryType::Foregrip => 1.1,
            AccessoryType::CheekRest => 1.05,
            AccessoryType::TacticalLight | AccessoryType::LaserPointer => 1.02,
            AccessoryType::Sling => 1.0,
            AccessoryType::Bayonet => 0.98, // Slight negative effect
            AccessoryType::GrenadeLauncher => 0.95, // Weight affects accuracy
        }
    }

    /// Get the effect this accessory has on weapon recoil
    pub fn recoil_effect(&self) -> f64 {
        if !self.attached {
            return 1.0;
        }

        match self.accessory_type {
            AccessoryType::Suppressor => 0.9, // Reduces felt recoil
            AccessoryType::MuzzleBrake => 0.7, // Significant recoil reduction
            AccessoryType::Compensator => 0.8,
            AccessoryType::FlashHider => 1.0,
            AccessoryType::Bipod => 0.85, // When deployed
            AccessoryType::Foregrip => 0.95,
            _ => 1.0,
        }
    }

    /// Get the effect this accessory has on muzzle flash
    pub fn flash_reduction(&self) -> f64 {
        if !self.attached {
            return 1.0;
        }

        match self.accessory_type {
            AccessoryType::Suppressor => 0.1, // Significant flash reduction
            AccessoryType::FlashHider => 0.3,
            AccessoryType::Compensator => 0.8,
            AccessoryType::MuzzleBrake => 1.2, // May increase flash
            _ => 1.0,
        }
    }

    /// Get the effect this accessory has on sound signature
    pub fn sound_reduction(&self) -> f64 {
        if !self.attached {
            return 1.0;
        }

        match self.accessory_type {
            AccessoryType::Suppressor => 0.3, // Significant sound reduction
            _ => 1.0,
        }
    }

    /// Get the effect this accessory has on weapon length
    pub fn length_addition(&self) -> f64 {
        if !self.attached {
            return 0.0;
        }

        match self.accessory_type {
            AccessoryType::Suppressor => self.length_mm,
            AccessoryType::MuzzleBrake | AccessoryType::FlashHider | AccessoryType::Compensator => {
                self.length_mm - 20.0 // Replaces some muzzle length
            }
            AccessoryType::Bayonet => self.length_mm,
            AccessoryType::GrenadeLauncher => self.length_mm,
            _ => 0.0,
        }
    }

    /// Check if this accessory is functional
    pub fn is_functional(&self) -> bool {
        if !self.attached {
            return false;
        }

        // Check durability
        if self.durability < 0.1 {
            return false;
        }

        // Check battery for electronic accessories
        if self.battery_life_hours.is_some() {
            // Simplified - assume batteries are good if present
            true
        } else {
            true
        }
    }

    /// Apply wear to the accessory
    pub fn apply_wear(&mut self, usage_cycles: u32) {
        let wear_rate = match self.accessory_type {
            AccessoryType::Suppressor => 0.0001, // High wear from heat/pressure
            AccessoryType::MuzzleBrake | AccessoryType::Compensator => 0.00005,
            AccessoryType::Bipod => 0.00002,
            AccessoryType::TacticalLight | AccessoryType::LaserPointer => 0.00001,
            _ => 0.000005,
        };

        let total_wear = usage_cycles as f64 * wear_rate;
        self.durability = (self.durability - total_wear).max(0.0);
    }

    /// Attach the accessory
    pub fn attach(&mut self) {
        self.attached = true;
    }

    /// Detach the accessory
    pub fn detach(&mut self) {
        self.attached = false;
    }
}

/// Collection of accessories attached to a weapon
#[derive(Debug, Clone)]
pub struct AccessorySystem {
    /// List of attached accessories
    pub accessories: Vec<Accessory>,
    /// Maximum number of accessories that can be attached
    pub max_accessories: usize,
}

impl AccessorySystem {
    /// Create a new accessory system
    pub fn new(max_accessories: usize) -> Self {
        Self {
            accessories: Vec::new(),
            max_accessories,
        }
    }

    /// Add an accessory
    pub fn add_accessory(&mut self, mut accessory: Accessory) -> Result<(), String> {
        if self.accessories.len() >= self.max_accessories {
            return Err("Maximum accessories reached".to_string());
        }

        // Check for conflicts (e.g., can't have multiple muzzle devices)
        if self.has_muzzle_device() && self.is_muzzle_device(&accessory) {
            return Err("Muzzle device already attached".to_string());
        }

        accessory.attach();
        self.accessories.push(accessory);
        Ok(())
    }

    /// Remove an accessory by type
    pub fn remove_accessory(&mut self, accessory_type: AccessoryType) -> Option<Accessory> {
        if let Some(pos) = self.accessories.iter().position(|a| a.accessory_type == accessory_type) {
            let mut accessory = self.accessories.remove(pos);
            accessory.detach();
            Some(accessory)
        } else {
            None
        }
    }

    /// Check if a muzzle device is attached
    fn has_muzzle_device(&self) -> bool {
        self.accessories.iter().any(|a| self.is_muzzle_device(a))
    }

    /// Check if an accessory is a muzzle device
    fn is_muzzle_device(&self, accessory: &Accessory) -> bool {
        matches!(
            accessory.accessory_type,
            AccessoryType::Suppressor
                | AccessoryType::MuzzleBrake
                | AccessoryType::FlashHider
                | AccessoryType::Compensator
        )
    }

    /// Get total weight of all accessories
    pub fn total_weight(&self) -> f64 {
        self.accessories.iter().map(|a| a.weight_g).sum()
    }

    /// Get combined accuracy effect
    pub fn accuracy_effect(&self) -> f64 {
        self.accessories.iter()
            .map(|a| a.accuracy_effect())
            .product()
    }

    /// Get combined recoil effect
    pub fn recoil_effect(&self) -> f64 {
        self.accessories.iter()
            .map(|a| a.recoil_effect())
            .product()
    }

    /// Get total length addition
    pub fn length_addition(&self) -> f64 {
        self.accessories.iter()
            .map(|a| a.length_addition())
            .sum()
    }
}

impl Default for AccessorySystem {
    fn default() -> Self {
        Self::new(8) // Default to 8 accessory slots
    }
}
