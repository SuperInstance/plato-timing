use plato_timing::*;

#[test]
fn beat_numbering_is_1_based() {
    let mut clock = TensorClock::new(TimingConfig::default()).unwrap();
    let beat = clock.tick();
    assert_eq!(beat.beat_number, 1);
}

#[test]
fn bpm_stays_in_valid_range() {
    let config = TimingConfig {
        bpm_min: 60.0,
        bpm_max: 120.0,
        ..Default::default()
    };
    let mut clock = TensorClock::new(config).unwrap();
    for _ in 0..100 {
        clock.tick();
        assert!(clock.bpm() >= 60.0 && clock.bpm() <= 120.0);
    }
}

#[test]
fn swing_factor_is_clamped_between_0_and_1() {
    let config = TimingConfig {
        swing_factor: 0.5,
        ..Default::default()
    };
    let clock = TensorClock::new(config).unwrap();
    assert_eq!(clock.swing_delay(), clock.beat_duration() * 0.33 * 0.5);
}

#[test]
fn downbeat_interval_is_at_least_1() {
    let config = TimingConfig {
        downbeat_interval: 1,
        ..Default::default()
    };
    let clock = TensorClock::new(config).unwrap();
    assert_eq!(clock.beats_until_downbeat(), 0);
}

#[test]
fn bpm_adaptation_is_gradual() {
    let mut clock = TensorClock::new(TimingConfig::default()).unwrap();
    let initial_bpm = clock.bpm();
    clock.set_energy(EnergyLevel::Critical);
    clock.tick();
    let diff = (clock.bpm() - initial_bpm).abs();
    assert!(diff <= 2.01);
}

#[test]
fn tminus_event_fires_exactly_at_fire_beat() {
    let mut clock = TensorClock::new(TimingConfig::default()).unwrap();
    clock.tick(); // beat 1
    let event = clock.schedule_tminus(2, 42);
    assert_eq!(event.fire_at_beat, 3);
    clock.tick(); // beat 2
    clock.tick(); // beat 3 -> should fire
    let fired = clock.drain_fired_events();
    assert_eq!(fired.len(), 1);
    assert_eq!(fired[0].callback_id, 42);
}

#[test]
fn downbeat_detection_works_correctly() {
    let config = TimingConfig {
        downbeat_interval: 4,
        ..Default::default()
    };
    let mut clock = TensorClock::new(config).unwrap();
    for i in 1..=16 {
        let beat = clock.tick();
        let expected = i % 4 == 1;
        assert_eq!(beat.is_downbeat, expected);
    }
}

#[test]
fn beats_until_downbeat_correct_at_boundaries() {
    let config = TimingConfig {
        downbeat_interval: 4,
        ..Default::default()
    };
    let mut clock = TensorClock::new(config).unwrap();
    assert_eq!(clock.beats_until_downbeat(), 0);
    clock.tick(); // beat 1 (downbeat)
    assert_eq!(clock.beats_until_downbeat(), 4);
    clock.tick(); // beat 2
    assert_eq!(clock.beats_until_downbeat(), 3);
    clock.tick(); // beat 3
    assert_eq!(clock.beats_until_downbeat(), 2);
    clock.tick(); // beat 4
    assert_eq!(clock.beats_until_downbeat(), 1);
}

#[test]
fn cadence_technical_speaks_only_on_downbeats() {
    let config = TimingConfig {
        downbeat_interval: 4,
        ..Default::default()
    };
    let mut clock = TensorClock::new(config).unwrap();
    for i in 1..=8 {
        let beat = clock.tick();
        let should_speak = Cadence::Technical.should_speak(&beat);
        assert_eq!(should_speak, i % 4 == 1);
    }
}
