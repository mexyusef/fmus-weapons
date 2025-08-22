//! Weapon components and parts
//!
//! This module provides modular components that can be combined to create
//! complex weapon systems. Components include barrels, receivers, triggers,
//! stocks, magazines, sights, and accessories.

/// Barrel components for weapons
pub mod barrel;

/// Receiver components
pub mod receiver;

/// Trigger mechanisms
pub mod trigger;

/// Stock and grip components
pub mod stock;

/// Magazine and feeding systems
pub mod magazine;

/// Sighting systems and optics
pub mod sights;

/// Weapon accessories and attachments
pub mod accessories;

// Re-export commonly used types
pub use barrel::*;
pub use receiver::*;
pub use trigger::*;
pub use stock::*;
pub use magazine::*;
pub use sights::*;
pub use accessories::*;
