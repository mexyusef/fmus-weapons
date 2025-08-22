//! Comprehensive weapon simulation example
//!
//! This example demonstrates the key features of the FMUS weapons library,
//! including weapon creation, ammunition management, and simulation capabilities.

use fmus_weapons::core::*;
use fmus_weapons::ammunition::small_caliber::SmallCaliberAmmo;
use fmus_weapons::categories::small_arms::{SmallArm, Pistol, AssaultRifle};
use fmus_weapons::effects::*;
use fmus_weapons::systems::*;
use fmus_weapons::simulation::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("FMUS Weapons Library - Comprehensive Example");
    println!("============================================\n");

    // 1. Create ammunition
    println!("1. Creating ammunition...");
    let nato_556 = SmallCaliberAmmo::NATO556;
    let ammo_characteristics = nato_556.characteristics();
    println!("   Created: {}", ammo_characteristics.name);
    println!("   Caliber: {:.2}mm", ammo_characteristics.caliber_mm);
    println!("   Muzzle Velocity: {:.0} m/s", ammo_characteristics.muzzle_velocity_mps);
    println!("   Effective Range: {:.0}m\n", ammo_characteristics.effective_range_m);

    // 2. Create a weapon
    println!("2. Creating weapon...");
    let weapon_characteristics = WeaponCharacteristics {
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

    let mut assault_rifle = AssaultRifle::new(weapon_characteristics, nato_556.clone());
    println!("   Created: {}", assault_rifle.designation());
    println!("   Category: {:?}", assault_rifle.category());
    println!("   Weight: {:.1} kg", assault_rifle.weight_kg());
    println!("   Condition: {:.1}%\n", assault_rifle.condition() * 100.0);

    // 3. Load ammunition
    println!("3. Loading ammunition...");
    if assault_rifle.is_loaded() {
        println!("   Weapon is loaded and ready");
    } else {
        println!("   Weapon needs to be loaded");
    }
    println!("   Operational status: {}\n", assault_rifle.is_operational());

    // 4. Fire the weapon
    println!("4. Firing weapon...");
    match assault_rifle.fire() {
        Ok(outcome) => {
            println!("   Fired {} rounds", outcome.rounds_fired);
            println!("   Hit probability: {:.1}%", outcome.hit_probability * 100.0);
            println!("   Effective range: {:.0}m", outcome.effective_range_m);
            println!("   Muzzle velocity: {:.0} m/s", outcome.muzzle_velocity_mps);
        }
        Err(error) => {
            println!("   Firing failed: {:?}", error);
        }
    }
    println!();

    // 5. Demonstrate effects system
    println!("5. Analyzing weapon effects...");
    let mut effect_calculator = EffectCalculator::new();
    let effects = effect_calculator.calculate_small_arms_effects(
        ammo_characteristics.caliber_mm,
        ammo_characteristics.muzzle_velocity_mps,
        ammo_characteristics.weight_g,
    );

    println!("   Damage effects: {} types", effects.damage_effects.len());
    println!("   Environmental effects: {} types", effects.environmental_effects.len());
    println!("   Total damage at 100m: {:.1}", effects.total_damage_at_range(100.0));
    println!("   Max effective range: {:.0}m\n", effects.max_effective_range());

    // 6. Environmental conditions
    println!("6. Testing environmental conditions...");
    let desert_conditions = EnvironmentalConditions::desert();
    let arctic_conditions = EnvironmentalConditions::arctic();
    
    println!("   Desert conditions:");
    println!("     Temperature: {:.0}°C", desert_conditions.temperature_c);
    println!("     Humidity: {:.0}%", desert_conditions.humidity_percent);
    println!("     Air density factor: {:.3}", desert_conditions.air_density_factor());
    
    println!("   Arctic conditions:");
    println!("     Temperature: {:.0}°C", arctic_conditions.temperature_c);
    println!("     Wind speed: {:.0} m/s", arctic_conditions.wind_speed_mps);
    println!("     Air density factor: {:.3}\n", arctic_conditions.air_density_factor());

    // 7. Ballistics simulation
    println!("7. Running ballistics simulation...");
    let ballistics_params = BallisticsParameters {
        time_step: 0.01,
        max_time: 10.0,
        projectile: ProjectileCharacteristics {
            mass_kg: ammo_characteristics.weight_g / 1000.0,
            diameter_m: ammo_characteristics.caliber_mm / 1000.0,
            ballistic_coefficient: ammo_characteristics.ballistic_coefficient,
            initial_velocity: ammo_characteristics.muzzle_velocity_mps,
            launch_angle_deg: 0.0,
            launch_azimuth_deg: 0.0,
        },
        environment: EnvironmentalConditions::default(),
    };

    let mut ballistics_sim = BallisticsSimulator::new(ballistics_params);
    let trajectory = ballistics_sim.calculate_trajectory();
    
    println!("   Trajectory calculated with {} points", trajectory.points.len());
    println!("   Maximum height: {:.1}m", trajectory.max_height);
    println!("   Total range: {:.0}m", trajectory.range);
    println!("   Time of flight: {:.3}s", trajectory.time_of_flight);
    println!("   Impact velocity: {:.0} m/s", trajectory.impact_velocity);
    println!("   Impact energy: {:.0} J\n", trajectory.impact_energy);

    // 8. Scenario simulation
    println!("8. Running scenario simulation...");
    let target_practice = ScenarioTemplates::target_practice();
    println!("   Scenario: {}", target_practice.name);
    println!("   Description: {}", target_practice.description);
    println!("   Targets: {}", target_practice.targets.len());
    println!("   Objectives: {}\n", target_practice.objectives.len());

    // 9. Monte Carlo analysis
    println!("9. Running Monte Carlo analysis...");
    let mc_params = MonteCarloParameters {
        iterations: 100, // Reduced for example
        base_environment: EnvironmentalConditions::default(),
        variations: ParameterVariations::default(),
        random_seed: Some(42),
    };

    let mut mc_simulator = MonteCarloSimulator::new(mc_params);
    let mc_results = mc_simulator.run_simulation();
    
    println!("   Completed {} iterations", mc_results.iterations);
    println!("   Mean hit rate: {:.1}%", mc_results.hit_rate.mean * 100.0);
    println!("   Hit rate std dev: {:.1}%", mc_results.hit_rate.std_dev * 100.0);
    println!("   95% confidence interval: {:.1}% - {:.1}%", 
             mc_results.confidence_intervals.hit_rate_95.0 * 100.0,
             mc_results.confidence_intervals.hit_rate_95.1 * 100.0);
    println!();

    // 10. Weapon system integration
    println!("10. Demonstrating weapon system integration...");
    let weapon_system = WeaponSystem::new(assault_rifle);
    println!("    System status: {:?}", weapon_system.get_status());
    
    let readiness = weapon_system.readiness_assessment();
    println!("    Overall readiness: {:.1}%", readiness.overall_readiness * 100.0);
    println!("    Weapon condition: {:.1}%", readiness.weapon_condition * 100.0);
    println!("    Available ammo types: {}", readiness.ammunition_status.available_types.len());
    
    if !readiness.limiting_factors.is_empty() {
        println!("    Limiting factors:");
        for factor in &readiness.limiting_factors {
            println!("      - {}", factor);
        }
    }
    println!();

    // 11. Maintenance demonstration
    println!("11. Maintenance system demonstration...");
    let mut maintenance_system = MaintenanceSystem::new();
    
    // Add a maintenance schedule
    let schedule = MaintenanceSchedule {
        component: "M4A1 Carbine".to_string(),
        interval_hours: 100.0,
        last_maintenance: 0.0,
        next_maintenance: 100.0,
        maintenance_type: MaintenanceType::Cleaning,
        estimated_time_hours: 1.0,
        required_parts: vec![],
    };
    maintenance_system.add_schedule(schedule);
    
    let alerts = maintenance_system.check_maintenance_due(150.0); // 150 hours of operation
    println!("    Maintenance alerts: {}", alerts.len());
    for alert in &alerts {
        println!("      - {}: {:?} ({:.1}h overdue)", 
                 alert.component, alert.maintenance_type, alert.time_overdue_hours);
    }
    println!();

    // 12. Ammunition management
    println!("12. Ammunition management demonstration...");
    let mut ammo_mgmt = AmmunitionManagementSystem::new();
    ammo_mgmt.add_ammunition("5.56x45mm NATO".to_string(), 1000, 0.50);
    ammo_mgmt.add_ammunition("7.62x51mm NATO".to_string(), 500, 1.20);
    
    let status = ammo_mgmt.get_status();
    println!("    Total rounds available: {}", status.rounds_available);
    println!("    Available ammunition types: {}", status.available_types.len());
    
    let low_stock_alerts = ammo_mgmt.check_low_stock();
    if low_stock_alerts.is_empty() {
        println!("    No low stock alerts");
    } else {
        println!("    Low stock alerts: {}", low_stock_alerts.len());
    }
    println!();

    println!("Example completed successfully!");
    println!("\nThis example demonstrated:");
    println!("- Ammunition creation and characteristics");
    println!("- Weapon instantiation and operation");
    println!("- Effects calculation and analysis");
    println!("- Environmental condition modeling");
    println!("- Ballistics simulation");
    println!("- Scenario-based simulation");
    println!("- Monte Carlo statistical analysis");
    println!("- Integrated weapon systems");
    println!("- Maintenance management");
    println!("- Ammunition management");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_weapon_creation() {
        let nato_556 = SmallCaliberAmmo::NATO556;
        let characteristics = nato_556.characteristics();
        assert_eq!(characteristics.name, "5.56x45mm NATO");
        assert!(characteristics.muzzle_velocity_mps > 0.0);
    }

    #[test]
    fn test_ballistics_simulation() {
        let params = BallisticsParameters::default();
        let mut sim = BallisticsSimulator::new(params);
        let trajectory = sim.calculate_trajectory();
        
        assert!(!trajectory.points.is_empty());
        assert!(trajectory.range > 0.0);
        assert!(trajectory.time_of_flight > 0.0);
    }

    #[test]
    fn test_monte_carlo_simulation() {
        let params = MonteCarloParameters {
            iterations: 10, // Small number for testing
            ..Default::default()
        };
        
        let mut simulator = MonteCarloSimulator::new(params);
        let results = simulator.run_simulation();
        
        assert_eq!(results.iterations, 10);
        assert!(results.hit_rate.mean >= 0.0 && results.hit_rate.mean <= 1.0);
    }
}
