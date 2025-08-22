//! Weapon categories
//!
//! This module organizes weapons into different categories based on
//! their characteristics, usage, and features.

/// Small arms including handguns, rifles, shotguns, and submachine guns
pub mod small_arms;

/// Crew-served weapons such as machine guns, mortars, and recoilless rifles
pub mod crew_served;

/// Artillery systems including field artillery, self-propelled howitzers, and rocket artillery
pub mod artillery;

/// Anti-tank and anti-material weapons
pub mod anti_tank;

/// Explosive weapons such as grenades, mines, and charges
pub mod explosives;

/// Air-dropped weapons including bombs and air-to-ground missiles
pub mod air_weapons;

/// Naval weapon systems
pub mod naval;

/// Anti-aircraft weapon systems
pub mod anti_aircraft;

/// Non-lethal weapon systems
pub mod non_lethal;

/// Unconventional weapon systems
pub mod unconventional;
