//! Ammunition management system
//!
//! This module provides systems for managing ammunition inventory,
//! tracking consumption, and optimizing ammunition allocation.

use std::collections::HashMap;
use crate::core::ammunition::{Ammunition, AmmoStorage};

/// Ammunition management system
#[derive(Debug, Clone)]
pub struct AmmunitionManagementSystem {
    /// Current ammunition inventory
    inventory: HashMap<String, AmmunitionStock>,
    /// Consumption tracking
    consumption_log: Vec<ConsumptionRecord>,
    /// Allocation policies
    allocation_policy: AllocationPolicy,
    /// Low stock thresholds
    low_stock_thresholds: HashMap<String, u32>,
}

/// Stock information for a specific ammunition type
#[derive(Debug, Clone)]
pub struct AmmunitionStock {
    /// Ammunition type name
    pub ammo_type: String,
    /// Current quantity
    pub quantity: u32,
    /// Reserved quantity (allocated but not yet used)
    pub reserved: u32,
    /// Minimum stock level
    pub minimum_level: u32,
    /// Maximum stock level
    pub maximum_level: u32,
    /// Cost per round
    pub cost_per_round: f64,
    /// Expiration date (if applicable)
    pub expiration_date: Option<String>,
}

/// Record of ammunition consumption
#[derive(Debug, Clone)]
pub struct ConsumptionRecord {
    /// Timestamp of consumption
    pub timestamp: String,
    /// Ammunition type consumed
    pub ammo_type: String,
    /// Quantity consumed
    pub quantity: u32,
    /// Purpose/mission
    pub purpose: String,
    /// Weapon system that consumed the ammunition
    pub weapon_system: String,
}

/// Ammunition allocation policy
#[derive(Debug, Clone)]
pub enum AllocationPolicy {
    /// First In, First Out
    FIFO,
    /// Last In, First Out
    LIFO,
    /// Prioritize by expiration date
    ExpirationDate,
    /// Prioritize by cost (use cheapest first)
    CostOptimized,
    /// Custom priority function
    Custom(String),
}

impl AmmunitionManagementSystem {
    /// Create a new ammunition management system
    pub fn new() -> Self {
        Self {
            inventory: HashMap::new(),
            consumption_log: Vec::new(),
            allocation_policy: AllocationPolicy::FIFO,
            low_stock_thresholds: HashMap::new(),
        }
    }

    /// Add ammunition to inventory
    pub fn add_ammunition(&mut self, ammo_type: String, quantity: u32, cost_per_round: f64) {
        let stock = self.inventory.entry(ammo_type.clone()).or_insert_with(|| {
            AmmunitionStock {
                ammo_type: ammo_type.clone(),
                quantity: 0,
                reserved: 0,
                minimum_level: 100, // Default minimum
                maximum_level: 10000, // Default maximum
                cost_per_round,
                expiration_date: None,
            }
        });
        
        stock.quantity += quantity;
    }

    /// Reserve ammunition for a specific purpose
    pub fn reserve_ammunition(&mut self, ammo_type: &str, quantity: u32) -> Result<ReservationId, String> {
        if let Some(stock) = self.inventory.get_mut(ammo_type) {
            let available = stock.quantity - stock.reserved;
            if available >= quantity {
                stock.reserved += quantity;
                let reservation_id = ReservationId::new();
                Ok(reservation_id)
            } else {
                Err(format!("Insufficient ammunition: {} available, {} requested", available, quantity))
            }
        } else {
            Err(format!("Ammunition type {} not found in inventory", ammo_type))
        }
    }

    /// Consume reserved ammunition
    pub fn consume_ammunition(&mut self, ammo_type: &str, quantity: u32, purpose: String, weapon_system: String) -> Result<(), String> {
        if let Some(stock) = self.inventory.get_mut(ammo_type) {
            if stock.reserved >= quantity {
                stock.reserved -= quantity;
                stock.quantity -= quantity;
                
                // Record consumption
                self.consumption_log.push(ConsumptionRecord {
                    timestamp: chrono::Utc::now().to_rfc3339(),
                    ammo_type: ammo_type.to_string(),
                    quantity,
                    purpose,
                    weapon_system,
                });
                
                Ok(())
            } else {
                Err(format!("Insufficient reserved ammunition: {} reserved, {} requested", stock.reserved, quantity))
            }
        } else {
            Err(format!("Ammunition type {} not found in inventory", ammo_type))
        }
    }

    /// Record ammunition expenditure (for tracking purposes)
    pub fn record_expenditure(&mut self, rounds_fired: u32) {
        // This would be called by weapon systems to track usage
        // Implementation depends on how ammunition types are tracked per weapon
    }

    /// Get current stock level for an ammunition type
    pub fn get_stock_level(&self, ammo_type: &str) -> Option<u32> {
        self.inventory.get(ammo_type).map(|stock| stock.quantity)
    }

    /// Get available (non-reserved) stock for an ammunition type
    pub fn get_available_stock(&self, ammo_type: &str) -> Option<u32> {
        self.inventory.get(ammo_type).map(|stock| stock.quantity - stock.reserved)
    }

    /// Check for low stock conditions
    pub fn check_low_stock(&self) -> Vec<LowStockAlert> {
        let mut alerts = Vec::new();
        
        for (ammo_type, stock) in &self.inventory {
            let threshold = self.low_stock_thresholds.get(ammo_type).unwrap_or(&stock.minimum_level);
            if stock.quantity <= *threshold {
                alerts.push(LowStockAlert {
                    ammo_type: ammo_type.clone(),
                    current_level: stock.quantity,
                    threshold: *threshold,
                    severity: if stock.quantity == 0 {
                        AlertSeverity::Critical
                    } else if stock.quantity <= threshold / 2 {
                        AlertSeverity::High
                    } else {
                        AlertSeverity::Medium
                    },
                });
            }
        }
        
        alerts
    }

    /// Generate consumption report
    pub fn generate_consumption_report(&self, period_days: u32) -> ConsumptionReport {
        let cutoff_date = chrono::Utc::now() - chrono::Duration::days(period_days as i64);
        
        let mut total_rounds = 0;
        let mut total_cost = 0.0;
        let mut by_type: HashMap<String, u32> = HashMap::new();
        let mut by_weapon: HashMap<String, u32> = HashMap::new();
        
        for record in &self.consumption_log {
            if let Ok(timestamp) = chrono::DateTime::parse_from_rfc3339(&record.timestamp) {
                if timestamp.with_timezone(&chrono::Utc) >= cutoff_date {
                    total_rounds += record.quantity;
                    
                    if let Some(stock) = self.inventory.get(&record.ammo_type) {
                        total_cost += record.quantity as f64 * stock.cost_per_round;
                    }
                    
                    *by_type.entry(record.ammo_type.clone()).or_insert(0) += record.quantity;
                    *by_weapon.entry(record.weapon_system.clone()).or_insert(0) += record.quantity;
                }
            }
        }
        
        ConsumptionReport {
            period_days,
            total_rounds,
            total_cost,
            consumption_by_type: by_type,
            consumption_by_weapon: by_weapon,
        }
    }

    /// Get overall ammunition status
    pub fn get_status(&self) -> AmmunitionStatus {
        let total_rounds: u32 = self.inventory.values().map(|stock| stock.quantity).sum();
        let total_capacity: u32 = self.inventory.values().map(|stock| stock.maximum_level).sum();
        let available_types: Vec<String> = self.inventory.keys()
            .filter(|&ammo_type| self.get_available_stock(ammo_type).unwrap_or(0) > 0)
            .cloned()
            .collect();
        
        AmmunitionStatus {
            rounds_available: total_rounds,
            total_capacity,
            available_types,
        }
    }

    /// Set low stock threshold for an ammunition type
    pub fn set_low_stock_threshold(&mut self, ammo_type: String, threshold: u32) {
        self.low_stock_thresholds.insert(ammo_type, threshold);
    }

    /// Set allocation policy
    pub fn set_allocation_policy(&mut self, policy: AllocationPolicy) {
        self.allocation_policy = policy;
    }
}

impl Default for AmmunitionManagementSystem {
    fn default() -> Self {
        Self::new()
    }
}

/// Unique identifier for ammunition reservations
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReservationId(String);

impl ReservationId {
    fn new() -> Self {
        Self(uuid::Uuid::new_v4().to_string())
    }
}

/// Low stock alert
#[derive(Debug, Clone)]
pub struct LowStockAlert {
    /// Ammunition type with low stock
    pub ammo_type: String,
    /// Current stock level
    pub current_level: u32,
    /// Threshold that triggered the alert
    pub threshold: u32,
    /// Severity of the alert
    pub severity: AlertSeverity,
}

/// Alert severity levels
#[derive(Debug, Clone, PartialEq)]
pub enum AlertSeverity {
    Low,
    Medium,
    High,
    Critical,
}

/// Consumption report
#[derive(Debug, Clone)]
pub struct ConsumptionReport {
    /// Reporting period in days
    pub period_days: u32,
    /// Total rounds consumed
    pub total_rounds: u32,
    /// Total cost of consumed ammunition
    pub total_cost: f64,
    /// Consumption breakdown by ammunition type
    pub consumption_by_type: HashMap<String, u32>,
    /// Consumption breakdown by weapon system
    pub consumption_by_weapon: HashMap<String, u32>,
}

/// Ammunition status summary
#[derive(Debug, Clone)]
pub struct AmmunitionStatus {
    /// Total rounds available across all types
    pub rounds_available: u32,
    /// Total storage capacity
    pub total_capacity: u32,
    /// List of ammunition types currently available
    pub available_types: Vec<String>,
}

// Add chrono and uuid dependencies to Cargo.toml for timestamp and UUID generation
// For now, we'll use placeholder implementations

mod chrono {
    pub struct Utc;
    pub struct Duration;
    pub struct DateTime<T>(std::marker::PhantomData<T>);
    
    impl Utc {
        pub fn now() -> DateTime<Utc> {
            DateTime(std::marker::PhantomData)
        }
    }
    
    impl Duration {
        pub fn days(_days: i64) -> Self {
            Duration
        }
    }
    
    impl<T> DateTime<T> {
        pub fn to_rfc3339(&self) -> String {
            "2024-01-01T00:00:00Z".to_string()
        }
        
        pub fn with_timezone(&self, _tz: &Utc) -> DateTime<Utc> {
            DateTime(std::marker::PhantomData)
        }
    }
    
    impl DateTime<Utc> {
        pub fn parse_from_rfc3339(_s: &str) -> Result<DateTime<chrono::FixedOffset>, ()> {
            Ok(DateTime(std::marker::PhantomData))
        }
    }
    
    impl std::ops::Sub<Duration> for DateTime<Utc> {
        type Output = DateTime<Utc>;
        fn sub(self, _rhs: Duration) -> Self::Output {
            self
        }
    }
    
    impl PartialOrd for DateTime<Utc> {
        fn partial_cmp(&self, _other: &Self) -> Option<std::cmp::Ordering> {
            Some(std::cmp::Ordering::Equal)
        }
    }
    
    pub struct FixedOffset;
    
    impl DateTime<FixedOffset> {
        pub fn with_timezone(&self, _tz: &Utc) -> DateTime<Utc> {
            DateTime(std::marker::PhantomData)
        }
    }
}

mod uuid {
    pub struct Uuid;
    
    impl Uuid {
        pub fn new_v4() -> Self {
            Uuid
        }
        
        pub fn to_string(&self) -> String {
            "00000000-0000-0000-0000-000000000000".to_string()
        }
    }
}
