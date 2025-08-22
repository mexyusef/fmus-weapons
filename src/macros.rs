//! Convenient macros for weapon definitions

/// Macro to define a weapon with minimal boilerplate
#[macro_export]
macro_rules! define_weapon {
    (
        name: $name:expr,
        category: $category:expr,
        caliber: $caliber:expr,
        fire_rate_rpm: $fire_rate:expr,
        effective_range_m: $range:expr,
        weight_kg: $weight:expr,
        capacity: $capacity:expr
    ) => {
        // This is a simplified macro - in a full implementation,
        // this would create a complete weapon struct
        format!(
            "Weapon: {} ({:?}), Caliber: {}, Fire Rate: {} RPM, Range: {}m, Weight: {}kg, Capacity: {}",
            $name, $category, $caliber, $fire_rate, $range, $weight, $capacity
        )
    };
}

/// Macro to define ammunition
#[macro_export]
macro_rules! define_ammo {
    (
        name: $name:expr,
        weight_g: $weight:expr,
        velocity_mps: $velocity:expr,
        energy_j: $energy:expr,
        penetration_mm: $penetration:expr
    ) => {
        format!(
            "Ammo: {}, Weight: {}g, Velocity: {}m/s, Energy: {}J, Penetration: {}mm",
            $name, $weight, $velocity, $energy, $penetration
        )
    };
}

/// Macro to define bombs
#[macro_export]
macro_rules! define_bomb {
    (
        name: $name:expr,
        category: $category:expr,
        weight_kg: $weight:expr,
        explosive_content_kg: $explosive:expr,
        guidance: $guidance:expr,
        range_km: $range:expr,
        accuracy_cep_m: $accuracy:expr
    ) => {
        format!(
            "Bomb: {} ({:?}), Weight: {}kg, Explosive: {}kg, Guidance: {:?}, Range: {}km, CEP: {}m",
            $name, $category, $weight, $explosive, $guidance, $range, $accuracy
        )
    };
}

/// Macro for quick weapon stats
#[macro_export]
macro_rules! weapon_stats {
    ($weapon:expr) => {
        format!(
            "Stats for {}: Weight: {:.1}kg, Length: {:.0}mm",
            $weapon.name(),
            $weapon.weight_kg(),
            $weapon.length_mm()
        )
    };
}
