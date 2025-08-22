//! Core abstractions and traits for the weapons library
//!
//! This module contains the fundamental traits and structures that form
//! the backbone of the weapons modeling system.

pub mod error;
pub use error::*;

pub mod weapon;
pub use weapon::*;

pub mod ammo;
pub use ammo::*;

pub mod ballistics;
pub use ballistics::*;

pub mod damage;
pub use damage::*;

pub mod deployment;
pub use deployment::*;

pub mod stats;
pub use stats::*;

pub mod ammunition;
pub use ammunition::*;
