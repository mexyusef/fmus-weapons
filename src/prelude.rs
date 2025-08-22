//! Common types and functions for convenient imports
//!
//! This module re-exports frequently used types and functions from across the library
//! to make them available with a single import statement.

// Core exports
pub use crate::core::{Weapon, WeaponCharacteristics};
pub use crate::core::{Ammunition, AmmoCharacteristics, Magazine, AmmoStorage, AmmoType};
pub use crate::core::{Ballistics, FiringConditions, TrajectoryData, Impact, DragModel};
pub use crate::core::{DamageType, DamageEffect, DamageAssessment, Armor, TargetVulnerability, DamageModel};
pub use crate::core::{Deployable, TerrainCondition, DeploymentData};
pub use crate::core::{Accuracy, Reliability, Effectiveness, WeaponPerformance, PerformanceHistory};
pub use crate::core::{WeaponError, Result};

// Small arms exports
pub use crate::categories::small_arms::{
    FiringMode, SmallArm,
    Handgun, Rifle, Shotgun, SubmachineGun,
    Pistol, AssaultRifle
};
