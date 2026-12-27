# plato-timing

A beat clock for PLATO room agent coordination.

## What It Does

`TensorClock` counts beats. Each `tick()` advances one beat, moves the tempo up to 2 BPM toward the target for the current energy level, and marks downbeats. You can schedule a countdown event some beats before a downbeat, and four speaking cadences say when to talk and for how long.

The clock does not run by itself: you call `tick()`. It does not speak MIDI and does not synchronize machines.

```rust
use plato_timing::{Cadence, EnergyLevel, TensorClock, TimingConfig};

let mut clock = TensorClock::new(TimingConfig::default()).unwrap();
clock.set_energy(EnergyLevel::High);
clock.schedule_tminus(2, 7); // 2 beats before a downbeat
for _ in 0..8 {
    let beat = clock.tick();
    if Cadence::Technical.should_speak(&beat) {
        let timing = Cadence::Technical.timing_for_beat(&beat);
        println!("beat {}: speak for {:.2} s", beat.beat_number, timing.duration);
    }
    for event in clock.drain_fired_events() {
        println!("event {} fired", event.callback_id);
    }
}
```

## Ecosystem

- **[plato-nervous](https://github.com/SuperInstance/plato-nervous)** — Related (timing may inform signal chain scheduling)
- Used externally by [luciddreamer-ai](https://github.com/SuperInstance/luciddreamer-ai) for podcast improv timing

This crate is standalone within the PLATO ecosystem — no internal PLATO dependencies.

See [DEPENDENCIES.md](./DEPENDENCIES.md) for the full dependency map.

## Installation

```toml
[dependencies]
plato-timing = "0.2"
```

## Example

See [`examples/basic.rs`](examples/basic.rs) for the smallest working use:

```sh
cargo run --example basic
```

## Limitations

This is a 0.x research-grade crate: the API may change between minor versions, and it has not been independently audited. Where results are numerical, they are computed in floating point with tolerances, so validate against your own references before relying on them in production.

## Links

- API docs: https://docs.rs/plato-timing
- crates.io: https://crates.io/crates/plato-timing
- Sibling crate: [plato-midi-bridge](https://crates.io/crates/plato-midi-bridge)
- Sibling crate: [plato-runtime-kernel](https://crates.io/crates/plato-runtime-kernel)
- Sibling crate: [plato-tile-room-bridge](https://crates.io/crates/plato-tile-room-bridge)
- Sibling crate: [plato-fleet-graph](https://crates.io/crates/plato-fleet-graph)

## License

MIT
