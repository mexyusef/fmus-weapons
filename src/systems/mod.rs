//! Weapon systems and integrations
//!
//! This module provides weapon system components that integrate
//! multiple subsystems for enhanced weapon performance.

/// Fire control systems
pub mod fire_control;

/// Targeting systems
pub mod targeting;

/// Recoil management systems
pub mod recoil;

/// Cooling systems
pub mod cooling;

/// Stabilization systems
pub mod stabilization;

/// Ammunition management systems
pub mod ammunition_management;

/// Maintenance systems
pub mod maintenance;

/// Logistics systems
pub mod logistics;

// Re-export commonly used types
pub use fire_control::*;
pub use targeting::*;
pub use recoil::*;
pub use cooling::*;
pub use stabilization::*;
pub use ammunition_management::*;
pub use maintenance::*;
pub use logistics::*;
