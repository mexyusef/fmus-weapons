//! # FMUS-Weapons
//!
//! A comprehensive, high-impact library for modeling and simulating military weapons
//! from small arms to artillery to bombs.
//!
//! This library provides a modular, extensible framework for creating, configuring,
//! and simulating various weapon systems with realistic behavior.

/// Core abstractions and traits for weapon systems
pub mod core;

/// Weapon categories from small arms to artillery to bombs
pub mod categories;

/// Individual weapon components and parts
pub mod components;

/// Ammunition types and characteristics
pub mod ammunition;

/// Weapon effects modeling
pub mod effects;

/// Weapon systems and integrations
pub mod systems;

/// Simulation capabilities
pub mod simulation;

/// Usage patterns and procedures
pub mod usage;

/// Utility functions and constants
pub mod utils;

/// Re-exports of commonly used types and functions
pub mod prelude;

// Export macros for convenient weapon definitions
#[macro_use]
mod macros;

// Re-export macros at crate root
pub use macros::*;
