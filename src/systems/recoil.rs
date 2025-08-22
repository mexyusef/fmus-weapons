//! Recoil management systems

/// Recoil system placeholder
#[derive(Debug, Clone)]
pub struct RecoilSystem {
    pub name: String,
    pub recoil_reduction: f64,
}

impl RecoilSystem {
    pub fn new(name: String, recoil_reduction: f64) -> Self {
        Self { name, recoil_reduction }
    }
}
