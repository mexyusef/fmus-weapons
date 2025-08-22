//! Logging infrastructure

use log::{info, warn, error, debug};

/// Initialize logging for the library
pub fn init_logging() {
    env_logger::init();
}

/// Log weapon firing event
pub fn log_weapon_fire(weapon_name: &str, rounds_fired: u32) {
    info!("Weapon '{}' fired {} rounds", weapon_name, rounds_fired);
}

/// Log weapon malfunction
pub fn log_weapon_malfunction(weapon_name: &str, error: &str) {
    error!("Weapon '{}' malfunction: {}", weapon_name, error);
}

/// Log maintenance event
pub fn log_maintenance(weapon_name: &str, maintenance_type: &str) {
    info!("Maintenance performed on '{}': {}", weapon_name, maintenance_type);
}

/// Log simulation event
pub fn log_simulation_start(scenario_name: &str) {
    info!("Starting simulation: {}", scenario_name);
}

/// Log simulation completion
pub fn log_simulation_complete(scenario_name: &str, duration_ms: u64) {
    info!("Simulation '{}' completed in {}ms", scenario_name, duration_ms);
}

/// Log warning
pub fn log_warning(message: &str) {
    warn!("{}", message);
}

/// Log debug information
pub fn log_debug(message: &str) {
    debug!("{}", message);
}
