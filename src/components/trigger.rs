//! Trigger mechanisms for weapons

use std::fmt::Debug;

/// Trigger types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerType {
    /// Single stage trigger
    SingleStage,
    /// Two stage trigger
    TwoStage,
    /// Match trigger
    Match,
    /// Binary trigger (fires on pull and release)
    Binary,
    /// Drop-in trigger
    DropIn,
}

/// Safety mechanisms
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SafetyType {
    /// Manual safety
    Manual,
    /// Trigger safety
    TriggerSafety,
    /// Grip safety
    GripSafety,
    /// Firing pin safety
    FiringPinSafety,
    /// Drop safety
    DropSafety,
}

/// Trigger component
#[derive(Debug, Clone)]
pub struct Trigger {
    /// Type of trigger mechanism
    pub trigger_type: TriggerType,
    /// Pull weight in Newtons
    pub pull_weight_n: f64,
    /// Travel distance in millimeters
    pub travel_mm: f64,
    /// Reset distance in millimeters
    pub reset_mm: f64,
    /// Safety mechanisms
    pub safety_mechanisms: Vec<SafetyType>,
    /// Is adjustable
    pub adjustable: bool,
    /// Weight in grams
    pub weight_g: f64,
    /// Current safety state
    pub safety_engaged: bool,
}

impl Trigger {
    /// Create a new trigger
    pub fn new(
        trigger_type: TriggerType,
        pull_weight_n: f64,
        travel_mm: f64,
        reset_mm: f64,
    ) -> Self {
        Self {
            trigger_type,
            pull_weight_n,
            travel_mm,
            reset_mm,
            safety_mechanisms: vec![SafetyType::Manual],
            adjustable: false,
            weight_g: 50.0, // Default weight
            safety_engaged: true,
        }
    }

    /// Check if the trigger can fire
    pub fn can_fire(&self) -> bool {
        !self.safety_engaged
    }

    /// Engage the safety
    pub fn engage_safety(&mut self) {
        self.safety_engaged = true;
    }

    /// Disengage the safety
    pub fn disengage_safety(&mut self) {
        self.safety_engaged = false;
    }

    /// Get the trigger's contribution to accuracy
    pub fn accuracy_factor(&self) -> f64 {
        let type_factor = match self.trigger_type {
            TriggerType::Match => 1.2,
            TriggerType::TwoStage => 1.1,
            TriggerType::SingleStage => 1.0,
            TriggerType::DropIn => 1.05,
            TriggerType::Binary => 0.9,
        };

        // Lighter triggers generally improve accuracy
        let weight_factor = if self.pull_weight_n < 20.0 {
            1.1
        } else if self.pull_weight_n < 30.0 {
            1.05
        } else if self.pull_weight_n < 40.0 {
            1.0
        } else {
            0.95
        };

        type_factor * weight_factor
    }

    /// Calculate the time to fire from trigger pull
    pub fn fire_time_ms(&self) -> f64 {
        // Simplified model based on travel distance and pull weight
        let base_time = self.travel_mm * 2.0; // 2ms per mm of travel
        let weight_penalty = (self.pull_weight_n - 20.0).max(0.0) * 0.1;
        base_time + weight_penalty
    }

    /// Get the reset time for follow-up shots
    pub fn reset_time_ms(&self) -> f64 {
        self.reset_mm * 1.5 // 1.5ms per mm of reset
    }

    /// Check if trigger has specific safety mechanism
    pub fn has_safety(&self, safety_type: SafetyType) -> bool {
        self.safety_mechanisms.contains(&safety_type)
    }

    /// Add a safety mechanism
    pub fn add_safety(&mut self, safety_type: SafetyType) {
        if !self.has_safety(safety_type) {
            self.safety_mechanisms.push(safety_type);
        }
    }
}

impl Default for Trigger {
    fn default() -> Self {
        Self::new(
            TriggerType::SingleStage,
            30.0, // 30N pull weight
            6.0,  // 6mm travel
            2.0,  // 2mm reset
        )
    }
}
