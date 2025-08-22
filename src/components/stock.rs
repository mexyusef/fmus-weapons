//! Stock and grip components for weapons

use std::fmt::Debug;

/// Stock types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StockType {
    /// Fixed stock
    Fixed,
    /// Collapsible/telescoping stock
    Collapsible,
    /// Folding stock
    Folding,
    /// Adjustable stock
    Adjustable,
    /// Pistol grip only
    PistolGrip,
    /// Thumbhole stock
    Thumbhole,
    /// Bullpup configuration
    Bullpup,
}

/// Stock material
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StockMaterial {
    /// Wood construction
    Wood,
    /// Polymer/plastic
    Polymer,
    /// Aluminum
    Aluminum,
    /// Carbon fiber
    CarbonFiber,
    /// Steel
    Steel,
    /// Composite materials
    Composite,
}

/// Stock component
#[derive(Debug, Clone)]
pub struct Stock {
    /// Type of stock
    pub stock_type: StockType,
    /// Material construction
    pub material: StockMaterial,
    /// Length of pull in millimeters
    pub length_of_pull_mm: f64,
    /// Weight in grams
    pub weight_g: f64,
    /// Is adjustable for length
    pub length_adjustable: bool,
    /// Is adjustable for comb height
    pub comb_adjustable: bool,
    /// Has cheek rest
    pub has_cheek_rest: bool,
    /// Has recoil pad
    pub has_recoil_pad: bool,
    /// Current position (for adjustable stocks)
    pub current_position: u32,
    /// Maximum positions (for adjustable stocks)
    pub max_positions: u32,
}

impl Stock {
    /// Create a new stock
    pub fn new(
        stock_type: StockType,
        material: StockMaterial,
        length_of_pull_mm: f64,
        weight_g: f64,
    ) -> Self {
        Self {
            stock_type,
            material,
            length_of_pull_mm,
            weight_g,
            length_adjustable: matches!(stock_type, StockType::Collapsible | StockType::Adjustable),
            comb_adjustable: matches!(stock_type, StockType::Adjustable),
            has_cheek_rest: false,
            has_recoil_pad: true,
            current_position: 1,
            max_positions: if matches!(stock_type, StockType::Collapsible) { 6 } else { 1 },
        }
    }

    /// Get the stability factor provided by this stock
    pub fn stability_factor(&self) -> f64 {
        let type_factor = match self.stock_type {
            StockType::Fixed => 1.0,
            StockType::Adjustable => 1.05,
            StockType::Thumbhole => 1.1,
            StockType::Bullpup => 0.95,
            StockType::Collapsible => 0.9,
            StockType::Folding => 0.85,
            StockType::PistolGrip => 0.7,
        };

        let material_factor = match self.material {
            StockMaterial::Wood => 1.0,
            StockMaterial::Composite => 1.05,
            StockMaterial::CarbonFiber => 1.1,
            StockMaterial::Aluminum => 0.98,
            StockMaterial::Polymer => 0.95,
            StockMaterial::Steel => 1.02,
        };

        let cheek_rest_bonus = if self.has_cheek_rest { 1.05 } else { 1.0 };

        type_factor * material_factor * cheek_rest_bonus
    }

    /// Get the recoil reduction factor
    pub fn recoil_reduction(&self) -> f64 {
        let base_reduction = match self.stock_type {
            StockType::Fixed | StockType::Adjustable => 1.0,
            StockType::Thumbhole => 1.05,
            StockType::Collapsible => 0.95,
            StockType::Folding => 0.9,
            StockType::Bullpup => 0.85,
            StockType::PistolGrip => 0.7,
        };

        let recoil_pad_bonus = if self.has_recoil_pad { 1.1 } else { 1.0 };
        let weight_factor = 1.0 + (self.weight_g - 500.0) / 1000.0 * 0.1;

        base_reduction * recoil_pad_bonus * weight_factor.max(0.8)
    }

    /// Adjust stock length (if adjustable)
    pub fn adjust_length(&mut self, position: u32) -> Result<(), String> {
        if !self.length_adjustable {
            return Err("Stock is not adjustable".to_string());
        }

        if position == 0 || position > self.max_positions {
            return Err(format!("Position must be between 1 and {}", self.max_positions));
        }

        self.current_position = position;
        Ok(())
    }

    /// Get current effective length of pull
    pub fn effective_length_of_pull(&self) -> f64 {
        if self.length_adjustable {
            let base_length = self.length_of_pull_mm;
            let adjustment = (self.current_position as f64 - 1.0) * 12.7; // ~0.5 inch per position
            base_length + adjustment
        } else {
            self.length_of_pull_mm
        }
    }

    /// Check if stock is currently folded (for folding stocks)
    pub fn is_folded(&self) -> bool {
        matches!(self.stock_type, StockType::Folding) && self.current_position == 0
    }

    /// Fold the stock (for folding stocks)
    pub fn fold(&mut self) -> Result<(), String> {
        if !matches!(self.stock_type, StockType::Folding) {
            return Err("Stock is not foldable".to_string());
        }
        self.current_position = 0;
        Ok(())
    }

    /// Unfold the stock (for folding stocks)
    pub fn unfold(&mut self) -> Result<(), String> {
        if !matches!(self.stock_type, StockType::Folding) {
            return Err("Stock is not foldable".to_string());
        }
        self.current_position = 1;
        Ok(())
    }
}

impl Default for Stock {
    fn default() -> Self {
        Self::new(
            StockType::Fixed,
            StockMaterial::Polymer,
            330.0, // 13 inches
            600.0, // 600g
        )
    }
}
