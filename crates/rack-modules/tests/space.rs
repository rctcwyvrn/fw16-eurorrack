//! Echo and reverb.

mod rig;
use rig::*;

/// A pulse of 10 ms into an effect, and what comes out in the next `ms`.
fn ring(kind: &str, params: &[(&str, f32)], out: &str, ms: usize) -> Vec<f32> {
    let mut rig = Rig::default();
    let balcony = rig.add("balcony", &[]);
    let effect = rig.add(kind, params);
    rig.connect((balcony, "switch1"), (effect, "in"));
    let mut playing = rig.probe((effect, out), None);
    playing.play(100);
    playing.0.set_param(balcony, "switch1", 1.0);
    let mut signal = playing.play(10);
    playing.0.set_param(balcony, "switch1", 0.0);
    signal.extend(playing.play(ms));
    signal
}

/// The peak around a time in ms.
fn around(signal: &[f32], ms: usize) -> f32 {
    peak(&signal[(ms - 5) * 48..(ms + 15) * 48])
}

#[test]
fn echoes_come_at_their_time_and_fade() {
    let knobs = [("time", 200.0), ("feedback", 50.0), ("tone", 100.0), ("mix", 100.0)];
    let signal = ring("echo", &knobs, "out", 700);
    assert!(peak(&signal[..190 * 48]) < 0.001);
    let echoes = [200, 400, 600].map(|ms| around(&signal, ms));
    assert!((echoes[0] - 5.0).abs() < 0.1, "{echoes:?}");
    assert!((echoes[1] - 2.5).abs() < 0.2, "{echoes:?}");
    assert!((echoes[2] - 1.25).abs() < 0.2, "{echoes:?}");
    assert!(peak(&signal[230 * 48..390 * 48]) < 0.01);
}

#[test]
fn a_new_patch_starts_at_its_time() {
    let mut rig = Rig::default();
    let vco = rig.add("vco", &[]);
    let echo = rig.add("echo", &[("time", 1500.0), ("mix", 100.0)]);
    rig.connect((vco, "out"), (echo, "in"));
    let signal = rig.probe((echo, "out"), None).play(1600);
    // the mix knob settles in the first 100 ms
    let start = signal[4800..].iter().position(|volts| volts.abs() > 0.5).unwrap() + 4800;
    assert!((start / 48).abs_diff(1500) <= 1, "{start}");
}

#[test]
fn a_dry_effect_changes_nothing() {
    for (kind, out) in [("echo", "out"), ("reverb", "right")] {
        let signal = ring(kind, &[("mix", 0.0)], out, 500);
        assert_near(peak(&signal[..400]), 5.0);
        assert_near(peak(&signal[20 * 48..]), 0.0);
    }
}

#[test]
fn full_feedback_stays_in_range() {
    let mut rig = Rig::default();
    let vco = rig.add("vco", &[]);
    let echo = rig.add("echo", &[("feedback", 100.0), ("time", 50.0), ("mix", 100.0)]);
    rig.connect((vco, "out"), (echo, "in"));
    let mut playing = rig.probe((echo, "out"), None);
    playing.play(5000);
    let level = peak(&playing.play(1000));
    assert!(level > 5.0 && level <= 20.01, "{level}");
}

#[test]
fn an_echo_follows_a_clock_and_its_knob_after_the_clock_stops() {
    let mut rig = Rig::default();
    let balcony = rig.add("balcony", &[]);
    // sixteenths of 125 ms
    let clock = rig.add("clock", &[("tempo", 120.0), ("beat", 2.0)]);
    let echo = rig.add("echo", &[("time", 600.0), ("feedback", 0.0), ("mix", 100.0)]);
    rig.connect((balcony, "switch1"), (echo, "in"));
    rig.connect((clock, "clock"), (echo, "clock"));
    let mut playing = rig.probe((echo, "out"), None);
    let first_echo = |playing: &mut Playing| {
        // the tape needs a moment to slide to a new time
        playing.play(3000);
        playing.0.set_param(balcony, "switch1", 1.0);
        let mut signal = playing.play(10);
        playing.0.set_param(balcony, "switch1", 0.0);
        signal.extend(playing.play(900));
        signal.iter().position(|volts| *volts > 2.5).unwrap() / 48
    };
    assert!(first_echo(&mut playing).abs_diff(375) <= 1);
    playing.0.set_param(clock, "run", 0.0);
    playing.play(4000);
    assert!(first_echo(&mut playing).abs_diff(600) <= 1);
}

#[test]
fn a_reverb_rings_as_long_as_its_decay() {
    let level = |decay: f32, ms: usize| {
        let signal = ring("reverb", &[("decay", decay), ("mix", 100.0)], "left", ms + 100);
        peak(&signal[ms * 48..])
    };
    assert!(level(4.0, 1000) > 0.02);
    assert!(level(0.3, 1000) < level(4.0, 1000) / 20.0);
}

#[test]
fn a_reverb_is_stereo() {
    let left = ring("reverb", &[("mix", 100.0)], "left", 300);
    let right = ring("reverb", &[("mix", 100.0)], "right", 300);
    let difference = left.iter().zip(&right).map(|(left, right)| (left - right).abs());
    assert!(difference.fold(0.0, f32::max) > 0.1);
}

/// Numbers near 0 are very slow on a computer's processor, and a tail is full of them.
#[test]
fn the_end_of_a_tail_is_silent_but_not_slow() {
    let echo = [("time", 10.0), ("feedback", 20.0), ("mix", 100.0)];
    let reverb = [("decay", 0.1), ("size", 0.0), ("mix", 100.0)];
    for (kind, params, out) in [("echo", &echo, "out"), ("reverb", &reverb, "left")] {
        let signal = ring(kind, params, out, 3000);
        let end = &signal[2000 * 48..];
        assert!(peak(end) < 1e-6, "{kind}");
        assert!(end.iter().all(|volts| !volts.is_subnormal()), "{kind}");
        assert!(end.iter().any(|volts| *volts != 0.0), "{kind}");
    }
}
