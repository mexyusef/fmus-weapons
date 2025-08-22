//! Receiver components for weapons

use std::fmt::Debug;

/// Receiver material types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceiverMaterial {
    /// Aluminum alloy
    Aluminum,
    /// Steel construction
    Steel,
    /// Polymer construction
    Polymer,
    /// Titanium alloy
    Titanium,
    /// Magnesium alloy
    Magnesium,
}

/// Receiver action types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionType {
    /// Direct impingement gas system
    DirectImpingement,
    /// Gas piston system
    GasPiston,
    /// Blowback operation
    Blowback,
    /// Delayed blowback
    DelayedBlowback,
    /// Bolt action
    BoltAction,
    /// Lever action
    LeverAction,
    /// Pump action
    PumpAction,
    /// Break action
    BreakAction,
}

/// Receiver component
#[derive(Debug, Clone)]
pub struct Receiver {
    /// Material construction
    pub material: ReceiverMaterial,
    /// Action type
    pub action_type: ActionType,
    /// Weight in grams
    pub weight_g: f64,
    /// Length in millimeters
    pub length_mm: f64,
    /// Width in millimeters
    pub width_mm: f64,
    /// Height in millimeters
    pub height_mm: f64,
    /// Has integrated rail system
    pub has_rail_system: bool,
    /// Number of rail slots
    pub rail_slots: u32,
    /// Cyclic rate of fire (if applicable)
    pub cyclic_rate_rpm: Option<u32>,
}

impl Receiver {
    /// Create a new receiver
    pub fn new(
        material: ReceiverMaterial,
        action_type: ActionType,
        weight_g: f64,
        length_mm: f64,
        width_mm: f64,
        height_mm: f64,
    ) -> Self {
        Self {
            material,
            action_type,
            weight_g,
            length_mm,
            width_mm,
            height_mm,
            has_rail_system: false,
            rail_slots: 0,
            cyclic_rate_rpm: None,
        }
    }

    /// Get the reliability factor of this receiver
    pub fn reliability_factor(&self) -> f64 {
        let material_factor = match self.material {
            ReceiverMaterial::Steel => 1.0,
            ReceiverMaterial::Aluminum => 0.95,
            ReceiverMaterial::Titanium => 1.05,
            ReceiverMaterial::Polymer => 0.9,
            ReceiverMaterial::Magnesium => 0.85,
        };

        let action_factor = match self.action_type {
            ActionType::BoltAction => 1.2,
            ActionType::GasPiston => 1.1,
            ActionType::DirectImpingement => 1.0,
            ActionType::Blowback => 0.95,
            ActionType::DelayedBlowback => 0.9,
            ActionType::LeverAction => 1.05,
            ActionType::PumpAction => 1.1,
            ActionType::BreakAction => 1.15,
        };

        material_factor * action_factor
    }

    /// Check if this receiver supports automatic fire
    pub fn supports_automatic_fire(&self) -> bool {
        matches!(
            self.action_type,
            ActionType::DirectImpingement | ActionType::GasPiston | ActionType::Blowback
        ) && self.cyclic_rate_rpm.is_some()
    }

    /// Get the theoretical maximum rate of fire
    pub fn max_rate_of_fire(&self) -> Option<u32> {
        self.cyclic_rate_rpm
    }

    /// Calculate the receiver's contribution to weapon accuracy
    pub fn accuracy_contribution(&self) -> f64 {
        let material_factor = match self.material {
            ReceiverMaterial::Steel => 1.0,
            ReceiverMaterial::Aluminum => 0.98,
            ReceiverMaterial::Titanium => 1.02,
            ReceiverMaterial::Polymer => 0.95,
            ReceiverMaterial::Magnesium => 0.93,
        };

        let action_factor = match self.action_type {
            ActionType::BoltAction => 1.1,
            ActionType::BreakAction => 1.05,
            ActionType::GasPiston => 1.0,
            ActionType::DirectImpingement => 0.98,
            ActionType::LeverAction => 0.95,
            ActionType::PumpAction => 0.93,
            ActionType::Blowback => 0.9,
            ActionType::DelayedBlowback => 0.88,
        };

        material_factor * action_factor
    }
}

impl Default for Receiver {
    fn default() -> Self {
        Self::new(
            ReceiverMaterial::Aluminum,
            ActionType::DirectImpingement,
            800.0, // 800g
            200.0, // 200mm
            25.0,  // 25mm
            50.0,  // 50mm
        )
    }
}
