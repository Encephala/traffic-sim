use super::engine::SimulationEngine;

use super::DT;

/// Maximum car acceleration in km/h / s
const CAR_ACCELERATION_MAX: f64 = 5_f64 * 3.6; // Approx 0.5g

// Minimum following distance in meters
const CAR_MINIMUM_FOLLOWING_DISTANCE: f64 = 70_f64;

#[derive(Debug)]
pub struct Car {
    pub id: usize,
    pub preferred_speed: f64,

    pub lane: usize,
    pub position: f64,

    /// Speed in km/h
    pub current_speed: f64,
}

impl Car {
    pub fn plan(&self, engine: &SimulationEngine) -> Intent {
        let next_car = engine.car_in_front(self);

        if let Some(next_car) = next_car
            && next_car.position - self.position < CAR_MINIMUM_FOLLOWING_DISTANCE
            && self.current_speed > next_car.current_speed - 20_f64
        {
            println!(
                "Car {} decelarating at {} (dist {}, next speed {})",
                self.id,
                self.current_speed,
                next_car.position - self.position,
                next_car.current_speed
            );
            return Intent::Accelerate {
                speed_change: -(CAR_ACCELERATION_MAX * DT)
                    .min(self.current_speed - (next_car.current_speed - 20_f64)),
            };
        }

        if self.current_speed < self.preferred_speed {
            println!("Car {} accelerating at {}", self.id, self.current_speed);
            return Intent::Accelerate {
                speed_change: (CAR_ACCELERATION_MAX * DT)
                    .min(self.preferred_speed - self.current_speed),
            };
        } else if self.current_speed > self.preferred_speed {
            return Intent::Accelerate {
                speed_change: -(CAR_ACCELERATION_MAX * DT)
                    .min(self.current_speed - self.preferred_speed),
            };
        }

        return Intent::None;
    }

    pub fn update(&mut self, intent: Intent) {
        match intent {
            Intent::None => {}
            Intent::Accelerate { speed_change } => {
                self.current_speed = (self.current_speed + speed_change).max(0_f64)
            }
        }

        self.position += self.current_speed / 3.6 * DT;
    }
}

#[derive(Debug)]
pub enum Intent {
    None,
    Accelerate { speed_change: f64 },
}
