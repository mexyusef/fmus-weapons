//! Ammunition types and characteristics
//!
//! This module provides comprehensive ammunition modeling for various
//! weapon systems, from small caliber rounds to large explosive shells.

/// Small caliber ammunition (up to 12.7mm)
pub mod small_caliber;

/// Medium caliber ammunition (12.7mm to 40mm)
pub mod medium_caliber;

/// Large caliber ammunition (40mm and above)
pub mod large_caliber;

/// Artillery shells and projectiles
pub mod shells;

/// Rocket and missile ammunition
pub mod rockets;

/// Guided missiles
pub mod missiles;

/// Explosive ammunition and warheads
pub mod explosives;

// Re-export commonly used types
pub use small_caliber::*;
pub use medium_caliber::*;
pub use large_caliber::*;
pub use shells::*;
pub use rockets::*;
pub use missiles::*;
pub use explosives::*;
