//! Trajectory calculation

/// Trajectory point
#[derive(Debug, Clone)]
pub struct TrajectoryPoint {
    pub time_s: f64,
    pub position_x_m: f64,
    pub position_y_m: f64,
    pub position_z_m: f64,
    pub velocity_x_mps: f64,
    pub velocity_y_mps: f64,
    pub velocity_z_mps: f64,
}

/// Trajectory calculator
#[derive(Debug, Clone)]
pub struct TrajectoryCalculator {
    pub gravity: f64,
    pub air_resistance: f64,
}

impl TrajectoryCalculator {
    pub fn new() -> Self {
        Self {
            gravity: 9.81,
            air_resistance: 0.001,
        }
    }

    pub fn calculate(&self, initial_velocity: f64, angle_deg: f64) -> Vec<TrajectoryPoint> {
        let mut points = Vec::new();
        let angle_rad = angle_deg.to_radians();
        let vx0 = initial_velocity * angle_rad.cos();
        let vy0 = initial_velocity * angle_rad.sin();
        
        let mut t = 0.0;
        let dt = 0.01;
        
        while t < 10.0 { // Max 10 seconds
            let x = vx0 * t;
            let y = vy0 * t - 0.5 * self.gravity * t * t;
            
            if y < 0.0 { break; }
            
            points.push(TrajectoryPoint {
                time_s: t,
                position_x_m: x,
                position_y_m: y,
                position_z_m: 0.0,
                velocity_x_mps: vx0,
                velocity_y_mps: vy0 - self.gravity * t,
                velocity_z_mps: 0.0,
            });
            
            t += dt;
        }
        
        points
    }
}

impl Default for TrajectoryCalculator {
    fn default() -> Self {
        Self::new()
    }
}
