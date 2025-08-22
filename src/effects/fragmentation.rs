//! Fragmentation patterns and effects

/// Fragmentation effect placeholder
#[derive(Debug, Clone)]
pub struct FragmentationEffect {
    pub fragment_count: u32,
    pub average_fragment_mass_g: f64,
    pub spread_pattern: String,
}

impl FragmentationEffect {
    pub fn new() -> Self {
        Self {
            fragment_count: 100,
            average_fragment_mass_g: 1.0,
            spread_pattern: "spherical".to_string(),
        }
    }
}

impl Default for FragmentationEffect {
    fn default() -> Self {
        Self::new()
    }
}
