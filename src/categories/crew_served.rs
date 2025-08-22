//! Crew-served weapons

/// Placeholder for crew-served weapons
#[derive(Debug, Clone)]
pub struct CrewServedWeapon {
    pub name: String,
    pub crew_size: u8,
}

impl CrewServedWeapon {
    pub fn new(name: String, crew_size: u8) -> Self {
        Self { name, crew_size }
    }
}
