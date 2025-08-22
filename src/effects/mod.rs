//! Weapon effects modeling
//!
//! This module models the various effects that weapons can have,
//! including impact, blast, fragmentation, penetration, and more.

/// Impact effects from kinetic projectiles
pub mod impact;

/// Blast effects from explosives
pub mod blast;

/// Fragmentation patterns and effects
pub mod fragmentation;

/// Penetration mechanics
pub mod penetration;

/// Incendiary effects
pub mod incendiary;

/// Radiation effects
pub mod radiation;

/// Environmental effects
pub mod environmental;

/// Target effects
pub mod target;

/// Weapon self-effects
pub mod weapon;

// Re-export commonly used types
pub use impact::*;
pub use blast::*;
pub use fragmentation::*;
pub use penetration::*;
pub use incendiary::*;
pub use radiation::*;
pub use environmental::*;
pub use target::*;
pub use weapon::*;
