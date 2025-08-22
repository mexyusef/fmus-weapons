//! Logistics management system
//!
//! This module provides systems for managing weapon logistics,
//! including supply chain, transportation, and resource allocation.

use std::collections::HashMap;

/// Logistics management system
#[derive(Debug, Clone)]
pub struct LogisticsSystem {
    /// Supply chain management
    supply_chain: SupplyChain,
    /// Transportation resources
    transportation: TransportationSystem,
    /// Storage facilities
    storage: StorageSystem,
    /// Current logistics status
    status: LogisticsStatus,
}

/// Supply chain management
#[derive(Debug, Clone)]
pub struct SupplyChain {
    /// Suppliers for different items
    suppliers: HashMap<String, Supplier>,
    /// Current orders
    orders: Vec<SupplyOrder>,
    /// Lead times for different items
    lead_times: HashMap<String, f64>,
}

/// Supplier information
#[derive(Debug, Clone)]
pub struct Supplier {
    /// Supplier name
    pub name: String,
    /// Items they can supply
    pub items: Vec<String>,
    /// Reliability rating (0.0 to 1.0)
    pub reliability: f64,
    /// Cost factor (1.0 = baseline cost)
    pub cost_factor: f64,
    /// Lead time in days
    pub lead_time_days: f64,
    /// Maximum order capacity
    pub max_capacity: u32,
}

/// Supply order
#[derive(Debug, Clone)]
pub struct SupplyOrder {
    /// Order ID
    pub order_id: String,
    /// Supplier
    pub supplier: String,
    /// Items ordered
    pub items: Vec<OrderItem>,
    /// Order date
    pub order_date: f64,
    /// Expected delivery date
    pub expected_delivery: f64,
    /// Order status
    pub status: OrderStatus,
    /// Total cost
    pub total_cost: f64,
}

/// Item in a supply order
#[derive(Debug, Clone)]
pub struct OrderItem {
    /// Item name
    pub item: String,
    /// Quantity ordered
    pub quantity: u32,
    /// Unit cost
    pub unit_cost: f64,
}

/// Order status
#[derive(Debug, Clone, PartialEq)]
pub enum OrderStatus {
    /// Order placed but not confirmed
    Pending,
    /// Order confirmed by supplier
    Confirmed,
    /// Order in production/preparation
    InProduction,
    /// Order shipped
    Shipped,
    /// Order delivered
    Delivered,
    /// Order cancelled
    Cancelled,
}

/// Transportation system
#[derive(Debug, Clone)]
pub struct TransportationSystem {
    /// Available vehicles
    vehicles: Vec<Vehicle>,
    /// Current shipments
    shipments: Vec<Shipment>,
    /// Transportation routes
    routes: HashMap<String, TransportRoute>,
}

/// Transportation vehicle
#[derive(Debug, Clone)]
pub struct Vehicle {
    /// Vehicle ID
    pub id: String,
    /// Vehicle type
    pub vehicle_type: VehicleType,
    /// Cargo capacity in kg
    pub capacity_kg: f64,
    /// Current location
    pub location: String,
    /// Availability status
    pub available: bool,
    /// Operating cost per km
    pub cost_per_km: f64,
}

/// Vehicle types
#[derive(Debug, Clone)]
pub enum VehicleType {
    Truck,
    Aircraft,
    Ship,
    Rail,
}

/// Shipment information
#[derive(Debug, Clone)]
pub struct Shipment {
    /// Shipment ID
    pub id: String,
    /// Origin location
    pub origin: String,
    /// Destination location
    pub destination: String,
    /// Items being shipped
    pub items: Vec<ShipmentItem>,
    /// Vehicle assigned
    pub vehicle_id: String,
    /// Departure time
    pub departure_time: f64,
    /// Estimated arrival time
    pub estimated_arrival: f64,
    /// Current status
    pub status: ShipmentStatus,
}

/// Item in a shipment
#[derive(Debug, Clone)]
pub struct ShipmentItem {
    /// Item name
    pub item: String,
    /// Quantity
    pub quantity: u32,
    /// Weight in kg
    pub weight_kg: f64,
}

/// Shipment status
#[derive(Debug, Clone, PartialEq)]
pub enum ShipmentStatus {
    /// Preparing for shipment
    Preparing,
    /// In transit
    InTransit,
    /// Delivered
    Delivered,
    /// Delayed
    Delayed,
    /// Lost/damaged
    Lost,
}

/// Transportation route
#[derive(Debug, Clone)]
pub struct TransportRoute {
    /// Route name
    pub name: String,
    /// Distance in km
    pub distance_km: f64,
    /// Estimated travel time in hours
    pub travel_time_hours: f64,
    /// Route difficulty/risk factor
    pub risk_factor: f64,
}

/// Storage system
#[derive(Debug, Clone)]
pub struct StorageSystem {
    /// Storage facilities
    facilities: Vec<StorageFacility>,
    /// Current inventory across all facilities
    inventory: HashMap<String, HashMap<String, u32>>, // facility -> item -> quantity
}

/// Storage facility
#[derive(Debug, Clone)]
pub struct StorageFacility {
    /// Facility ID
    pub id: String,
    /// Location
    pub location: String,
    /// Total capacity in cubic meters
    pub capacity_m3: f64,
    /// Current utilization
    pub utilization: f64,
    /// Security level
    pub security_level: SecurityLevel,
    /// Climate control available
    pub climate_controlled: bool,
}

/// Security levels for storage
#[derive(Debug, Clone)]
pub enum SecurityLevel {
    Low,
    Medium,
    High,
    Maximum,
}

/// Overall logistics status
#[derive(Debug, Clone)]
pub struct LogisticsStatus {
    /// Supply chain health (0.0 to 1.0)
    pub supply_chain_health: f64,
    /// Transportation efficiency (0.0 to 1.0)
    pub transportation_efficiency: f64,
    /// Storage utilization (0.0 to 1.0)
    pub storage_utilization: f64,
    /// Pending orders count
    pub pending_orders: u32,
    /// Active shipments count
    pub active_shipments: u32,
}

impl LogisticsSystem {
    /// Create a new logistics system
    pub fn new() -> Self {
        Self {
            supply_chain: SupplyChain::new(),
            transportation: TransportationSystem::new(),
            storage: StorageSystem::new(),
            status: LogisticsStatus::default(),
        }
    }

    /// Place a supply order
    pub fn place_order(&mut self, supplier: &str, items: Vec<OrderItem>) -> Result<String, String> {
        if let Some(supplier_info) = self.supply_chain.suppliers.get(supplier) {
            let order_id = format!("ORD-{}", self.supply_chain.orders.len() + 1);
            let total_cost = items.iter()
                .map(|item| item.quantity as f64 * item.unit_cost * supplier_info.cost_factor)
                .sum();
            
            let order = SupplyOrder {
                order_id: order_id.clone(),
                supplier: supplier.to_string(),
                items,
                order_date: 0.0, // Current time placeholder
                expected_delivery: supplier_info.lead_time_days,
                status: OrderStatus::Pending,
                total_cost,
            };
            
            self.supply_chain.orders.push(order);
            Ok(order_id)
        } else {
            Err(format!("Supplier {} not found", supplier))
        }
    }

    /// Schedule a shipment
    pub fn schedule_shipment(&mut self, origin: &str, destination: &str, items: Vec<ShipmentItem>) -> Result<String, String> {
        // Find available vehicle
        let vehicle = self.transportation.vehicles.iter()
            .find(|v| v.available && v.location == origin)
            .ok_or("No available vehicle at origin")?;
        
        let shipment_id = format!("SHIP-{}", self.transportation.shipments.len() + 1);
        
        // Calculate estimated arrival time
        let route_key = format!("{}-{}", origin, destination);
        let travel_time = self.transportation.routes.get(&route_key)
            .map(|route| route.travel_time_hours)
            .unwrap_or(24.0); // Default 24 hours
        
        let shipment = Shipment {
            id: shipment_id.clone(),
            origin: origin.to_string(),
            destination: destination.to_string(),
            items,
            vehicle_id: vehicle.id.clone(),
            departure_time: 0.0, // Current time placeholder
            estimated_arrival: travel_time,
            status: ShipmentStatus::Preparing,
        };
        
        self.transportation.shipments.push(shipment);
        Ok(shipment_id)
    }

    /// Check inventory at a facility
    pub fn check_inventory(&self, facility: &str, item: &str) -> u32 {
        self.storage.inventory.get(facility)
            .and_then(|facility_inventory| facility_inventory.get(item))
            .copied()
            .unwrap_or(0)
    }

    /// Transfer items between facilities
    pub fn transfer_items(&mut self, from: &str, to: &str, item: &str, quantity: u32) -> Result<(), String> {
        let available = self.check_inventory(from, item);
        if available < quantity {
            return Err(format!("Insufficient inventory: {} available, {} requested", available, quantity));
        }
        
        // Remove from source
        if let Some(from_inventory) = self.storage.inventory.get_mut(from) {
            if let Some(item_count) = from_inventory.get_mut(item) {
                *item_count -= quantity;
            }
        }
        
        // Add to destination
        let to_inventory = self.storage.inventory.entry(to.to_string()).or_insert_with(HashMap::new);
        *to_inventory.entry(item.to_string()).or_insert(0) += quantity;
        
        Ok(())
    }

    /// Get logistics status
    pub fn get_status(&self) -> &LogisticsStatus {
        &self.status
    }

    /// Update logistics status
    pub fn update_status(&mut self) {
        let pending_orders = self.supply_chain.orders.iter()
            .filter(|order| order.status == OrderStatus::Pending || order.status == OrderStatus::Confirmed)
            .count() as u32;
        
        let active_shipments = self.transportation.shipments.iter()
            .filter(|shipment| shipment.status == ShipmentStatus::InTransit || shipment.status == ShipmentStatus::Preparing)
            .count() as u32;
        
        // Calculate supply chain health based on order fulfillment
        let total_orders = self.supply_chain.orders.len() as f64;
        let delivered_orders = self.supply_chain.orders.iter()
            .filter(|order| order.status == OrderStatus::Delivered)
            .count() as f64;
        let supply_chain_health = if total_orders > 0.0 {
            delivered_orders / total_orders
        } else {
            1.0
        };
        
        // Calculate transportation efficiency
        let total_shipments = self.transportation.shipments.len() as f64;
        let successful_shipments = self.transportation.shipments.iter()
            .filter(|shipment| shipment.status == ShipmentStatus::Delivered)
            .count() as f64;
        let transportation_efficiency = if total_shipments > 0.0 {
            successful_shipments / total_shipments
        } else {
            1.0
        };
        
        // Calculate storage utilization
        let total_capacity: f64 = self.storage.facilities.iter()
            .map(|facility| facility.capacity_m3)
            .sum();
        let total_utilization: f64 = self.storage.facilities.iter()
            .map(|facility| facility.utilization * facility.capacity_m3)
            .sum();
        let storage_utilization = if total_capacity > 0.0 {
            total_utilization / total_capacity
        } else {
            0.0
        };
        
        self.status = LogisticsStatus {
            supply_chain_health,
            transportation_efficiency,
            storage_utilization,
            pending_orders,
            active_shipments,
        };
    }
}

impl SupplyChain {
    fn new() -> Self {
        Self {
            suppliers: HashMap::new(),
            orders: Vec::new(),
            lead_times: HashMap::new(),
        }
    }
}

impl TransportationSystem {
    fn new() -> Self {
        Self {
            vehicles: Vec::new(),
            shipments: Vec::new(),
            routes: HashMap::new(),
        }
    }
}

impl StorageSystem {
    fn new() -> Self {
        Self {
            facilities: Vec::new(),
            inventory: HashMap::new(),
        }
    }
}

impl Default for LogisticsStatus {
    fn default() -> Self {
        Self {
            supply_chain_health: 1.0,
            transportation_efficiency: 1.0,
            storage_utilization: 0.0,
            pending_orders: 0,
            active_shipments: 0,
        }
    }
}

impl Default for LogisticsSystem {
    fn default() -> Self {
        Self::new()
    }
}
