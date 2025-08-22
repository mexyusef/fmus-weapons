//! Unit definitions and conversions

/// Length units
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LengthUnit {
    Millimeters,
    Centimeters,
    Meters,
    Kilometers,
    Inches,
    Feet,
    Yards,
    Miles,
}

/// Weight units
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WeightUnit {
    Grams,
    Kilograms,
    Pounds,
    Ounces,
}

/// Velocity units
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VelocityUnit {
    MetersPerSecond,
    KilometersPerHour,
    MilesPerHour,
    FeetPerSecond,
}

/// Energy units
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EnergyUnit {
    Joules,
    FootPounds,
    Calories,
}

/// Convert between length units
pub fn convert_length(value: f64, from: LengthUnit, to: LengthUnit) -> f64 {
    // Convert to meters first
    let meters = match from {
        LengthUnit::Millimeters => value / 1000.0,
        LengthUnit::Centimeters => value / 100.0,
        LengthUnit::Meters => value,
        LengthUnit::Kilometers => value * 1000.0,
        LengthUnit::Inches => value * 0.0254,
        LengthUnit::Feet => value * 0.3048,
        LengthUnit::Yards => value * 0.9144,
        LengthUnit::Miles => value * 1609.344,
    };

    // Convert from meters to target unit
    match to {
        LengthUnit::Millimeters => meters * 1000.0,
        LengthUnit::Centimeters => meters * 100.0,
        LengthUnit::Meters => meters,
        LengthUnit::Kilometers => meters / 1000.0,
        LengthUnit::Inches => meters / 0.0254,
        LengthUnit::Feet => meters / 0.3048,
        LengthUnit::Yards => meters / 0.9144,
        LengthUnit::Miles => meters / 1609.344,
    }
}

/// Convert between weight units
pub fn convert_weight(value: f64, from: WeightUnit, to: WeightUnit) -> f64 {
    // Convert to kilograms first
    let kg = match from {
        WeightUnit::Grams => value / 1000.0,
        WeightUnit::Kilograms => value,
        WeightUnit::Pounds => value * 0.453592,
        WeightUnit::Ounces => value * 0.0283495,
    };

    // Convert from kg to target unit
    match to {
        WeightUnit::Grams => kg * 1000.0,
        WeightUnit::Kilograms => kg,
        WeightUnit::Pounds => kg / 0.453592,
        WeightUnit::Ounces => kg / 0.0283495,
    }
}

/// Convert between velocity units
pub fn convert_velocity(value: f64, from: VelocityUnit, to: VelocityUnit) -> f64 {
    // Convert to m/s first
    let mps = match from {
        VelocityUnit::MetersPerSecond => value,
        VelocityUnit::KilometersPerHour => value / 3.6,
        VelocityUnit::MilesPerHour => value * 0.44704,
        VelocityUnit::FeetPerSecond => value * 0.3048,
    };

    // Convert from m/s to target unit
    match to {
        VelocityUnit::MetersPerSecond => mps,
        VelocityUnit::KilometersPerHour => mps * 3.6,
        VelocityUnit::MilesPerHour => mps / 0.44704,
        VelocityUnit::FeetPerSecond => mps / 0.3048,
    }
}
