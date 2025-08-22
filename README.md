# FMUS Weapons Library

A Rust library for modeling, simulating, and analyzing weapon systems, ammunition, ballistics, and combat scenarios. This library provides a realistic and detailed framework for weapon system simulation with scientific accuracy and modular design.

## Features

### Core Weapon Systems
- **Detailed Weapon Modeling**: Realistic weapon characteristics including accuracy, reliability, condition tracking
- **Multiple Weapon Categories**: Small arms (pistols, rifles, machine guns), artillery, and specialized weapons
- **Ammunition Management**: Comprehensive ammunition types with ballistic properties and damage effects
- **Magazine and Storage Systems**: Realistic ammunition storage and feeding mechanisms

### Advanced Simulation
- **Ballistics Engine**: Physics-based trajectory calculation with environmental effects
- **Environmental Modeling**: Weather, atmospheric conditions, and their impact on weapon performance
- **Monte Carlo Analysis**: Statistical analysis with confidence intervals and sensitivity studies
- **Scenario Simulation**: Complex multi-target, multi-weapon engagement scenarios

### Effects and Damage
- **Damage Modeling**: Kinetic, explosive, thermal, and other damage types
- **Target Effects**: Penetration, fragmentation, suppression, and incapacitation
- **Environmental Effects**: Sound, flash, smoke, debris, and ground disturbance
- **Weapon Self-Effects**: Recoil, heat buildup, wear, fouling, and reliability impacts

### System Integration
- **Fire Control Systems**: Targeting, range finding, and firing solutions
- **Maintenance Management**: Scheduled maintenance, condition tracking, and resource management
- **Logistics Systems**: Supply chain, transportation, and inventory management
- **Performance Analytics**: Comprehensive metrics and reporting

## Quick Start

Add this to your `Cargo.toml`:

```toml
[dependencies]
fmus-weapons = "1.0.0"
```

### Basic Usage

```rust
use fmus_weapons::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create ammunition
    let nato_556 = SmallCaliberAmmo::NATO556;
    println!("Ammunition: {}", nato_556.name());

    // Create weapon characteristics
    let characteristics = WeaponCharacteristics {
        name: "M4A1 Carbine".to_string(),
        designation: "M4A1".to_string(),
        category: WeaponCategory::AssaultRifle,
        manufacturer: "Colt".to_string(),
        country_of_origin: "United States".to_string(),
        year_introduced: 1994,
        weight_kg: 3.4,
        length_mm: 838.0,
        barrel_length_mm: 368.0,
        rate_of_fire_rpm: 700,
        effective_range_m: 500.0,
        maximum_range_m: 3600.0,
        muzzle_velocity_mps: 884.0,
        accuracy: 0.85,
    };

    // Create weapon
    let mut rifle = AssaultRifle::new(characteristics, nato_556);

    // Fire the weapon
    let outcome = rifle.fire()?;
    println!("Fired {} rounds", outcome.rounds_fired);
    println!("Hit probability: {:.1}%", outcome.hit_probability * 100.0);

    // Perform maintenance
    let maintenance_report = rifle.maintenance()?;
    println!("Maintenance completed: {:.1}% condition",
             maintenance_report.condition_after * 100.0);

    Ok(())
}
```

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
fmus-weapons = "1.0.0"
```

## Categories

The library covers:

- **Small Arms** - Pistols, rifles, shotguns, SMGs
- **Automatic Weapons** - LMGs, GPMGs, HMGs
- **Launchers** - RPGs, ATGMs, MANPADs
- **Explosives** - Grenades, mines, IEDs
- **Artillery** - Mortars, howitzers, field guns
- **Bombs** - Aerial bombs, guided bombs, bunker busters
- **Vehicle Weapons** - Tank guns, autocannons, naval guns
- **Anti-Air** - AA guns, CIWS
- **Directed Energy** - Laser weapons, EMP devices
- **Melee** - Combat knives, bayonets

## Features

```rust
// Basic usage
fmus-weapons = "1.0.0"

// Enable serialization (serde support)
fmus-weapons = { version = "1.0.0", features = ["serialization"] }

// Enable advanced simulation capabilities
fmus-weapons = { version = "1.0.0", features = ["simulation"] }

// All features
fmus-weapons = { version = "1.0.0", features = ["full"] }
```

## License

MIT

at your option.
