#![allow(clippy::needless_return)]
mod car;
mod engine;

/// Tick time
const TICK_RATE: usize = 60;
const DT: f64 = 1. / TICK_RATE as f64;

fn main() {
    let mut engine = engine::SimulationEngine::new(2, 1);

    println!("{:#?}", engine);

    // Seconds
    let run_length = 60;

    for tick in 0..run_length * TICK_RATE {
        println!("Time: {}", tick as f64 / TICK_RATE as f64);
        engine.tick();
    }

    println!("{:#?}", engine);
}
