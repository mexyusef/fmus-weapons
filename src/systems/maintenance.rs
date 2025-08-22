//! Maintenance management system
//!
//! This module provides systems for tracking weapon maintenance,
//! scheduling preventive maintenance, and managing maintenance resources.

use std::collections::HashMap;
use crate::core::{MaintenanceReport, WeaponError};

/// Component status
#[derive(Debug, Clone, PartialEq)]
pub enum ComponentStatus {
    /// Component is fully operational
    Operational,
    /// Component has minor issues
    Marginal,
    /// Component has significant issues
    Degraded,
    /// Component has failed
    Failed,
}

/// Maintenance management system
#[derive(Debug, Clone)]
pub struct MaintenanceSystem {
    /// Maintenance schedules for different components
    schedules: HashMap<String, MaintenanceSchedule>,
    /// Maintenance history
    history: Vec<MaintenanceRecord>,
    /// Available maintenance resources
    resources: MaintenanceResources,
    /// Current maintenance status
    status: ComponentStatus,
}

/// Maintenance schedule for a component
#[derive(Debug, Clone)]
pub struct MaintenanceSchedule {
    /// Component name
    pub component: String,
    /// Maintenance interval in hours of operation
    pub interval_hours: f64,
    /// Last maintenance timestamp
    pub last_maintenance: f64,
    /// Next scheduled maintenance
    pub next_maintenance: f64,
    /// Type of maintenance required
    pub maintenance_type: MaintenanceType,
    /// Estimated time required in hours
    pub estimated_time_hours: f64,
    /// Required parts and materials
    pub required_parts: Vec<MaintenancePart>,
}

/// Types of maintenance
#[derive(Debug, Clone, PartialEq)]
pub enum MaintenanceType {
    /// Basic cleaning and inspection
    Cleaning,
    /// Lubrication and adjustment
    Lubrication,
    /// Component inspection
    Inspection,
    /// Part replacement
    PartReplacement,
    /// Calibration and testing
    Calibration,
    /// Major overhaul
    Overhaul,
    /// Emergency repair
    EmergencyRepair,
}

/// Maintenance part or material
#[derive(Debug, Clone)]
pub struct MaintenancePart {
    /// Part name/identifier
    pub name: String,
    /// Quantity required
    pub quantity: u32,
    /// Cost per unit
    pub cost_per_unit: f64,
    /// Availability status
    pub available: bool,
}

/// Maintenance record
#[derive(Debug, Clone)]
pub struct MaintenanceRecord {
    /// Timestamp of maintenance
    pub timestamp: f64,
    /// Component maintained
    pub component: String,
    /// Type of maintenance performed
    pub maintenance_type: MaintenanceType,
    /// Time spent in hours
    pub time_spent_hours: f64,
    /// Parts used
    pub parts_used: Vec<MaintenancePart>,
    /// Total cost
    pub total_cost: f64,
    /// Technician who performed maintenance
    pub technician: String,
    /// Notes and observations
    pub notes: String,
    /// Condition before maintenance
    pub condition_before: f64,
    /// Condition after maintenance
    pub condition_after: f64,
}

/// Maintenance resources
#[derive(Debug, Clone)]
pub struct MaintenanceResources {
    /// Available technicians
    pub technicians: Vec<Technician>,
    /// Parts inventory
    pub parts_inventory: HashMap<String, u32>,
    /// Tools and equipment
    pub tools: Vec<MaintenanceTool>,
    /// Maintenance budget
    pub budget: f64,
}

/// Technician information
#[derive(Debug, Clone)]
pub struct Technician {
    /// Technician name/ID
    pub name: String,
    /// Skill level (0.0 to 1.0)
    pub skill_level: f64,
    /// Specializations
    pub specializations: Vec<String>,
    /// Current availability
    pub available: bool,
    /// Hourly rate
    pub hourly_rate: f64,
}

/// Maintenance tool
#[derive(Debug, Clone)]
pub struct MaintenanceTool {
    /// Tool name
    pub name: String,
    /// Tool type
    pub tool_type: String,
    /// Availability status
    pub available: bool,
    /// Condition (0.0 to 1.0)
    pub condition: f64,
}

impl MaintenanceSystem {
    /// Create a new maintenance system
    pub fn new() -> Self {
        Self {
            schedules: HashMap::new(),
            history: Vec::new(),
            resources: MaintenanceResources::default(),
            status: ComponentStatus::Operational,
        }
    }

    /// Add a maintenance schedule for a component
    pub fn add_schedule(&mut self, schedule: MaintenanceSchedule) {
        self.schedules.insert(schedule.component.clone(), schedule);
    }

    /// Check which components need maintenance
    pub fn check_maintenance_due(&self, current_time: f64) -> Vec<MaintenanceAlert> {
        let mut alerts = Vec::new();
        
        for schedule in self.schedules.values() {
            let time_since_last = current_time - schedule.last_maintenance;
            let time_until_next = schedule.next_maintenance - current_time;
            
            if time_until_next <= 0.0 {
                alerts.push(MaintenanceAlert {
                    component: schedule.component.clone(),
                    maintenance_type: schedule.maintenance_type.clone(),
                    urgency: AlertUrgency::Overdue,
                    time_overdue_hours: -time_until_next,
                    estimated_time_hours: schedule.estimated_time_hours,
                });
            } else if time_until_next <= 24.0 { // Due within 24 hours
                alerts.push(MaintenanceAlert {
                    component: schedule.component.clone(),
                    maintenance_type: schedule.maintenance_type.clone(),
                    urgency: AlertUrgency::Due,
                    time_overdue_hours: 0.0,
                    estimated_time_hours: schedule.estimated_time_hours,
                });
            } else if time_until_next <= 72.0 { // Due within 72 hours
                alerts.push(MaintenanceAlert {
                    component: schedule.component.clone(),
                    maintenance_type: schedule.maintenance_type.clone(),
                    urgency: AlertUrgency::Upcoming,
                    time_overdue_hours: 0.0,
                    estimated_time_hours: schedule.estimated_time_hours,
                });
            }
        }
        
        alerts
    }

    /// Perform maintenance on a component
    pub fn perform_maintenance(&mut self) -> ComponentMaintenanceReport {
        // Simplified maintenance - in reality this would be more complex
        let actions = vec![
            "Cleaned weapon components".to_string(),
            "Lubricated moving parts".to_string(),
            "Inspected for wear and damage".to_string(),
        ];
        
        ComponentMaintenanceReport {
            component: "Maintenance System".to_string(),
            actions,
            time_hours: 2.0,
            cost: 50.0,
        }
    }

    /// Record completed maintenance
    pub fn record_maintenance(&mut self, record: MaintenanceRecord) {
        // Update schedule
        if let Some(schedule) = self.schedules.get_mut(&record.component) {
            schedule.last_maintenance = record.timestamp;
            schedule.next_maintenance = record.timestamp + schedule.interval_hours;
        }
        
        // Add to history
        self.history.push(record);
    }

    /// Get maintenance history for a component
    pub fn get_maintenance_history(&self, component: &str) -> Vec<&MaintenanceRecord> {
        self.history.iter()
            .filter(|record| record.component == component)
            .collect()
    }

    /// Calculate maintenance costs over a period
    pub fn calculate_maintenance_costs(&self, period_hours: f64, current_time: f64) -> MaintenanceCostReport {
        let start_time = current_time - period_hours;
        
        let mut total_cost = 0.0;
        let mut labor_cost = 0.0;
        let mut parts_cost = 0.0;
        let mut maintenance_count = 0;
        
        for record in &self.history {
            if record.timestamp >= start_time {
                total_cost += record.total_cost;
                labor_cost += record.time_spent_hours * 50.0; // Assume $50/hour labor rate
                parts_cost += record.parts_used.iter()
                    .map(|part| part.quantity as f64 * part.cost_per_unit)
                    .sum::<f64>();
                maintenance_count += 1;
            }
        }
        
        MaintenanceCostReport {
            period_hours,
            total_cost,
            labor_cost,
            parts_cost,
            maintenance_count,
            average_cost_per_maintenance: if maintenance_count > 0 {
                total_cost / maintenance_count as f64
            } else {
                0.0
            },
        }
    }

    /// Check resource availability for maintenance
    pub fn check_resource_availability(&self, maintenance_type: &MaintenanceType) -> ResourceAvailability {
        let available_technicians = self.resources.technicians.iter()
            .filter(|tech| tech.available)
            .count();
        
        let required_parts_available = true; // Simplified check
        let required_tools_available = true; // Simplified check
        
        ResourceAvailability {
            technicians_available: available_technicians,
            parts_available: required_parts_available,
            tools_available: required_tools_available,
            can_perform_maintenance: available_technicians > 0 && required_parts_available && required_tools_available,
        }
    }

    /// Get current status
    pub fn status(&self) -> ComponentStatus {
        self.status.clone()
    }

    /// Update system status
    pub fn update_status(&mut self, current_time: f64) {
        let alerts = self.check_maintenance_due(current_time);
        let overdue_count = alerts.iter()
            .filter(|alert| alert.urgency == AlertUrgency::Overdue)
            .count();
        
        self.status = if overdue_count > 2 {
            ComponentStatus::Failed
        } else if overdue_count > 0 {
            ComponentStatus::Degraded
        } else if alerts.len() > 3 {
            ComponentStatus::Marginal
        } else {
            ComponentStatus::Operational
        };
    }
}

impl Default for MaintenanceSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for MaintenanceResources {
    fn default() -> Self {
        Self {
            technicians: vec![
                Technician {
                    name: "Tech-1".to_string(),
                    skill_level: 0.8,
                    specializations: vec!["Small Arms".to_string(), "Electronics".to_string()],
                    available: true,
                    hourly_rate: 50.0,
                }
            ],
            parts_inventory: HashMap::new(),
            tools: vec![
                MaintenanceTool {
                    name: "Basic Tool Kit".to_string(),
                    tool_type: "Hand Tools".to_string(),
                    available: true,
                    condition: 0.9,
                }
            ],
            budget: 10000.0,
        }
    }
}

/// Maintenance alert
#[derive(Debug, Clone)]
pub struct MaintenanceAlert {
    /// Component requiring maintenance
    pub component: String,
    /// Type of maintenance required
    pub maintenance_type: MaintenanceType,
    /// Urgency level
    pub urgency: AlertUrgency,
    /// Hours overdue (if applicable)
    pub time_overdue_hours: f64,
    /// Estimated time to complete
    pub estimated_time_hours: f64,
}

/// Alert urgency levels
#[derive(Debug, Clone, PartialEq)]
pub enum AlertUrgency {
    /// Maintenance is overdue
    Overdue,
    /// Maintenance is due now
    Due,
    /// Maintenance is upcoming
    Upcoming,
}

/// Component maintenance report
#[derive(Debug, Clone)]
pub struct ComponentMaintenanceReport {
    /// Component name
    pub component: String,
    /// Maintenance actions performed
    pub actions: Vec<String>,
    /// Time spent in hours
    pub time_hours: f64,
    /// Cost of maintenance
    pub cost: f64,
}

/// Maintenance cost report
#[derive(Debug, Clone)]
pub struct MaintenanceCostReport {
    /// Reporting period in hours
    pub period_hours: f64,
    /// Total maintenance cost
    pub total_cost: f64,
    /// Labor cost portion
    pub labor_cost: f64,
    /// Parts cost portion
    pub parts_cost: f64,
    /// Number of maintenance actions
    pub maintenance_count: u32,
    /// Average cost per maintenance action
    pub average_cost_per_maintenance: f64,
}

/// Resource availability assessment
#[derive(Debug, Clone)]
pub struct ResourceAvailability {
    /// Number of available technicians
    pub technicians_available: usize,
    /// Whether required parts are available
    pub parts_available: bool,
    /// Whether required tools are available
    pub tools_available: bool,
    /// Whether maintenance can be performed
    pub can_perform_maintenance: bool,
}
