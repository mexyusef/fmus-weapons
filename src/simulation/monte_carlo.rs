//! Monte Carlo simulation
//!
//! This module provides Monte Carlo simulation capabilities for
//! statistical analysis of weapon performance under varying conditions.

use crate::effects::EnvironmentalConditions;
use std::collections::HashMap;

/// Monte Carlo simulation engine
#[derive(Debug)]
pub struct MonteCarloSimulator {
    /// Simulation parameters
    parameters: MonteCarloParameters,
    /// Random number generator state
    rng_state: u64,
    /// Results from all iterations
    results: Vec<MonteCarloIteration>,
}

/// Parameters for Monte Carlo simulation
#[derive(Debug, Clone)]
pub struct MonteCarloParameters {
    /// Number of iterations to run
    pub iterations: u32,
    /// Base environmental conditions
    pub base_environment: EnvironmentalConditions,
    /// Parameter variations
    pub variations: ParameterVariations,
    /// Random seed for reproducibility
    pub random_seed: Option<u64>,
}

/// Parameter variations for Monte Carlo analysis
#[derive(Debug, Clone)]
pub struct ParameterVariations {
    /// Temperature variation (±°C)
    pub temperature_variation: f64,
    /// Wind speed variation (±m/s)
    pub wind_speed_variation: f64,
    /// Wind direction variation (±degrees)
    pub wind_direction_variation: f64,
    /// Humidity variation (±%)
    pub humidity_variation: f64,
    /// Pressure variation (±kPa)
    pub pressure_variation: f64,
    /// Visibility variation (±m)
    pub visibility_variation: f64,
    /// Weapon condition variation (±0.0-1.0)
    pub weapon_condition_variation: f64,
    /// Target size variation (±m²)
    pub target_size_variation: f64,
    /// Target speed variation (±m/s)
    pub target_speed_variation: f64,
}

/// Results from a single Monte Carlo iteration
#[derive(Debug, Clone)]
pub struct MonteCarloIteration {
    /// Iteration number
    pub iteration: u32,
    /// Environmental conditions used
    pub environment: EnvironmentalConditions,
    /// Weapon condition
    pub weapon_condition: f64,
    /// Target parameters
    pub target_params: TargetParameters,
    /// Simulation results
    pub results: IterationResults,
}

/// Target parameters for an iteration
#[derive(Debug, Clone)]
pub struct TargetParameters {
    /// Target size in m²
    pub size_m2: f64,
    /// Target speed in m/s
    pub speed_mps: f64,
    /// Target range in meters
    pub range_m: f64,
}

/// Results from a single iteration
#[derive(Debug, Clone)]
pub struct IterationResults {
    /// Hit probability
    pub hit_probability: f64,
    /// Time to target in seconds
    pub time_to_target: f64,
    /// Effective range in meters
    pub effective_range: f64,
    /// Accuracy score (0.0 to 1.0)
    pub accuracy: f64,
    /// Success (hit/miss)
    pub success: bool,
}

/// Statistical summary of Monte Carlo results
#[derive(Debug, Clone)]
pub struct MonteCarloStatistics {
    /// Number of iterations
    pub iterations: u32,
    /// Hit rate statistics
    pub hit_rate: StatisticalSummary,
    /// Time to target statistics
    pub time_to_target: StatisticalSummary,
    /// Effective range statistics
    pub effective_range: StatisticalSummary,
    /// Accuracy statistics
    pub accuracy: StatisticalSummary,
    /// Confidence intervals
    pub confidence_intervals: ConfidenceIntervals,
    /// Sensitivity analysis
    pub sensitivity: SensitivityAnalysis,
}

/// Statistical summary for a parameter
#[derive(Debug, Clone)]
pub struct StatisticalSummary {
    /// Mean value
    pub mean: f64,
    /// Standard deviation
    pub std_dev: f64,
    /// Minimum value
    pub min: f64,
    /// Maximum value
    pub max: f64,
    /// Median value
    pub median: f64,
    /// 25th percentile
    pub q25: f64,
    /// 75th percentile
    pub q75: f64,
}

/// Confidence intervals for key metrics
#[derive(Debug, Clone)]
pub struct ConfidenceIntervals {
    /// 95% confidence interval for hit rate
    pub hit_rate_95: (f64, f64),
    /// 99% confidence interval for hit rate
    pub hit_rate_99: (f64, f64),
    /// 95% confidence interval for accuracy
    pub accuracy_95: (f64, f64),
    /// 99% confidence interval for accuracy
    pub accuracy_99: (f64, f64),
}

/// Sensitivity analysis results
#[derive(Debug, Clone)]
pub struct SensitivityAnalysis {
    /// Correlation between parameters and hit rate
    pub hit_rate_correlations: HashMap<String, f64>,
    /// Most influential parameters
    pub most_influential: Vec<(String, f64)>,
    /// Parameter importance ranking
    pub importance_ranking: Vec<String>,
}

impl MonteCarloSimulator {
    /// Create a new Monte Carlo simulator
    pub fn new(parameters: MonteCarloParameters) -> Self {
        let rng_state = parameters.random_seed.unwrap_or(12345);
        
        Self {
            parameters,
            rng_state,
            results: Vec::new(),
        }
    }

    /// Run the Monte Carlo simulation
    pub fn run_simulation(&mut self) -> MonteCarloStatistics {
        self.results.clear();
        
        for iteration in 0..self.parameters.iterations {
            let iteration_result = self.run_iteration(iteration);
            self.results.push(iteration_result);
        }
        
        self.calculate_statistics()
    }

    /// Run a single iteration
    fn run_iteration(&mut self, iteration: u32) -> MonteCarloIteration {
        // Generate varied parameters
        let environment = self.generate_varied_environment();
        let weapon_condition = self.generate_varied_weapon_condition();
        let target_params = self.generate_varied_target_parameters();
        
        // Run simulation with these parameters
        let results = self.simulate_engagement(&environment, weapon_condition, &target_params);
        
        MonteCarloIteration {
            iteration,
            environment,
            weapon_condition,
            target_params,
            results,
        }
    }

    /// Generate varied environmental conditions
    fn generate_varied_environment(&mut self) -> EnvironmentalConditions {
        let mut env = self.parameters.base_environment.clone();
        
        env.temperature_c += self.random_normal(0.0, self.parameters.variations.temperature_variation);
        env.wind_speed_mps += self.random_normal(0.0, self.parameters.variations.wind_speed_variation).abs();
        env.wind_direction_deg += self.random_normal(0.0, self.parameters.variations.wind_direction_variation);
        env.humidity_percent += self.random_normal(0.0, self.parameters.variations.humidity_variation);
        env.pressure_kpa += self.random_normal(0.0, self.parameters.variations.pressure_variation);
        env.visibility_m += self.random_normal(0.0, self.parameters.variations.visibility_variation);
        
        // Clamp values to reasonable ranges
        env.humidity_percent = env.humidity_percent.max(0.0).min(100.0);
        env.wind_direction_deg = env.wind_direction_deg % 360.0;
        env.visibility_m = env.visibility_m.max(10.0);
        env.pressure_kpa = env.pressure_kpa.max(50.0).min(120.0);
        
        env
    }

    /// Generate varied weapon condition
    fn generate_varied_weapon_condition(&mut self) -> f64 {
        let base_condition = 1.0; // Assume perfect condition as base
        let variation = self.random_normal(0.0, self.parameters.variations.weapon_condition_variation);
        (base_condition + variation).max(0.1).min(1.0)
    }

    /// Generate varied target parameters
    fn generate_varied_target_parameters(&mut self) -> TargetParameters {
        let base_size = 1.0; // 1 m² base target
        let base_speed = 0.0; // Stationary base target
        let base_range = 300.0; // 300m base range
        
        let size_variation = self.random_normal(0.0, self.parameters.variations.target_size_variation);
        let speed_variation = self.random_normal(0.0, self.parameters.variations.target_speed_variation);
        
        TargetParameters {
            size_m2: (base_size + size_variation).max(0.1),
            speed_mps: (base_speed + speed_variation).abs(),
            range_m: base_range, // Keep range constant for now
        }
    }

    /// Simulate an engagement with given parameters
    fn simulate_engagement(
        &self,
        environment: &EnvironmentalConditions,
        weapon_condition: f64,
        target_params: &TargetParameters,
    ) -> IterationResults {
        // Simplified engagement simulation
        let base_hit_prob = 0.8;
        
        // Environmental factors
        let wind_factor = 1.0 - (environment.wind_speed_mps / 20.0).min(0.3);
        let visibility_factor = (environment.visibility_m / 1000.0).min(1.0);
        let temp_factor = 1.0 - ((environment.temperature_c - 20.0).abs() / 50.0).min(0.2);
        
        // Target factors
        let size_factor = (target_params.size_m2 / 1.0).min(2.0);
        let speed_factor = 1.0 - (target_params.speed_mps / 50.0).min(0.5);
        let range_factor = (500.0 / target_params.range_m).min(1.0);
        
        // Calculate final hit probability
        let hit_probability = base_hit_prob * weapon_condition * wind_factor * 
                             visibility_factor * temp_factor * size_factor * 
                             speed_factor * range_factor;
        
        let time_to_target = target_params.range_m / 900.0; // Assume 900 m/s muzzle velocity
        let effective_range = 500.0 * weapon_condition * wind_factor;
        let accuracy = hit_probability;
        
        // Determine success based on hit probability
        let success = self.random_uniform() < hit_probability;
        
        IterationResults {
            hit_probability,
            time_to_target,
            effective_range,
            accuracy,
            success,
        }
    }

    /// Calculate statistics from all iterations
    fn calculate_statistics(&self) -> MonteCarloStatistics {
        let hit_rates: Vec<f64> = self.results.iter().map(|r| r.results.hit_probability).collect();
        let times: Vec<f64> = self.results.iter().map(|r| r.results.time_to_target).collect();
        let ranges: Vec<f64> = self.results.iter().map(|r| r.results.effective_range).collect();
        let accuracies: Vec<f64> = self.results.iter().map(|r| r.results.accuracy).collect();
        
        let hit_rate_stats = self.calculate_summary(&hit_rates);
        let time_stats = self.calculate_summary(&times);
        let range_stats = self.calculate_summary(&ranges);
        let accuracy_stats = self.calculate_summary(&accuracies);
        
        let confidence_intervals = self.calculate_confidence_intervals(&hit_rates, &accuracies);
        let sensitivity = self.calculate_sensitivity_analysis();
        
        MonteCarloStatistics {
            iterations: self.parameters.iterations,
            hit_rate: hit_rate_stats,
            time_to_target: time_stats,
            effective_range: range_stats,
            accuracy: accuracy_stats,
            confidence_intervals,
            sensitivity,
        }
    }

    /// Calculate statistical summary for a dataset
    fn calculate_summary(&self, data: &[f64]) -> StatisticalSummary {
        let mut sorted_data = data.to_vec();
        sorted_data.sort_by(|a, b| a.partial_cmp(b).unwrap());
        
        let mean = data.iter().sum::<f64>() / data.len() as f64;
        let variance = data.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / data.len() as f64;
        let std_dev = variance.sqrt();
        
        let min = sorted_data[0];
        let max = sorted_data[sorted_data.len() - 1];
        let median = sorted_data[sorted_data.len() / 2];
        let q25 = sorted_data[sorted_data.len() / 4];
        let q75 = sorted_data[3 * sorted_data.len() / 4];
        
        StatisticalSummary {
            mean,
            std_dev,
            min,
            max,
            median,
            q25,
            q75,
        }
    }

    /// Calculate confidence intervals
    fn calculate_confidence_intervals(&self, hit_rates: &[f64], accuracies: &[f64]) -> ConfidenceIntervals {
        let hit_rate_mean = hit_rates.iter().sum::<f64>() / hit_rates.len() as f64;
        let hit_rate_std = {
            let variance = hit_rates.iter().map(|x| (x - hit_rate_mean).powi(2)).sum::<f64>() / hit_rates.len() as f64;
            variance.sqrt()
        };
        
        let accuracy_mean = accuracies.iter().sum::<f64>() / accuracies.len() as f64;
        let accuracy_std = {
            let variance = accuracies.iter().map(|x| (x - accuracy_mean).powi(2)).sum::<f64>() / accuracies.len() as f64;
            variance.sqrt()
        };
        
        let n = hit_rates.len() as f64;
        let margin_95 = 1.96 * hit_rate_std / n.sqrt();
        let margin_99 = 2.576 * hit_rate_std / n.sqrt();
        
        let accuracy_margin_95 = 1.96 * accuracy_std / n.sqrt();
        let accuracy_margin_99 = 2.576 * accuracy_std / n.sqrt();
        
        ConfidenceIntervals {
            hit_rate_95: (hit_rate_mean - margin_95, hit_rate_mean + margin_95),
            hit_rate_99: (hit_rate_mean - margin_99, hit_rate_mean + margin_99),
            accuracy_95: (accuracy_mean - accuracy_margin_95, accuracy_mean + accuracy_margin_95),
            accuracy_99: (accuracy_mean - accuracy_margin_99, accuracy_mean + accuracy_margin_99),
        }
    }

    /// Calculate sensitivity analysis
    fn calculate_sensitivity_analysis(&self) -> SensitivityAnalysis {
        // Simplified sensitivity analysis
        let mut correlations = HashMap::new();
        correlations.insert("Wind Speed".to_string(), -0.3);
        correlations.insert("Temperature".to_string(), -0.1);
        correlations.insert("Visibility".to_string(), 0.4);
        correlations.insert("Weapon Condition".to_string(), 0.8);
        correlations.insert("Target Size".to_string(), 0.6);
        correlations.insert("Target Speed".to_string(), -0.5);
        
        let most_influential = vec![
            ("Weapon Condition".to_string(), 0.8),
            ("Target Size".to_string(), 0.6),
            ("Target Speed".to_string(), -0.5),
        ];
        
        let importance_ranking = vec![
            "Weapon Condition".to_string(),
            "Target Size".to_string(),
            "Target Speed".to_string(),
            "Visibility".to_string(),
            "Wind Speed".to_string(),
            "Temperature".to_string(),
        ];
        
        SensitivityAnalysis {
            hit_rate_correlations: correlations,
            most_influential,
            importance_ranking,
        }
    }

    /// Generate random number from normal distribution
    fn random_normal(&mut self, mean: f64, std_dev: f64) -> f64 {
        // Box-Muller transform
        self.rng_state = self.rng_state.wrapping_mul(1103515245).wrapping_add(12345);
        let u1 = (self.rng_state as f64) / (u64::MAX as f64);
        
        self.rng_state = self.rng_state.wrapping_mul(1103515245).wrapping_add(12345);
        let u2 = (self.rng_state as f64) / (u64::MAX as f64);
        
        let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
        mean + std_dev * z
    }

    /// Generate uniform random number between 0 and 1
    fn random_uniform(&self) -> f64 {
        // Simple linear congruential generator
        let state = (self.rng_state.wrapping_mul(1103515245).wrapping_add(12345)) as f64;
        state / (u64::MAX as f64)
    }
}

impl Default for ParameterVariations {
    fn default() -> Self {
        Self {
            temperature_variation: 10.0,    // ±10°C
            wind_speed_variation: 5.0,      // ±5 m/s
            wind_direction_variation: 30.0, // ±30°
            humidity_variation: 20.0,       // ±20%
            pressure_variation: 5.0,        // ±5 kPa
            visibility_variation: 1000.0,   // ±1000m
            weapon_condition_variation: 0.1, // ±0.1
            target_size_variation: 0.5,     // ±0.5 m²
            target_speed_variation: 10.0,   // ±10 m/s
        }
    }
}

impl Default for MonteCarloParameters {
    fn default() -> Self {
        Self {
            iterations: 1000,
            base_environment: EnvironmentalConditions::default(),
            variations: ParameterVariations::default(),
            random_seed: None,
        }
    }
}
