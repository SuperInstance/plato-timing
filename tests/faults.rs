use plato_timing::*;

// Lets these tests compile whether `new` returns the clock or a Result.
trait Built {
    fn built(self) -> TensorClock;
    fn rejected(self) -> bool;
}
impl Built for TensorClock {
    fn built(self) -> TensorClock {
        self
    }
    fn rejected(self) -> bool {
        false
    }
}
impl<E: std::fmt::Debug> Built for Result<TensorClock, E> {
    fn built(self) -> TensorClock {
        self.unwrap()
    }
    fn rejected(self) -> bool {
        self.is_err()
    }
}

fn config(interval: u32) -> TimingConfig {
    TimingConfig {
        downbeat_interval: interval,
        ..Default::default()
    }
}

#[test]
fn tminus_longer_than_two_bars_does_not_panic() {
    let mut clock = TensorClock::new(config(1)).built();
    assert!(clock.schedule_tminus(8, 1).fire_at_beat > 0);
}

#[test]
fn tminus_matches_a_beat_by_beat_search() {
    let mut seed = 7u64;
    let mut next = move |m: u64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 33) % m
    };
    for _ in 0..2000 {
        let (interval, ticks, n) = (next(7) as u32 + 1, next(30), next(25) as u32);
        let mut clock = TensorClock::new(config(interval)).built();
        for _ in 0..ticks {
            clock.tick();
        }
        // Slow way: the first later beat that lies n beats before a downbeat.
        let expected = (ticks + 1..)
            .find(|fire| (fire + n as u64 - 1).is_multiple_of(interval as u64))
            .unwrap();
        let got = clock.schedule_tminus(n, 0).fire_at_beat;
        assert_eq!(got, expected, "interval {interval} ticks {ticks} n {n}");
    }
}

#[test]
fn every_beat_is_a_downbeat_when_the_interval_is_one() {
    let mut clock = TensorClock::new(config(1)).built();
    for _ in 0..5 {
        assert!(clock.tick().is_downbeat);
    }
}

#[test]
fn speech_duration_follows_the_tempo() {
    let mut clock = TensorClock::new(TimingConfig::default()).built();
    let beat = clock.tick();
    let got = Cadence::Technical.timing_for_beat(&beat).duration;
    assert!((got - 0.8 * clock.beat_duration()).abs() < 1e-9, "{got}");
}

#[test]
fn impossible_settings_are_rejected() {
    for bad in [
        config(0),
        TimingConfig {
            bpm_min: 0.0,
            ..Default::default()
        },
        TimingConfig {
            bpm_min: 130.0,
            ..Default::default()
        },
        TimingConfig {
            bpm_max: f64::NAN,
            ..Default::default()
        },
        TimingConfig {
            swing_factor: 2.0,
            ..Default::default()
        },
    ] {
        assert!(TensorClock::new(bad.clone()).rejected(), "{bad:?}");
    }
}

#[test]
fn tempo_starts_inside_the_configured_range() {
    let clock = TensorClock::new(TimingConfig {
        bpm_max: 70.0,
        ..Default::default()
    })
    .built();
    assert!(clock.bpm() <= 70.0);
}

#[test]
fn a_saved_clock_with_impossible_settings_does_not_load() {
    let clock = TensorClock::new(TimingConfig::default()).built();
    let saved = serde_json::to_string(&clock)
        .unwrap()
        .replace("\"downbeat_interval\":4", "\"downbeat_interval\":0");
    assert!(serde_json::from_str::<TensorClock>(&saved).is_err());
}
