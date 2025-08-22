//! Statistical models for weapon performance and characteristics

/// Describes the accuracy of a weapon
#[derive(Debug, Clone, Copy)]
pub struct Accuracy {
    /// Accuracy rating between 0.0 (completely inaccurate) and 1.0 (perfect)
    pub value: f64,
    /// Circular Error Probable (CEP) in meters at 100m
    pub cep_at_100m: f64,
    /// Maximum effective range in meters
    pub effective_range_m: f64,
    /// Angular deviation in minutes of angle (MOA)
    pub moa: f64,
    /// Probability of hit on point target at effective range
    pub point_target_ph: f64,
    /// Probability of hit on area target at effective range
    pub area_target_ph: f64,
}

impl Accuracy {
    /// Create a new Accuracy with minimal required parameters
    pub fn new(cep_at_100m: f64, effective_range_m: f64) -> Self {
        // Calculate MOA from CEP at 100m
        // 1 MOA is about 1.047 inches at 100 yards, or about 29.1mm at 100m
        let moa = cep_at_100m * 1000.0 / 29.1;

        // Calculate accuracy value (inverse of MOA, normalized)
        // Lower MOA is better, so we invert it and normalize
        let value = (1.0 / (moa + 1.0)).min(1.0);

        // Estimate probability of hit based on CEP
        // This is a simplified model
        let point_target_ph = (1.0 - (cep_at_100m / 0.5)).max(0.0);
        let area_target_ph = (1.0 - (cep_at_100m / 2.0)).max(0.1);

        Self {
            value,
            cep_at_100m,
            effective_range_m,
            moa,
            point_target_ph,
            area_target_ph,
        }
    }

    /// Calculate CEP at a specific distance
    pub fn cep_at_distance(&self, distance_m: f64) -> f64 {
        // CEP generally increases linearly with distance
        // This is a simplification, in reality it's more complex
        self.cep_at_100m * (distance_m / 100.0)
    }

    /// Calculate probability of hit for a target of given size at a given distance
    pub fn calculate_hit_probability(&self, target_size_m: f64, distance_m: f64) -> f64 {
        let cep = self.cep_at_distance(distance_m);

        // Simple probability model:
        // If target is much larger than CEP, high probability
        // If target is much smaller than CEP, low probability
        // This is a simplified Gaussian approximation
        let ratio = target_size_m / (2.0 * cep);
        let probability = (1.0 - (-2.0 * ratio * ratio).exp()).min(1.0);

        // Decrease probability for distances beyond effective range
        if distance_m > self.effective_range_m {
            let range_factor = (self.effective_range_m / distance_m).powi(2);
            return probability * range_factor;
        }

        probability
    }
}

/// Describes the reliability of a weapon
#[derive(Debug, Clone, Copy)]
pub struct Reliability {
    /// Reliability rating between 0.0 (completely unreliable) and 1.0 (perfect)
    pub value: f64,
    /// Mean rounds between failures (MRBF)
    pub mrbf: f64,
    /// Probability of jam per round
    pub jam_probability: f64,
    /// Probability of misfire per round
    pub misfire_probability: f64,
    /// Probability of catastrophic failure per 10,000 rounds
    pub catastrophic_failure_probability: f64,
    /// Environmental tolerance factor (0.0 to 1.0)
    pub environmental_tolerance: f64,
}

impl Reliability {
    /// Create a new Reliability with minimal required parameters
    pub fn new(mrbf: f64, environmental_tolerance: f64) -> Self {
        // Calculate jam probability (inverse of MRBF)
        let jam_probability = 1.0 / mrbf;

        // Misfire probability is typically lower than jam probability
        let misfire_probability = jam_probability * 0.5;

        // Catastrophic failures are very rare
        let catastrophic_failure_probability = jam_probability * 0.01;

        // Calculate reliability value
        // Based on MRBF and environmental tolerance
        let base_reliability = 1.0 - (1.0 / mrbf.sqrt());
        let value = (base_reliability * environmental_tolerance).min(1.0);

        Self {
            value,
            mrbf,
            jam_probability,
            misfire_probability,
            catastrophic_failure_probability,
            environmental_tolerance,
        }
    }

    /// Calculate probability of functioning correctly for a given number of rounds
    pub fn probability_of_functioning(&self, rounds: f64) -> f64 {
        // Probability of no failures
        (1.0 - self.jam_probability).powf(rounds)
    }

    /// Calculate expected number of failures for a given number of rounds
    pub fn expected_failures(&self, rounds: f64) -> f64 {
        rounds / self.mrbf
    }

    /// Calculate reliability in specific environment
    pub fn in_environment(&self, environment_factor: f64) -> f64 {
        // Environment factor 0.0 (worst) to 1.0 (best/normal)
        let adjusted_tolerance = self.environmental_tolerance * environment_factor;
        self.value * adjusted_tolerance
    }
}

/// Describes the effectiveness of a weapon
#[derive(Debug, Clone, Copy)]
pub struct Effectiveness {
    /// Effectiveness rating between 0.0 (completely ineffective) and 1.0 (perfect)
    pub value: f64,
    /// Lethality against personnel (0.0 to 1.0)
    pub personnel_lethality: f64,
    /// Lethality against light vehicles (0.0 to 1.0)
    pub light_vehicle_lethality: f64,
    /// Lethality against armor (0.0 to 1.0)
    pub armor_lethality: f64,
    /// Area effect radius in meters (0.0 for point weapons)
    pub area_effect_radius_m: f64,
    /// Psychological effect factor (0.0 to 1.0)
    pub psychological_factor: f64,
}

impl Effectiveness {
    /// Create a new Effectiveness with minimal required parameters
    pub fn new(personnel_lethality: f64, light_vehicle_lethality: f64, armor_lethality: f64, area_effect_radius_m: f64) -> Self {
        // Calculate overall effectiveness based on weighted factors
        let value = 0.4 * personnel_lethality +
                    0.3 * light_vehicle_lethality +
                    0.2 * armor_lethality +
                    0.1 * (area_effect_radius_m / 100.0).min(1.0);

        // Psychological factor correlates with area effect and lethality
        let psychological_factor = (0.7 * personnel_lethality + 0.3 * (area_effect_radius_m / 50.0)).min(1.0);

        Self {
            value,
            personnel_lethality,
            light_vehicle_lethality,
            armor_lethality,
            area_effect_radius_m,
            psychological_factor,
        }
    }

    /// Calculate effectiveness against a specific target type
    pub fn against_target(&self, target_type: &str) -> f64 {
        match target_type {
            "personnel" => self.personnel_lethality,
            "light_vehicle" => self.light_vehicle_lethality,
            "armor" => self.armor_lethality,
            "building" => (self.light_vehicle_lethality * 0.7).max(self.area_effect_radius_m / 30.0),
            "aircraft" => self.light_vehicle_lethality * 0.5,
            "bunker" => (self.armor_lethality * 0.5).max(self.area_effect_radius_m / 50.0),
            _ => self.value * 0.5, // Default for unknown targets
        }
    }

    /// Calculate casualties in a given area with given personnel density
    pub fn calculate_casualties(&self, personnel_count: u32, area_size_m2: f64) -> u32 {
        if self.area_effect_radius_m <= 0.0 || area_size_m2 <= 0.0 {
            return 0;
        }

        // Calculate affected area fraction
        let weapon_area = std::f64::consts::PI * self.area_effect_radius_m.powi(2);
        let area_fraction = (weapon_area / area_size_m2).min(1.0);

        // Calculate expected casualties
        let affected_personnel = (personnel_count as f64 * area_fraction).round() as u32;
        let casualties = (affected_personnel as f64 * self.personnel_lethality).round() as u32;

        casualties
    }
}

/// Comprehensive weapon performance statistics
#[derive(Debug, Clone)]
pub struct WeaponPerformance {
    /// Accuracy statistics
    pub accuracy: Accuracy,
    /// Reliability statistics
    pub reliability: Reliability,
    /// Effectiveness statistics
    pub effectiveness: Effectiveness,
    /// Rate of fire in rounds per minute
    pub rate_of_fire_rpm: f64,
    /// Handling rating (0.0 to 1.0)
    pub handling: f64,
    /// Mobility rating (0.0 to 1.0)
    pub mobility: f64,
    /// Time to engage target in seconds
    pub time_to_engage_sec: f64,
    /// Effective range in meters
    pub effective_range_m: f64,
    /// Maximum range in meters
    pub maximum_range_m: f64,
    /// Current condition (0.0 to 1.0)
    pub condition: f64,
}

impl WeaponPerformance {
    /// Calculate overall performance score (0.0 to 100.0)
    pub fn overall_score(&self) -> f64 {
        // Weighted average of all factors
        let score = 25.0 * self.accuracy.value +
                    20.0 * self.reliability.value +
                    20.0 * self.effectiveness.value +
                    10.0 * (self.rate_of_fire_rpm / 1000.0).min(1.0) +
                    10.0 * self.handling +
                    5.0 * self.mobility +
                    5.0 * (1.0 - (self.time_to_engage_sec / 10.0).min(1.0)) +
                    5.0 * self.condition;

        score
    }

    /// Calculate effectiveness at a specific distance
    pub fn effectiveness_at_distance(&self, distance_m: f64) -> f64 {
        if distance_m > self.maximum_range_m {
            return 0.0;
        }

        if distance_m > self.effective_range_m {
            // Effectiveness drops rapidly beyond effective range
            let range_factor = (self.effective_range_m / distance_m).powi(2);
            return self.effectiveness.value * range_factor;
        }

        // Within effective range, calculate based on accuracy at distance
        let accuracy_factor = self.accuracy.calculate_hit_probability(1.0, distance_m);
        self.effectiveness.value * accuracy_factor
    }

    /// Calculate expected rounds needed to neutralize a target
    pub fn expected_rounds_to_neutralize(&self, target_type: &str, distance_m: f64) -> f64 {
        let hit_probability = self.accuracy.calculate_hit_probability(1.0, distance_m);
        let target_effectiveness = self.effectiveness.against_target(target_type);

        if hit_probability <= 0.0 || target_effectiveness <= 0.0 {
            return f64::INFINITY;
        }

        // Calculate expected rounds
        1.0 / (hit_probability * target_effectiveness)
    }

    /// Calculate expected time to neutralize a target in seconds
    pub fn expected_time_to_neutralize_sec(&self, target_type: &str, distance_m: f64) -> f64 {
        let rounds = self.expected_rounds_to_neutralize(target_type, distance_m);

        if rounds.is_infinite() {
            return f64::INFINITY;
        }

        // Time to engage plus time to fire required rounds
        let rounds_per_second = self.rate_of_fire_rpm / 60.0;
        self.time_to_engage_sec + (rounds / rounds_per_second)
    }

    /// Update condition based on rounds fired and maintenance
    pub fn update_condition(&mut self, rounds_fired: u32, maintenance_quality: f64) {
        // Condition degrades with rounds fired
        let degradation = (rounds_fired as f64) / 10000.0;

        // Maintenance improves condition
        let improvement = maintenance_quality * 0.5;

        // Update condition
        self.condition = (self.condition - degradation + improvement).max(0.0).min(1.0);

        // Update reliability based on new condition
        // Reliability degrades as condition worsens
        self.reliability.value = self.reliability.value * (0.5 + 0.5 * self.condition);

        // Accuracy also degrades with condition
        self.accuracy.value = self.accuracy.value * (0.7 + 0.3 * self.condition);
    }
}

/// Historical performance data for a weapon
#[derive(Debug, Clone)]
pub struct PerformanceHistory {
    /// Number of rounds fired
    pub rounds_fired: u32,
    /// Number of successful hits
    pub hits: u32,
    /// Number of jams or malfunctions
    pub malfunctions: u32,
    /// Number of maintenance sessions
    pub maintenance_sessions: u32,
    /// Total operating hours
    pub operating_hours: f64,
    /// Hit ratio (hits / rounds fired)
    pub hit_ratio: f64,
    /// Malfunction rate (malfunctions / rounds fired)
    pub malfunction_rate: f64,
    /// Number of deployments
    pub deployments: u32,
    /// Targets neutralized by type
    pub targets_neutralized: std::collections::HashMap<String, u32>,
}

impl PerformanceHistory {
    /// Create a new empty performance history
    pub fn new() -> Self {
        Self {
            rounds_fired: 0,
            hits: 0,
            malfunctions: 0,
            maintenance_sessions: 0,
            operating_hours: 0.0,
            hit_ratio: 0.0,
            malfunction_rate: 0.0,
            deployments: 0,
            targets_neutralized: std::collections::HashMap::new(),
        }
    }

    /// Record rounds fired and hits
    pub fn record_firing(&mut self, rounds: u32, hits: u32) {
        self.rounds_fired += rounds;
        self.hits += hits;

        if self.rounds_fired > 0 {
            self.hit_ratio = self.hits as f64 / self.rounds_fired as f64;
        }
    }

    /// Record a malfunction
    pub fn record_malfunction(&mut self) {
        self.malfunctions += 1;

        if self.rounds_fired > 0 {
            self.malfunction_rate = self.malfunctions as f64 / self.rounds_fired as f64;
        }
    }

    /// Record a maintenance session
    pub fn record_maintenance(&mut self) {
        self.maintenance_sessions += 1;
    }

    /// Record operating time
    pub fn record_operation(&mut self, hours: f64) {
        self.operating_hours += hours;
    }

    /// Record a deployment
    pub fn record_deployment(&mut self) {
        self.deployments += 1;
    }

    /// Record a neutralized target
    pub fn record_target_neutralized(&mut self, target_type: &str) {
        let count = self.targets_neutralized.entry(target_type.to_string()).or_insert(0);
        *count += 1;
    }

    /// Calculate rounds fired per malfunction
    pub fn rounds_per_malfunction(&self) -> f64 {
        if self.malfunctions == 0 {
            return f64::INFINITY;
        }

        self.rounds_fired as f64 / self.malfunctions as f64
    }

    /// Calculate maintenance frequency
    pub fn maintenance_frequency(&self) -> f64 {
        if self.maintenance_sessions == 0 {
            return 0.0;
        }

        self.rounds_fired as f64 / self.maintenance_sessions as f64
    }

    /// Get total targets neutralized
    pub fn total_targets_neutralized(&self) -> u32 {
        self.targets_neutralized.values().sum()
    }
}
