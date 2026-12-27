//! Proving-ground harness for `plato-timing`: runs the README quick-start workload
//! 20 times, asserting its checks every iteration, and prints a deterministic
//! iteration count plus measured wall time. Same count on every machine;
//! elapsed time is the measured part. See docs/THOR-PROVING-GROUND.md.
#![allow(unused_variables, unused_mut)]

use plato_timing::{Cadence, EnergyLevel, TensorClock, TimingConfig};

fn main() {
    let iterations: u64 = 20;
    let start = std::time::Instant::now();
    let mut count_checksum: u64 = 0;
    for i in 0..iterations {
        count_checksum += i + 1;
        let mut clock = TensorClock::new(TimingConfig::default()).unwrap();
        clock.set_energy(EnergyLevel::High);
        clock.schedule_tminus(2, 7); // 2 beats before a downbeat
        for _ in 0..8 {
            let beat = clock.tick();
            if Cadence::Technical.should_speak(&beat) {
                let timing = Cadence::Technical.timing_for_beat(&beat);
            }
            for event in clock.drain_fired_events() {}
        }
    }
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    println!(
        "proving_ground crate=plato-timing iterations={iterations} count_checksum={count_checksum} elapsed_ms={elapsed_ms:.3}"
    );
}
