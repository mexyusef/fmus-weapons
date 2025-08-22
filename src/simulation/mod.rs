//! Simulation capabilities
//!
//! This module provides comprehensive simulation capabilities for
//! weapon systems, including environmental effects, trajectory
//! calculation, and damage modeling.

/// Environmental simulation
pub mod environment;

/// Trajectory calculation
pub mod trajectory;

/// Force modeling
pub mod forces;

/// Hit detection systems
pub mod hit_detection;

/// Damage modeling
pub mod damage_model;

/// Scenario simulation
pub mod scenario;

/// Engagement simulation
pub mod engagement;

/// Ballistics simulation
pub mod ballistics_sim;

/// Monte Carlo simulation
pub mod monte_carlo;

// Re-export commonly used types
pub use environment::*;
pub use trajectory::*;
pub use forces::*;
pub use hit_detection::*;
pub use damage_model::*;
pub use scenario::*;
pub use engagement::*;
pub use ballistics_sim::*;
pub use monte_carlo::*;
