//! Scenario simulation
//!
//! This module provides scenario-based simulation capabilities,
//! allowing for complex multi-target, multi-weapon scenarios.

use crate::core::{Weapon, WeaponError};
use crate::effects::EnvironmentalConditions;
use std::collections::HashMap;

/// Target information for engagement
#[derive(Debug, Clone)]
pub struct Target {
    /// Target position (x, y, z) in meters
    pub position: (f64, f64, f64),
    /// Target velocity (vx, vy, vz) in m/s
    pub velocity: (f64, f64, f64),
    /// Target size in square meters
    pub size_m2: f64,
    /// Target mobility factor (0.0 to 1.0)
    pub mobility: f64,
    /// Target type
    pub target_type: String,
}

/// Result of an engagement
#[derive(Debug, Clone)]
pub struct EngagementResult {
    /// Target that was engaged
    pub target: Target,
    /// Calculated hit probability
    pub hit_probability: f64,
    /// Whether the engagement was successful
    pub success: bool,
}

/// A simulation scenario
#[derive(Debug, Clone)]
pub struct Scenario {
    /// Scenario name
    pub name: String,
    /// Scenario description
    pub description: String,
    /// Start time of the scenario
    pub start_time: f64,
    /// Duration of the scenario
    pub duration: f64,
    /// Targets in the scenario
    pub targets: Vec<ScenarioTarget>,
    /// Weapon systems involved
    pub weapon_systems: Vec<String>,
    /// Scenario objectives
    pub objectives: Vec<ScenarioObjective>,
    /// Current scenario state
    pub state: ScenarioState,
}

/// Target in a scenario
#[derive(Debug, Clone)]
pub struct ScenarioTarget {
    /// Target identifier
    pub id: String,
    /// Base target information
    pub target: Target,
    /// Target behavior pattern
    pub behavior: TargetBehavior,
    /// Target spawn time
    pub spawn_time: f64,
    /// Target lifetime (None = indefinite)
    pub lifetime: Option<f64>,
    /// Target priority
    pub priority: u32,
}

/// Target behavior patterns
#[derive(Debug, Clone)]
pub enum TargetBehavior {
    /// Stationary target
    Stationary,
    /// Linear movement
    Linear {
        /// Velocity vector (x, y, z) in m/s
        velocity: (f64, f64, f64),
    },
    /// Circular movement
    Circular {
        /// Center of circle
        center: (f64, f64, f64),
        /// Radius in meters
        radius: f64,
        /// Angular velocity in rad/s
        angular_velocity: f64,
    },
    /// Random walk
    RandomWalk {
        /// Maximum speed in m/s
        max_speed: f64,
        /// Direction change interval in seconds
        change_interval: f64,
    },
    /// Evasive maneuvers
    Evasive {
        /// Base speed in m/s
        base_speed: f64,
        /// Evasion trigger distance in meters
        trigger_distance: f64,
    },
}

/// Scenario objectives
#[derive(Debug, Clone)]
pub enum ScenarioObjective {
    /// Eliminate specific targets
    EliminateTargets {
        /// Target IDs to eliminate
        target_ids: Vec<String>,
    },
    /// Achieve minimum hit rate
    AchieveHitRate {
        /// Required hit rate (0.0 to 1.0)
        required_rate: f64,
    },
    /// Survive for duration
    Survive {
        /// Duration to survive in seconds
        duration: f64,
    },
    /// Minimize ammunition expenditure
    MinimizeAmmo {
        /// Maximum rounds allowed
        max_rounds: u32,
    },
    /// Protect friendly targets
    ProtectFriendlies {
        /// Friendly target IDs
        friendly_ids: Vec<String>,
    },
}

/// Current state of a scenario
#[derive(Debug, Clone)]
pub struct ScenarioState {
    /// Current time in the scenario
    pub current_time: f64,
    /// Active targets
    pub active_targets: HashMap<String, ScenarioTarget>,
    /// Eliminated targets
    pub eliminated_targets: Vec<String>,
    /// Objective completion status
    pub objectives_completed: Vec<bool>,
    /// Scenario completion status
    pub completed: bool,
    /// Success status
    pub success: bool,
}

impl Scenario {
    /// Create a new scenario
    pub fn new(name: String, description: String) -> Self {
        Self {
            name,
            description,
            start_time: 0.0,
            duration: 300.0, // 5 minutes default
            targets: Vec::new(),
            weapon_systems: Vec::new(),
            objectives: Vec::new(),
            state: ScenarioState::new(),
        }
    }

    /// Add a target to the scenario
    pub fn add_target(&mut self, target: ScenarioTarget) {
        self.targets.push(target);
    }

    /// Add an objective to the scenario
    pub fn add_objective(&mut self, objective: ScenarioObjective) {
        self.objectives.push(objective);
        self.state.objectives_completed.push(false);
    }

    /// Check if the scenario is active at a given time
    pub fn is_active(&self, current_time: f64) -> bool {
        current_time >= self.start_time && 
        current_time <= self.start_time + self.duration &&
        !self.state.completed
    }

    /// Step the scenario forward in time
    pub fn step(&mut self, current_time: f64, time_step: f64, environment: &EnvironmentalConditions) -> Result<ScenarioStepResults, String> {
        self.state.current_time = current_time;
        
        // Update target positions and states
        self.update_targets(time_step);
        
        // Spawn new targets if needed
        self.spawn_targets(current_time);
        
        // Remove expired targets
        self.remove_expired_targets(current_time);
        
        // Check objectives
        self.check_objectives();
        
        // Generate step results
        let step_results = ScenarioStepResults {
            engagements: Vec::new(), // Would be populated by weapon systems
            weapon_condition: 1.0,   // Placeholder
            accuracy: 0.8,           // Placeholder
            rounds_fired: 0,         // Placeholder
        };
        
        Ok(step_results)
    }

    /// Update target positions based on their behavior
    fn update_targets(&mut self, time_step: f64) {
        for target in self.state.active_targets.values_mut() {
            match &target.behavior {
                TargetBehavior::Stationary => {
                    // No movement
                }
                TargetBehavior::Linear { velocity } => {
                    target.target.position.0 += velocity.0 * time_step;
                    target.target.position.1 += velocity.1 * time_step;
                    target.target.position.2 += velocity.2 * time_step;
                    target.target.velocity = *velocity;
                }
                TargetBehavior::Circular { center, radius, angular_velocity } => {
                    let angle = self.state.current_time * angular_velocity;
                    target.target.position.0 = center.0 + radius * angle.cos();
                    target.target.position.1 = center.1 + radius * angle.sin();
                    target.target.position.2 = center.2;
                    
                    // Calculate velocity for circular motion
                    let vel_magnitude = radius * angular_velocity;
                    target.target.velocity.0 = -vel_magnitude * angle.sin();
                    target.target.velocity.1 = vel_magnitude * angle.cos();
                    target.target.velocity.2 = 0.0;
                }
                TargetBehavior::RandomWalk { max_speed, change_interval } => {
                    // Simplified random walk - would use proper RNG in real implementation
                    if (self.state.current_time % change_interval) < time_step {
                        // Change direction
                        let angle = (self.state.current_time * 1.234567) % (2.0 * std::f64::consts::PI);
                        let speed = max_speed * 0.5; // Use half max speed
                        target.target.velocity.0 = speed * angle.cos();
                        target.target.velocity.1 = speed * angle.sin();
                    }
                    
                    target.target.position.0 += target.target.velocity.0 * time_step;
                    target.target.position.1 += target.target.velocity.1 * time_step;
                }
                TargetBehavior::Evasive { base_speed, trigger_distance } => {
                    // Simplified evasive behavior
                    // In real implementation, would check distance to threats
                    let speed = base_speed * 1.5; // Increase speed when evading
                    let angle = self.state.current_time * 2.0; // Zigzag pattern
                    target.target.velocity.0 = speed * angle.cos();
                    target.target.velocity.1 = speed * angle.sin();
                    
                    target.target.position.0 += target.target.velocity.0 * time_step;
                    target.target.position.1 += target.target.velocity.1 * time_step;
                }
            }
        }
    }

    /// Spawn new targets that should appear at the current time
    fn spawn_targets(&mut self, current_time: f64) {
        for target in &self.targets {
            if current_time >= target.spawn_time && 
               !self.state.active_targets.contains_key(&target.id) &&
               !self.state.eliminated_targets.contains(&target.id) {
                self.state.active_targets.insert(target.id.clone(), target.clone());
            }
        }
    }

    /// Remove targets that have exceeded their lifetime
    fn remove_expired_targets(&mut self, current_time: f64) {
        let mut to_remove = Vec::new();
        
        for (id, target) in &self.state.active_targets {
            if let Some(lifetime) = target.lifetime {
                if current_time >= target.spawn_time + lifetime {
                    to_remove.push(id.clone());
                }
            }
        }
        
        for id in to_remove {
            self.state.active_targets.remove(&id);
        }
    }

    /// Check if objectives have been completed
    fn check_objectives(&mut self) {
        for (i, objective) in self.objectives.iter().enumerate() {
            if !self.state.objectives_completed[i] {
                let completed = match objective {
                    ScenarioObjective::EliminateTargets { target_ids } => {
                        target_ids.iter().all(|id| self.state.eliminated_targets.contains(id))
                    }
                    ScenarioObjective::AchieveHitRate { required_rate } => {
                        // Would check actual hit rate from weapon systems
                        false // Placeholder
                    }
                    ScenarioObjective::Survive { duration } => {
                        self.state.current_time >= *duration
                    }
                    ScenarioObjective::MinimizeAmmo { max_rounds } => {
                        // Would check actual ammunition expenditure
                        false // Placeholder
                    }
                    ScenarioObjective::ProtectFriendlies { friendly_ids } => {
                        // Would check if friendlies are still active
                        true // Placeholder
                    }
                };
                
                self.state.objectives_completed[i] = completed;
            }
        }
        
        // Check if scenario is complete
        let all_objectives_complete = self.state.objectives_completed.iter().all(|&completed| completed);
        let time_expired = self.state.current_time >= self.duration;
        
        if all_objectives_complete || time_expired {
            self.state.completed = true;
            self.state.success = all_objectives_complete;
        }
    }

    /// Mark a target as eliminated
    pub fn eliminate_target(&mut self, target_id: &str) {
        if self.state.active_targets.remove(target_id).is_some() {
            self.state.eliminated_targets.push(target_id.to_string());
        }
    }

    /// Get all active targets
    pub fn get_active_targets(&self) -> Vec<&ScenarioTarget> {
        self.state.active_targets.values().collect()
    }

    /// Get scenario completion status
    pub fn is_completed(&self) -> bool {
        self.state.completed
    }

    /// Get scenario success status
    pub fn is_successful(&self) -> bool {
        self.state.success
    }
}

impl ScenarioState {
    /// Create a new scenario state
    pub fn new() -> Self {
        Self {
            current_time: 0.0,
            active_targets: HashMap::new(),
            eliminated_targets: Vec::new(),
            objectives_completed: Vec::new(),
            completed: false,
            success: false,
        }
    }
}

/// Results from a single scenario step
#[derive(Debug, Clone)]
pub struct ScenarioStepResults {
    /// Engagements that occurred in this step
    pub engagements: Vec<EngagementResult>,
    /// Current weapon condition
    pub weapon_condition: f64,
    /// Current accuracy
    pub accuracy: f64,
    /// Rounds fired in this step
    pub rounds_fired: u32,
}

/// Predefined scenario templates
pub struct ScenarioTemplates;

impl ScenarioTemplates {
    /// Create a basic target practice scenario
    pub fn target_practice() -> Scenario {
        let mut scenario = Scenario::new(
            "Target Practice".to_string(),
            "Basic stationary target engagement".to_string(),
        );
        
        // Add stationary targets at various ranges
        for i in 0..5 {
            let range = 100.0 + (i as f64 * 100.0);
            let target = ScenarioTarget {
                id: format!("target_{}", i),
                target: Target {
                    position: (range, 0.0, 0.0),
                    velocity: (0.0, 0.0, 0.0),
                    size_m2: 1.0,
                    mobility: 0.0,
                    target_type: "Stationary".to_string(),
                },
                behavior: TargetBehavior::Stationary,
                spawn_time: 0.0,
                lifetime: None,
                priority: 1,
            };
            scenario.add_target(target);
        }
        
        scenario.add_objective(ScenarioObjective::AchieveHitRate { required_rate: 0.8 });
        scenario
    }

    /// Create a moving target scenario
    pub fn moving_targets() -> Scenario {
        let mut scenario = Scenario::new(
            "Moving Targets".to_string(),
            "Engagement of moving targets".to_string(),
        );
        
        // Add moving targets
        for i in 0..3 {
            let target = ScenarioTarget {
                id: format!("mover_{}", i),
                target: Target {
                    position: (200.0, -50.0 + (i as f64 * 50.0), 0.0),
                    velocity: (0.0, 0.0, 0.0), // Will be set by behavior
                    size_m2: 1.5,
                    mobility: 0.8,
                    target_type: "Moving".to_string(),
                },
                behavior: TargetBehavior::Linear {
                    velocity: (10.0, 5.0 - (i as f64 * 5.0), 0.0),
                },
                spawn_time: i as f64 * 30.0,
                lifetime: Some(120.0),
                priority: 2,
            };
            scenario.add_target(target);
        }
        
        scenario.add_objective(ScenarioObjective::EliminateTargets {
            target_ids: vec!["mover_0".to_string(), "mover_1".to_string(), "mover_2".to_string()],
        });
        
        scenario
    }
}
