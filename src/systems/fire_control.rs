//! Fire control systems

/// Fire control system placeholder
#[derive(Debug, Clone)]
pub struct FireControlSystem {
    pub name: String,
    pub accuracy_bonus: f64,
    pub range_finder: bool,
    pub ballistic_computer: bool,
}

impl FireControlSystem {
    pub fn new(name: String) -> Self {
        Self {
            name,
            accuracy_bonus: 1.0,
            range_finder: false,
            ballistic_computer: false,
        }
    }
}
