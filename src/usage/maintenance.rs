//! Maintenance procedures

/// Maintenance procedure
#[derive(Debug, Clone)]
pub struct MaintenanceProcedure {
    pub name: String,
    pub interval_hours: u32,
    pub complexity: u8,
}

impl MaintenanceProcedure {
    pub fn new(name: String, interval_hours: u32, complexity: u8) -> Self {
        Self { name, interval_hours, complexity }
    }
}
