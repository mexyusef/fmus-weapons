//! Training procedures and scenarios

/// Training scenario
#[derive(Debug, Clone)]
pub struct TrainingScenario {
    pub name: String,
    pub difficulty: u8,
    pub duration_minutes: u32,
}

impl TrainingScenario {
    pub fn new(name: String, difficulty: u8, duration_minutes: u32) -> Self {
        Self { name, difficulty, duration_minutes }
    }
}
