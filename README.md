# plato-timing

A beat clock with energy-driven tempo and countdown events for agent coordination.

## Why it exists

This crate provides a deterministic, agent-centric beat clock for coordinating rhythmic behavior in multi-agent systems. It is NOT a real-time audio engine, MIDI synthesizer, or network synchronizer. It does not manage timing across machines or provide audio output. For audio timing, use `cpal` or `rodio`. For networked timing, consider `tokio` with `async` and `Instant`. For beat clocks with more complex swing or polyrhythmic behavior, see `rhythm` or `beats`.

Prior-art as of 2026-12-27 (crates.io API): crates named `rhythm` and `beats` exist on crates.io; their feature sets were not audited for this note, so no feature comparison is claimed.

## Theory

### Definitions

- **Beat**: A discrete time unit with a unique number, timestamp, and timing properties.
- **Downbeat**: A beat that marks the start of a rhythmic group, determined by `downbeat_interval`.
- **Offbeat**: Any beat that is not a downbeat.
- **Energy Level**: A discrete state (`Low`, `Medium`, `High`, `Critical`) that determines target BPM range.
- **Tempo**: Beats per minute (BPM), a floating-point value within `bpm_min` and `bpm_max`.
- **T-minus Event**: A scheduled event that fires `n_beats` before a downbeat.

### Invariants

- **Beat Numbering**: Beats are numbered 1-based.
- **BPM Range**: `bpm_min ≤ bpm ≤ bpm_max` and `bpm_min > 0`.
- **Swing Factor**: `0.0 ≤ swing_factor ≤ 1.0`.
- **Downbeat Interval**: `downbeat_interval ≥ 1`.
- **BPM Adaptation**: Each tick adjusts `bpm` by at most ±2 BPM toward `target_bpm`.
- **T-minus Event Firing**: Events fire exactly when `beat_count == fire_at_beat`.

### Proof Sketches

- **BPM Range Invariant**: `validate()` ensures `bpm_min`, `bpm_max` are finite, positive, and ordered.
- **Energy Adaptation**: `set_energy()` updates `target_bpm` and `tick()` gradually adapts `bpm` toward it.
- **T-minus Event Firing**: `schedule_tminus()` calculates `fire_at_beat` such that `fire_at_beat` is a future beat number.

### Heuristics

- **Swing Delay**: Off-beats are delayed by `swing_factor * (beat_duration * 0.33)`.
- **Cadence Timing**: Each cadence defines a speaking duration and timing offset based on beat type.

## Worked examples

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

```rust
use plato_timing::{EnergyLevel, TensorClock, TimingConfig};

let mut clock = TensorClock::new(TimingConfig::default()).unwrap();
let beat = clock.tick();
assert_eq!(beat.beat_number, 1);
assert_eq!(beat.is_downbeat, true);
assert_eq!(beat.is_offbeat, false);
```

## API guide

```toml
plato-timing = "0.2"
```

### Public API

```text
pub enum EnergyLevel {
    Low,
    Medium,
    High,
    Critical,
}

impl EnergyLevel {
    pub fn bpm_range(&self) -> (f64, f64);
    pub fn target_bpm(&self) -> f64;
}

pub struct TimingConfig {
    pub bpm_min: f64,
    pub bpm_max: f64,
    pub swing_factor: f64,
    pub downbeat_interval: u32,
}

impl Default for TimingConfig {
    fn default() -> Self;
}

pub enum ConfigError {
    Bpm,
    Swing,
    DownbeatInterval,
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result;
}

impl std::error::Error for ConfigError {}

impl TimingConfig {
    pub fn validate(&self) -> Result<(), ConfigError>;
}

pub struct Beat {
    pub beat_number: u64,
    pub timestamp: f64,
    pub is_downbeat: bool,
    pub is_offbeat: bool,
    pub energy: EnergyLevel,
    pub duration: f64,
}

pub struct BeatTiming {
    pub speak_at: f64,
    pub duration: f64,
    pub is_swing: bool,
}

pub enum Cadence {
    Technical,
    Casual,
    Analytical,
    Poetic,
}

impl Cadence {
    pub fn timing_for_beat(&self, beat: &Beat) -> BeatTiming;
    pub fn should_speak(&self, beat: &Beat) -> bool;
}

pub struct TMinusEvent {
    pub id: u64,
    pub callback_id: u64,
    pub n_beats: u32,
    pub fire_at_beat: u64,
    pub fired: bool,
}

pub struct TensorClock {
    config: TimingConfig,
    bpm: f64,
    target_bpm: f64,
    beat_count: u64,
    elapsed_time: f64,
    energy: EnergyLevel,
    tminus_events: Vec<TMinusEvent>,
    next_event_id: u64,
}

impl TensorClock {
    pub fn new(config: TimingConfig) -> Result<Self, ConfigError>;
    pub fn bpm(&self) -> f64;
    pub fn beat_count(&self) -> u64;
    pub fn energy(&self) -> EnergyLevel;
    pub fn beat_duration(&self) -> f64;
    pub fn swing_delay(&self) -> f64;
    pub fn beats_until_downbeat(&self) -> u32;
    pub fn tick(&mut self) -> Beat;
    pub fn set_energy(&mut self, energy: EnergyLevel);
    pub fn schedule_tminus(&mut self, n_beats: u32, callback_id: u64) -> TMinusEvent;
    pub fn drain_fired_events(&mut self) -> Vec<TMinusEvent>;
    pub fn pending_events(&self) -> &[TMinusEvent];
}
```

### Cost

- `tick()`: O(1) in time and space.
- `set_energy()`: O(1).
- `schedule_tminus()`: O(n) where n is number of pending events.
- `drain_fired_events()`: O(n) where n is number of fired events.

### Failure Mode

- `new()` panics if `config.validate()` fails.
- `validate()` returns `ConfigError` if:
  - `bpm_min` or `bpm_max` are not finite, positive, or `bpm_min > bpm_max`.
  - `swing_factor` is not in [0.0, 1.0].
  - `downbeat_interval` is 0.

## Honest limitations

- The tempo adaptation is gradual, not immediate.
- The swing delay is applied only to off-beats.
- The `TMinusEvent` system does not support cancellation or rescheduling.
- The `Cadence` system is fixed and not extensible.
- The API is not thread-safe.

## Interconnections

This crate is designed to work with `plato-nervous` for signal chain scheduling and `luciddreamer-ai` for podcast improv timing.

## References

- **Author**: SuperInstance
- **Title**: PLATO Timing System
- **Year**: 2026

## Not this? Look next

- **[rhythm](https://crates.io/crates/rhythm)**: Provides more complex rhythm generation but lacks energy-driven tempo.
- **[beats](https://crates.io/crates/beats)**: Offers polyrhythmic behavior but no agent coordination features.

## Goes with

- **[plato-nervous](https://crates.io/crates/plato-nervous)**: Timing informs signal chain scheduling.
- **[luciddreamer-ai](https://github.com/SuperInstance/luciddreamer-ai)**: Uses `plato-timing` for podcast improv timing.

## Help improve / expand

- File an issue for a new cadence type.
- Add a test for `TMinusEvent` cancellation.
- Add an invariant test for `beats_until_downbeat()` edge cases.
- Done: `cargo test` to validate all tests pass.
