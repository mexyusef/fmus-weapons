//! Deployment strategies

/// Deployment strategy
#[derive(Debug, Clone)]
pub struct DeploymentStrategy {
    pub name: String,
    pub setup_time_minutes: u32,
    pub effectiveness: f64,
}

impl DeploymentStrategy {
    pub fn new(name: String, setup_time_minutes: u32, effectiveness: f64) -> Self {
        Self { name, setup_time_minutes, effectiveness }
    }
}
