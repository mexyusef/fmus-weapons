//! Usage patterns and procedures
//!
//! This module provides common usage patterns, training procedures,
//! and deployment strategies for weapon systems.

/// Training procedures and scenarios
pub mod training;

/// Maintenance procedures
pub mod maintenance;

/// Deployment strategies
pub mod deployment;

// Re-export commonly used types
pub use training::*;
pub use maintenance::*;
pub use deployment::*;
