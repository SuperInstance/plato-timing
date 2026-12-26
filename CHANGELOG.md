# Changelog

## 0.2.0

- `schedule_tminus` no longer panics, or never fires, when asked for more beats than fit before the next two downbeats.
- With a downbeat interval of 1, every beat is now a downbeat.
- Cadence timings use the real beat length. `Beat` has a new `duration` field.
- `TensorClock::new` returns a `Result` and refuses impossible settings; saved clocks are checked on load.
- The tempo starts inside the configured range.
- Licence field corrected to MIT, matching the LICENSE file.
