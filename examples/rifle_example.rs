use fmus_weapons::core::weapon::{Weapon, WeaponCharacteristics};
use fmus_weapons::core::ammunition::{Ammunition, AmmoCharacteristics, Magazine, AmmoType};
use fmus_weapons::core::stats::{Accuracy, Reliability, Effectiveness, WeaponPerformance};
use fmus_weapons::core::damage::{DamageEffect, DamageType};
use fmus_weapons::categories::small_arms::{SmallArm, FiringMode, AssaultRifle, Rifle};

/// This example demonstrates creating and using a rifle
fn main() {
    println!("FMUS-Weapons Rifle Example");
    println!("---------------------------\n");

    // Create a simple rifle ammunition
    let rifle_ammo = create_rifle_ammo();

    // Create a basic rifle
    let mut m4a1 = create_m4a1_rifle();

    println!("Created weapon: {}", m4a1.name());
    println!("Weight: {:.2} kg", m4a1.weight_kg());
    println!("Length: {:.2} mm", m4a1.length_mm());
    println!("Effective range: {:.2} m", m4a1.effective_range());
    println!("MOA accuracy: {:.2}", m4a1.moa_accuracy());

    // Create and load a magazine
    let mut magazine = Magazine::new(
        "STANAG 30-round".to_string(),
        30,
        rifle_ammo.clone(),
        105.0, // empty mag weight in grams
    );

    println!("\nLoading magazine with {} rounds", magazine.current_count);
    match m4a1.small_arm.load_magazine(magazine) {
        Ok(_) => println!("Magazine loaded successfully"),
        Err(e) => println!("Error loading magazine: {}", e),
    }

    // Set firing mode
    println!("\nSetting firing mode to burst");
    match m4a1.small_arm.set_firing_mode(FiringMode::Burst) {
        Ok(_) => println!("Mode set to burst"),
        Err(e) => println!("Error setting mode: {}", e),
    }

    // Set burst size
    println!("Setting burst size to 3 rounds");
    match m4a1.small_arm.set_burst_size(3) {
        Ok(_) => println!("Burst size set to 3"),
        Err(e) => println!("Error setting burst size: {}", e),
    }

    // Fire the rifle
    println!("\nFiring the rifle...");
    match m4a1.fire() {
        Ok(_) => println!("Weapon fired successfully"),
        Err(e) => println!("Error firing weapon: {}", e),
    }

    // Check rounds remaining
    println!("Rounds remaining: {}", m4a1.small_arm.rounds_in_magazine());

    // Add some attachments
    println!("\nAdding accessories:");

    println!("- Attaching a suppressor");
    m4a1.small_arm.attach_accessory("suppressor");

    println!("- Attaching a foregrip");
    m4a1.small_arm.attach_accessory("foregrip");

    // Check updated specs
    println!("\nUpdated weapon specs:");
    println!("Weight: {:.2} kg", m4a1.weight_kg());
    println!("Length: {:.2} mm", m4a1.length_mm());
    println!("MOA accuracy: {:.2}", m4a1.moa_accuracy());

    // Toggle the stock
    println!("\nFolding the stock");
    let stock_extended = m4a1.toggle_stock();
    println!("Stock extended: {}", stock_extended);
    println!("New length: {:.2} mm", m4a1.length_mm());

    // Perform maintenance
    println!("\nPerforming weapon maintenance");
    match m4a1.maintenance() {
        Ok(_) => println!("Maintenance completed successfully"),
        Err(e) => println!("Error during maintenance: {}", e),
    }

    println!("\nExample completed");
}

/// Create a standard rifle ammunition (5.56x45mm NATO)
fn create_rifle_ammo() -> AmmoCharacteristics {
    // Create damage effects for the ammunition
    let mut damage_effects = Vec::new();

    // Penetration damage effect
    damage_effects.push(DamageEffect {
        damage_type: DamageType::Penetration,
        severity: 0.7,
        radius_m: 0.0, // Point damage
        duration_sec: 0.0, // Instantaneous
        penetration_mm: Some(3.0), // mm of steel at 100m
        area_m2: None,
        angle_degrees: None,
    });

    // Create the ammunition characteristics
    AmmoCharacteristics {
        name: "5.56x45mm NATO M855".to_string(),
        caliber_mm: 5.56,
        weight_g: 4.0,
        muzzle_velocity_mps: 940.0,
        effective_range_m: 500.0,
        maximum_range_m: 3000.0,
        penetration_mm_at_100m: Some(3.0),
        ballistic_coefficient: 0.304,
        damage_effects,
    }
}

/// Create an M4A1 assault rifle
fn create_m4a1_rifle() -> AssaultRifle<AmmoCharacteristics> {
    // Create weapon characteristics
    let characteristics = WeaponCharacteristics {
        name: "M4A1 Carbine".to_string(),
        weight_kg: 2.88,
        length_mm: 756.0,
        manufacturer: "Colt".to_string(),
        country_of_origin: "USA".to_string(),
        year_introduced: 1994,
    };

    // Create accuracy statistics
    let accuracy = Accuracy::new(0.85, 500.0, 4.0);

    // Create reliability statistics
    let reliability = Reliability::new(3500.0, 0.95);

    // Create effectiveness statistics
    let effectiveness = Effectiveness::new(0.8, 0.5, 0.3, 25.0);

    // Create overall performance stats
    let performance = WeaponPerformance {
        accuracy,
        reliability,
        effectiveness,
        rate_of_fire: 800,
        handling: 0.85,
        mobility: 0.9,
        condition: 1.0,
    };

    // Create available firing modes
    let firing_modes = vec![FiringMode::Single, FiringMode::Burst, FiringMode::Automatic];

    // Create the small arm base
    let small_arm = SmallArm::new(
        characteristics,
        firing_modes,
        800, // Rate of fire
        30,  // Magazine capacity
        368.0, // Barrel length in mm
        performance,
        "Iron sights".to_string(),
        500.0, // Effective range
        3000.0, // Maximum range
    );

    // Create the assault rifle
    AssaultRifle::new(
        small_arm,
        false, // No adjustable gas system
        "Collapsible", // Stock type
    )
}
