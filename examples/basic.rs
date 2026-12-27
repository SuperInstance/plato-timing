//! Basic example for `plato-timing`, from the README quick-start (verified as a doctest where the crate includes it).
#![allow(unused_variables, unused_mut)]

use plato_timing::{Cadence, EnergyLevel, TensorClock, TimingConfig};

fn main() {
    let mut clock = TensorClock::new(TimingConfig::default()).unwrap();
    clock.set_energy(EnergyLevel::High);
    clock.schedule_tminus(2, 7); // 2 beats before a downbeat
    for _ in 0..8 {
        let beat = clock.tick();
        if Cadence::Technical.should_speak(&beat) {
            let timing = Cadence::Technical.timing_for_beat(&beat);
            println!(
                "beat {}: speak for {:.2} s",
                beat.beat_number, timing.duration
            );
        }
        for event in clock.drain_fired_events() {
            println!("event {} fired", event.callback_id);
        }
    }
}
