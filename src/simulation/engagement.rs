//! Engagement simulation
//!
//! This module provides detailed simulation of weapon engagements,
//! including target acquisition, firing solutions, and hit assessment.

use crate::core::{Weapon, WeaponError, FiringOutcome};
use crate::effects::EnvironmentalConditions;

/// Engagement simulation engine
#[derive(Debug)]
pub struct EngagementSimulator {
    /// Current simulation parameters
    parameters: EngagementParameters,
    /// Simulation state
    state: EngagementState,
}

/// Parameters for engagement simulation
#[derive(Debug, Clone)]
pub struct EngagementParameters {
    /// Time step for simulation in seconds
    pub time_step: f64,
    /// Maximum simulation duration in seconds
    pub max_duration: f64,
    /// Environmental conditions
    pub environment: EnvironmentalConditions,
    /// Engagement rules
    pub rules: EngagementRules,
}

/// Rules governing the engagement
#[derive(Debug, Clone)]
pub struct EngagementRules {
    /// Maximum range for engagement in meters
    pub max_engagement_range: f64,
    /// Minimum range for engagement in meters
    pub min_engagement_range: f64,
    /// Rules of engagement
    pub roe: RulesOfEngagement,
    /// Ammunition constraints
    pub ammo_constraints: AmmoConstraints,
}

/// Rules of engagement
#[derive(Debug, Clone)]
pub enum RulesOfEngagement {
    /// Engage all targets
    EngageAll,
    /// Engage only hostile targets
    EngageHostile,
    /// Engage only when fired upon
    SelfDefense,
    /// Custom rules
    Custom(String),
}

/// Ammunition constraints
#[derive(Debug, Clone)]
pub struct AmmoConstraints {
    /// Maximum rounds per engagement
    pub max_rounds_per_engagement: u32,
    /// Maximum total rounds
    pub max_total_rounds: u32,
    /// Preferred ammunition types
    pub preferred_ammo_types: Vec<String>,
}

/// Current state of the engagement
#[derive(Debug, Clone)]
pub struct EngagementState {
    /// Current simulation time
    pub current_time: f64,
    /// Engagement phase
    pub phase: EngagementPhase,
    /// Target information
    pub target_info: Option<TargetInfo>,
    /// Weapon status
    pub weapon_status: WeaponStatus,
    /// Engagement results
    pub results: EngagementResults,
}

/// Phases of an engagement
#[derive(Debug, Clone, PartialEq)]
pub enum EngagementPhase {
    /// Searching for targets
    Search,
    /// Target detected, acquiring
    Acquisition,
    /// Target acquired, calculating firing solution
    Tracking,
    /// Firing at target
    Engagement,
    /// Assessing results
    Assessment,
    /// Engagement complete
    Complete,
}

/// Information about the target
#[derive(Debug, Clone)]
pub struct TargetInfo {
    /// Target position (x, y, z) in meters
    pub position: (f64, f64, f64),
    /// Target velocity (vx, vy, vz) in m/s
    pub velocity: (f64, f64, f64),
    /// Target size in square meters
    pub size_m2: f64,
    /// Target type
    pub target_type: String,
    /// Detection confidence (0.0 to 1.0)
    pub confidence: f64,
    /// Time of last update
    pub last_update: f64,
}

/// Current weapon status
#[derive(Debug, Clone)]
pub struct WeaponStatus {
    /// Weapon condition (0.0 to 1.0)
    pub condition: f64,
    /// Ready to fire
    pub ready: bool,
    /// Ammunition loaded
    pub ammo_loaded: u32,
    /// Current accuracy
    pub accuracy: f64,
}

/// Results of the engagement
#[derive(Debug, Clone)]
pub struct EngagementResults {
    /// Total rounds fired
    pub rounds_fired: u32,
    /// Number of hits
    pub hits: u32,
    /// Engagement duration in seconds
    pub duration: f64,
    /// Target eliminated
    pub target_eliminated: bool,
    /// Engagement success
    pub success: bool,
}

impl EngagementSimulator {
    /// Create a new engagement simulator
    pub fn new(parameters: EngagementParameters) -> Self {
        Self {
            parameters,
            state: EngagementState::new(),
        }
    }

    /// Run a complete engagement simulation
    pub fn simulate_engagement<W: Weapon>(&mut self, weapon: &mut W, target: TargetInfo) -> Result<EngagementResults, String> {
        self.state = EngagementState::new();
        self.state.target_info = Some(target);
        
        while self.state.current_time < self.parameters.max_duration && 
              self.state.phase != EngagementPhase::Complete {
            self.step_simulation(weapon)?;
            self.state.current_time += self.parameters.time_step;
        }
        
        Ok(self.state.results.clone())
    }

    /// Step the simulation forward
    fn step_simulation<W: Weapon>(&mut self, weapon: &mut W) -> Result<(), String> {
        match self.state.phase {
            EngagementPhase::Search => {
                if self.state.target_info.is_some() {
                    self.state.phase = EngagementPhase::Acquisition;
                }
            }
            EngagementPhase::Acquisition => {
                // Simulate target acquisition time
                if self.state.current_time > 2.0 { // 2 second acquisition time
                    self.state.phase = EngagementPhase::Tracking;
                }
            }
            EngagementPhase::Tracking => {
                // Calculate firing solution
                if let Some(target) = &self.state.target_info {
                    let range = self.calculate_range_to_target(target);
                    if range <= self.parameters.rules.max_engagement_range &&
                       range >= self.parameters.rules.min_engagement_range {
                        self.state.phase = EngagementPhase::Engagement;
                    }
                }
            }
            EngagementPhase::Engagement => {
                // Fire weapon
                if weapon.is_loaded() && weapon.is_operational() {
                    match weapon.fire() {
                        Ok(outcome) => {
                            self.state.results.rounds_fired += outcome.rounds_fired;
                            
                            // Simulate hit probability
                            let hit_prob = self.calculate_hit_probability(&outcome);
                            if self.random_hit(hit_prob) {
                                self.state.results.hits += 1;
                                
                                // Check if target is eliminated
                                if self.state.results.hits >= 1 { // Simple: 1 hit = elimination
                                    self.state.results.target_eliminated = true;
                                    self.state.phase = EngagementPhase::Assessment;
                                }
                            }
                        }
                        Err(_) => {
                            // Weapon malfunction or out of ammo
                            self.state.phase = EngagementPhase::Assessment;
                        }
                    }
                } else {
                    self.state.phase = EngagementPhase::Assessment;
                }
            }
            EngagementPhase::Assessment => {
                // Assess engagement results
                self.state.results.duration = self.state.current_time;
                self.state.results.success = self.state.results.target_eliminated;
                self.state.phase = EngagementPhase::Complete;
            }
            EngagementPhase::Complete => {
                // Engagement finished
            }
        }
        
        Ok(())
    }

    /// Calculate range to target
    fn calculate_range_to_target(&self, target: &TargetInfo) -> f64 {
        let (x, y, z) = target.position;
        (x * x + y * y + z * z).sqrt()
    }

    /// Calculate hit probability
    fn calculate_hit_probability(&self, outcome: &FiringOutcome) -> f64 {
        let base_prob = outcome.hit_probability;
        
        // Environmental factors
        let wind_factor = 1.0 - (self.parameters.environment.wind_speed_mps / 20.0).min(0.3);
        let visibility_factor = (self.parameters.environment.visibility_m / 1000.0).min(1.0);
        
        // Target factors
        if let Some(target) = &self.state.target_info {
            let range = self.calculate_range_to_target(target);
            let range_factor = if range <= outcome.effective_range_m {
                1.0
            } else {
                (outcome.effective_range_m / range).min(1.0)
            };
            
            let size_factor = (target.size_m2 / 1.0).min(2.0);
            let velocity_magnitude = (target.velocity.0.powi(2) + target.velocity.1.powi(2) + target.velocity.2.powi(2)).sqrt();
            let mobility_factor = 1.0 - (velocity_magnitude / 50.0).min(0.5);
            
            base_prob * wind_factor * visibility_factor * range_factor * size_factor * mobility_factor
        } else {
            base_prob * wind_factor * visibility_factor
        }
    }

    /// Simulate random hit based on probability
    fn random_hit(&self, probability: f64) -> bool {
        // Simple pseudo-random based on current time
        let pseudo_random = (self.state.current_time * 12345.0) % 1.0;
        pseudo_random < probability
    }

    /// Get current engagement state
    pub fn get_state(&self) -> &EngagementState {
        &self.state
    }
}

impl EngagementState {
    /// Create a new engagement state
    pub fn new() -> Self {
        Self {
            current_time: 0.0,
            phase: EngagementPhase::Search,
            target_info: None,
            weapon_status: WeaponStatus::default(),
            results: EngagementResults::default(),
        }
    }
}

impl Default for WeaponStatus {
    fn default() -> Self {
        Self {
            condition: 1.0,
            ready: true,
            ammo_loaded: 30,
            accuracy: 0.8,
        }
    }
}

impl Default for EngagementResults {
    fn default() -> Self {
        Self {
            rounds_fired: 0,
            hits: 0,
            duration: 0.0,
            target_eliminated: false,
            success: false,
        }
    }
}

impl Default for EngagementParameters {
    fn default() -> Self {
        Self {
            time_step: 0.1,
            max_duration: 60.0,
            environment: EnvironmentalConditions::default(),
            rules: EngagementRules::default(),
        }
    }
}

impl Default for EngagementRules {
    fn default() -> Self {
        Self {
            max_engagement_range: 1000.0,
            min_engagement_range: 10.0,
            roe: RulesOfEngagement::EngageHostile,
            ammo_constraints: AmmoConstraints::default(),
        }
    }
}

impl Default for AmmoConstraints {
    fn default() -> Self {
        Self {
            max_rounds_per_engagement: 10,
            max_total_rounds: 100,
            preferred_ammo_types: vec!["Standard".to_string()],
        }
    }
}
