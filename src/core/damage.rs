//! Damage modeling for weapon effects

/// Types of damage that can be inflicted
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageType {
    /// Kinetic damage from projectile impact
    Kinetic,
    /// Penetrating damage from armor-piercing rounds
    Penetration,
    /// Explosive blast damage
    Blast,
    /// Fragmentation damage from explosive weapons
    Fragmentation,
    /// Thermal damage from fire or heat
    Thermal,
    /// Damage from electrical effects
    Electrical,
    /// Chemical damage
    Chemical,
    /// Radiation damage
    Radiation,
    /// Concussive damage from blast overpressure
    Concussive,
    /// Incendiary damage from burning effects
    Incendiary,
    /// Other types of damage
    Other,
}

/// Damage effects from a weapon
#[derive(Debug, Clone)]
pub struct DamageEffect {
    /// Type of damage
    pub damage_type: DamageType,
    /// Severity of damage (0.0 to 1.0)
    pub severity: f64,
    /// Radius of effect in meters (0.0 for point damage)
    pub radius_m: f64,
    /// Duration of effect in seconds (0.0 for instantaneous)
    pub duration_sec: f64,
    /// Armor penetration capability in mm of RHA
    pub penetration_mm: Option<f64>,
    /// Area of effect in square meters
    pub area_m2: Option<f64>,
    /// Angle of effect in degrees (for directional effects)
    pub angle_degrees: Option<f64>,
}

impl DamageEffect {
    /// Create a kinetic damage effect with legacy parameters
    pub fn kinetic(base_damage: f64, armor_penetration: f64, _effective_range_m: f64) -> Self {
        Self {
            damage_type: DamageType::Kinetic,
            severity: base_damage / 100.0, // Normalize to 0-1 scale
            radius_m: 0.0, // Point damage
            duration_sec: 0.0, // Instantaneous
            penetration_mm: Some(armor_penetration),
            area_m2: None,
            angle_degrees: None,
        }
    }

    /// Create an explosive damage effect with legacy parameters
    pub fn explosive(base_damage: f64, _armor_penetration: f64, effective_range_m: f64) -> Self {
        Self {
            damage_type: DamageType::Blast,
            severity: base_damage / 100.0, // Normalize to 0-1 scale
            radius_m: effective_range_m / 100.0, // Convert to blast radius
            duration_sec: 0.1, // Brief explosion
            penetration_mm: None,
            area_m2: Some(std::f64::consts::PI * (effective_range_m / 100.0).powi(2)),
            angle_degrees: None,
        }
    }

    /// Calculate damage at a specific distance
    pub fn damage_at_distance(&self, distance_m: f64) -> f64 {
        if distance_m > self.radius_m {
            return 0.0;
        }

        // Calculate damage based on distance
        // Linear falloff with distance
        let falloff = 1.0 - (distance_m / self.radius_m);
        self.severity * falloff
    }

    /// Check if this damage can penetrate given armor
    pub fn can_penetrate(&self, armor_thickness_mm: f64, armor_type: &str, angle_degrees: f64) -> bool {
        // Get penetration value
        let penetration = match self.penetration_mm {
            Some(p) => p,
            None => return false,
        };

        // Calculate effective armor thickness based on angle
        // Simplified calculation using cosine law
        let angle_rad = angle_degrees.to_radians();
        let effective_thickness = armor_thickness_mm / angle_rad.cos();

        // Apply armor type modifier
        let armor_modifier = match armor_type {
            "steel" => 1.0,
            "aluminum" => 0.6,
            "ceramic" => 1.3,
            "composite" => 1.5,
            "reactive" => 1.8,
            _ => 1.0,
        };

        let effective_armor = effective_thickness * armor_modifier;

        // Check if penetration is sufficient
        penetration > effective_armor
    }
}

/// Damage assessment for a target
#[derive(Debug, Clone)]
pub struct DamageAssessment {
    /// Mobility damage (0.0 to 1.0)
    pub mobility_damage: f64,
    /// Firepower damage (0.0 to 1.0)
    pub firepower_damage: f64,
    /// Structural damage (0.0 to 1.0)
    pub structural_damage: f64,
    /// Casualties (percentage of personnel, 0.0 to 1.0)
    pub casualties: f64,
    /// Is the target completely neutralized
    pub is_neutralized: bool,
    /// Is the target destroyed
    pub is_destroyed: bool,
    /// Secondary effects (fire, explosion, etc.)
    pub secondary_effects: Vec<DamageEffect>,
}

impl DamageAssessment {
    /// Calculate overall damage level (0.0 to 1.0)
    pub fn overall_damage(&self) -> f64 {
        // Weighted average of damage types
        0.3 * self.mobility_damage +
        0.3 * self.firepower_damage +
        0.3 * self.structural_damage +
        0.1 * self.casualties
    }

    /// Check if target is still operational
    pub fn is_operational(&self) -> bool {
        !(self.is_neutralized || self.is_destroyed) &&
        self.mobility_damage < 0.7 &&
        self.firepower_damage < 0.7
    }

    /// Check if the target is repairable
    pub fn is_repairable(&self) -> bool {
        !self.is_destroyed && self.structural_damage < 0.8
    }

    /// Estimate repair time in hours
    pub fn estimated_repair_time_hours(&self) -> f64 {
        if self.is_destroyed {
            return f64::INFINITY;
        }

        // Base repair time depends on overall damage
        let base_time = self.overall_damage() * 100.0;

        // Additional time for specific systems
        let mobility_time = if self.mobility_damage > 0.5 { 24.0 } else { 0.0 };
        let firepower_time = if self.firepower_damage > 0.5 { 18.0 } else { 0.0 };
        let structural_time = self.structural_damage * 50.0;

        base_time + mobility_time + firepower_time + structural_time
    }
}

/// Armor characteristics
#[derive(Debug, Clone)]
pub struct Armor {
    /// Type of armor
    pub armor_type: String,
    /// Thickness in millimeters of RHA equivalent
    pub thickness_mm: f64,
    /// Effectiveness multiplier (quality factor)
    pub effectiveness: f64,
    /// Angle in degrees (0 = perpendicular)
    pub angle_degrees: f64,
    /// Coverage percentage (0.0 to 1.0)
    pub coverage: f64,
    /// Weak points percentage (0.0 to 1.0)
    pub weak_points: f64,
}

impl Armor {
    /// Calculate effective thickness against a specific damage type
    pub fn effective_thickness(&self, damage_type: DamageType) -> f64 {
        // Base effective thickness considering angle
        let angle_rad = self.angle_degrees.to_radians();
        let base_effective = self.thickness_mm / angle_rad.cos();

        // Type modifier based on damage type
        let type_modifier = match damage_type {
            DamageType::Kinetic => 1.0,
            DamageType::Penetration => 0.9,
            DamageType::Blast => 1.2,
            DamageType::Fragmentation => 1.5,
            DamageType::Thermal => match self.armor_type.as_str() {
                "steel" => 0.8,
                "ceramic" => 1.2,
                "composite" => 1.0,
                _ => 1.0,
            },
            DamageType::Concussive => 0.7,
            DamageType::Incendiary => match self.armor_type.as_str() {
                "steel" => 0.9,
                "ceramic" => 1.3,
                "composite" => 1.1,
                _ => 1.0,
            },
            _ => 1.0,
        };

        // Apply quality factor
        base_effective * type_modifier * self.effectiveness
    }

    /// Calculate protection factor against a specific damage effect
    pub fn protection_factor(&self, damage: &DamageEffect) -> f64 {
        let effective_thickness = self.effective_thickness(damage.damage_type);

        // Calculate base protection
        let penetration = damage.penetration_mm.unwrap_or(0.0);
        let base_protection = if penetration > 0.0 {
            (effective_thickness / penetration).min(10.0)
        } else {
            effective_thickness / 10.0  // Arbitrary factor for non-penetrating damage
        };

        // Adjust for coverage and weak points
        let coverage_factor = self.coverage * (1.0 - self.weak_points);

        // Final protection factor
        let protection = (base_protection * coverage_factor).min(1.0);

        protection
    }
}

/// Target vulnerability characteristics
#[derive(Debug, Clone)]
pub struct TargetVulnerability {
    /// Armor protection
    pub armor: Option<Armor>,
    /// Critical components vulnerability (0.0 to 1.0)
    pub critical_vulnerability: f64,
    /// Mobility systems vulnerability (0.0 to 1.0)
    pub mobility_vulnerability: f64,
    /// Firepower systems vulnerability (0.0 to 1.0)
    pub firepower_vulnerability: f64,
    /// Crew vulnerability (0.0 to 1.0)
    pub crew_vulnerability: f64,
    /// Ammunition/fuel vulnerability (0.0 to 1.0)
    pub ammo_fuel_vulnerability: f64,
    /// Target size in meters (length, width, height)
    pub size: (f64, f64, f64),
}

impl TargetVulnerability {
    /// Calculate target cross-sectional area in square meters from a given angle
    pub fn cross_section_area(&self, angle_degrees: f64) -> f64 {
        let (length, width, height) = self.size;

        // Convert angle to radians
        let angle_rad = angle_degrees.to_radians();

        // Simplified model:
        // Horizontal cross section varies with angle
        let horizontal = width * angle_rad.cos().abs() + length * angle_rad.sin().abs();

        // Vertical cross section is constant
        let vertical = height;

        // Total area
        horizontal * vertical
    }

    /// Calculate vulnerability to a specific damage type (0.0 to 1.0)
    pub fn vulnerability_to(&self, damage_type: DamageType) -> f64 {
        match damage_type {
            DamageType::Kinetic | DamageType::Penetration => {
                // Weighted average of system vulnerabilities
                0.2 * self.critical_vulnerability +
                0.2 * self.mobility_vulnerability +
                0.2 * self.firepower_vulnerability +
                0.2 * self.crew_vulnerability +
                0.2 * self.ammo_fuel_vulnerability
            },
            DamageType::Blast | DamageType::Concussive => {
                // Blast affects everything, but armor helps
                let base_vulnerability = 0.3 * self.critical_vulnerability +
                                        0.2 * self.mobility_vulnerability +
                                        0.1 * self.firepower_vulnerability +
                                        0.2 * self.crew_vulnerability +
                                        0.2 * self.ammo_fuel_vulnerability;

                if let Some(armor) = &self.armor {
                    base_vulnerability * (1.0 - armor.effectiveness * 0.5)
                } else {
                    base_vulnerability
                }
            },
            DamageType::Fragmentation => {
                // Primarily affects exposed crew and components
                0.1 * self.critical_vulnerability +
                0.2 * self.mobility_vulnerability +
                0.1 * self.firepower_vulnerability +
                0.4 * self.crew_vulnerability +
                0.2 * self.ammo_fuel_vulnerability
            },
            DamageType::Thermal | DamageType::Incendiary => {
                // Primarily affects ammunition/fuel and crew
                0.1 * self.critical_vulnerability +
                0.1 * self.mobility_vulnerability +
                0.1 * self.firepower_vulnerability +
                0.3 * self.crew_vulnerability +
                0.4 * self.ammo_fuel_vulnerability
            },
            _ => {
                // Default vulnerability
                0.2 * self.critical_vulnerability +
                0.2 * self.mobility_vulnerability +
                0.2 * self.firepower_vulnerability +
                0.2 * self.crew_vulnerability +
                0.2 * self.ammo_fuel_vulnerability
            },
        }
    }
}

/// Damage model for evaluating weapon effects against targets
pub struct DamageModel {
    /// Critical hit probability factor
    pub critical_hit_factor: f64,
    /// Secondary effects probability
    pub secondary_effects_probability: f64,
    /// Damage scaling factor
    pub damage_scaling: f64,
}

impl DamageModel {
    /// Create a new damage model with default parameters
    pub fn new() -> Self {
        Self {
            critical_hit_factor: 0.1,
            secondary_effects_probability: 0.2,
            damage_scaling: 1.0,
        }
    }

    /// Create a new damage model with custom parameters
    pub fn with_parameters(critical_hit_factor: f64, secondary_effects_probability: f64, damage_scaling: f64) -> Self {
        Self {
            critical_hit_factor,
            secondary_effects_probability,
            damage_scaling,
        }
    }

    /// Calculate damage assessment for a target hit by a damage effect
    pub fn calculate_damage(&self,
                          damage: &DamageEffect,
                          target: &TargetVulnerability,
                          distance_m: f64,
                          hit_location: Option<&str>) -> DamageAssessment {
        // Calculate base damage severity at distance
        let base_damage = damage.damage_at_distance(distance_m);

        // Apply armor protection if available
        let effective_damage = if let Some(armor) = &target.armor {
            base_damage * (1.0 - armor.protection_factor(damage))
        } else {
            base_damage
        };

        // Get target vulnerability to this damage type
        let vulnerability = target.vulnerability_to(damage.damage_type);

        // Calculate scaled damage
        let scaled_damage = effective_damage * vulnerability * self.damage_scaling;

        // Apply hit location modifiers if specified
        let (mobility_factor, firepower_factor, structural_factor, crew_factor) =
            if let Some(location) = hit_location {
                match location {
                    "engine" => (1.5, 0.8, 1.0, 0.6),
                    "turret" => (0.8, 1.5, 1.0, 1.2),
                    "tracks" => (1.8, 0.6, 0.7, 0.5),
                    "ammunition" => (0.7, 1.5, 1.2, 0.9),
                    "crew" => (0.7, 1.0, 0.8, 1.8),
                    "hull" => (1.0, 0.9, 1.3, 1.0),
                    _ => (1.0, 1.0, 1.0, 1.0),
                }
            } else {
                (1.0, 1.0, 1.0, 1.0)
            };

        // Calculate specific damage types
        let mobility_damage = (scaled_damage * mobility_factor * target.mobility_vulnerability).min(1.0);
        let firepower_damage = (scaled_damage * firepower_factor * target.firepower_vulnerability).min(1.0);
        let structural_damage = (scaled_damage * structural_factor).min(1.0);
        let casualties = (scaled_damage * crew_factor * target.crew_vulnerability).min(1.0);

        // Determine neutralization/destruction
        let is_neutralized = mobility_damage > 0.7 || firepower_damage > 0.7 || casualties > 0.6;
        let is_destroyed = structural_damage > 0.8 || (mobility_damage > 0.9 && firepower_damage > 0.9);

        // Calculate secondary effects
        let mut secondary_effects = Vec::new();

        // Chance of fire
        if damage.damage_type == DamageType::Thermal ||
           damage.damage_type == DamageType::Incendiary ||
           (damage.damage_type == DamageType::Blast && target.ammo_fuel_vulnerability > 0.5) {

            let fire_probability = self.secondary_effects_probability * target.ammo_fuel_vulnerability;

            // Simple random check - in real implementation would use proper RNG
            if fire_probability > 0.3 {
                secondary_effects.push(DamageEffect {
                    damage_type: DamageType::Thermal,
                    severity: 0.7,
                    radius_m: 2.0,
                    duration_sec: 300.0,
                    penetration_mm: None,
                    area_m2: Some(12.5),
                    angle_degrees: None,
                });
            }
        }

        // Chance of ammunition cook-off
        if (damage.damage_type == DamageType::Thermal || damage.damage_type == DamageType::Penetration)
           && target.ammo_fuel_vulnerability > 0.7 {

            let cookoff_probability = self.secondary_effects_probability * target.ammo_fuel_vulnerability;

            // Simple random check
            if cookoff_probability > 0.4 {
                secondary_effects.push(DamageEffect {
                    damage_type: DamageType::Blast,
                    severity: 0.9,
                    radius_m: 5.0,
                    duration_sec: 0.1,
                    penetration_mm: Some(20.0),
                    area_m2: Some(78.5),
                    angle_degrees: None,
                });
            }
        }

        DamageAssessment {
            mobility_damage,
            firepower_damage,
            structural_damage,
            casualties,
            is_neutralized,
            is_destroyed,
            secondary_effects,
        }
    }
}
