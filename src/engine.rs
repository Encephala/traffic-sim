use rand::RngExt;

use super::car::Car;

#[derive(Debug)]
pub struct SimulationEngine {
    cars: Vec<Car>,
}

impl SimulationEngine {
    pub fn new(n_cars: usize, n_lanes: usize) -> Self {
        let mut rng = rand::rng();

        let mut cars = vec![];

        for i in 0..n_cars {
            let preferred_speed = rng.random_range(80_f64..120_f64);

            cars.push(Car {
                id: i,
                preferred_speed,
                lane: rng.random_range(0..n_lanes),
                position: rng.random_range(0_f64..50_f64),
                current_speed: preferred_speed,
            })
        }

        return Self { cars };
    }

    pub fn tick(&mut self) {
        let intents = self
            .cars
            .iter()
            .map(|car| car.plan(self))
            .collect::<Vec<_>>();

        for (car, intent) in self.cars.iter_mut().zip(intents) {
            car.update(intent);
        }
    }

    pub fn car_in_front(&self, car: &Car) -> Option<&Car> {
        let mut all_cars_in_front = self
            .cars
            .iter()
            .filter(|other| other.lane == car.lane)
            .filter(|other| other.position > car.position)
            .collect::<Vec<_>>();

        all_cars_in_front.sort_by(|car, other| car.position.partial_cmp(&other.position).unwrap());

        return all_cars_in_front.first().copied();
    }
}
