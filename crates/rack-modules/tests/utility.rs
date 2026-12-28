//! The small modules between the big ones: noise, random steps, scales, rhythms.

mod rig;
use rig::*;

#[test]
fn noise_is_loud_and_two_of_them_differ() {
    let mut rig = Rig::default();
    let (one, two) = (rig.add("noise", &[]), rig.add("noise", &[]));
    let (left, right) = rig.probe((one, "out"), Some((two, "out"))).both(200);
    assert!(peak(&left) > 4.5 && peak(&left) <= 5.001);
    // the product of unrelated signals has a mean near 0; of equal ones, 25 / 3
    let product: f32 = left.iter().zip(&right).map(|(left, right)| left * right).sum();
    assert!((product / left.len() as f32).abs() < 0.5);
}

#[test]
fn dark_noise_changes_slowly() {
    let roughness = |color: f32| {
        let mut rig = Rig::default();
        let noise = rig.add("noise", &[("color", color)]);
        let signal = rig.probe((noise, "out"), None).play(200);
        signal.windows(2).map(|pair| (pair[1] - pair[0]).abs()).sum::<f32>()
    };
    assert!(roughness(80.0) < roughness(0.0) / 10.0);
}

#[test]
fn sample_and_hold_only_changes_at_a_trigger() {
    let mut rig = Rig::default();
    let noise = rig.add("noise", &[]);
    // 8 pulses in a second, the first one at once
    let clock = rig.add("clock", &[("tempo", 240.0)]);
    let hold = rig.add("sample-hold", &[]);
    rig.connect((noise, "out"), (hold, "in"));
    rig.connect((clock, "clock"), (hold, "trigger"));
    let signal = rig.probe((hold, "out"), None).play(990);
    let changes = signal.windows(2).filter(|pair| pair[0] != pair[1]).count();
    assert!((7..=8).contains(&changes), "{changes}");
}

#[test]
fn offset_scales_turns_and_shifts() {
    let mut rig = Rig::default();
    let balcony = rig.add("balcony", &[("switch1", 1.0)]);
    let offset = rig.add("offset", &[("amount", -40.0), ("offset", 3.0)]);
    let alone = rig.add("offset", &[("offset", -1.5)]);
    rig.connect((balcony, "switch1"), (offset, "in"));
    let (scaled, constant) = rig.probe((offset, "out"), Some((alone, "out"))).both(200);
    assert_near(*scaled.last().unwrap(), 1.0);
    assert_near(*constant.last().unwrap(), -1.5);
}

/// The note that comes out of a quantizer, in semitones.
fn quantized(semitones: f32, scale: f32, root: f32) -> f32 {
    let mut rig = Rig::default();
    let source = rig.add("offset", &[("offset", semitones / 12.0)]);
    let quantizer = rig.add("quantizer", &[("scale", scale), ("root", root)]);
    rig.connect((source, "out"), (quantizer, "in"));
    rig.probe((quantizer, "out"), None).after(300) * 12.0
}

#[test]
fn the_quantizer_finds_the_nearest_note() {
    let (chromatic, major, minor_pentatonic) = (0.0, 1.0, 4.0);
    for (semitones, scale, root, expected) in [
        (0.3, chromatic, 0.0, 0.0),
        (6.7, chromatic, 0.0, 7.0),
        (5.8, major, 0.0, 5.0),
        (6.3, major, 0.0, 7.0),
        // up to the root of the next octave
        (11.7, major, 0.0, 12.0),
        (-0.8, major, 0.0, -1.0),
        (-13.2, major, 0.0, -13.0),
        // D major has F# and C#
        (5.8, major, 2.0, 6.0),
        (0.4, major, 2.0, 1.0),
        (1.2, minor_pentatonic, 0.0, 0.0),
        (8.8, minor_pentatonic, 0.0, 10.0),
    ] {
        let note = quantized(semitones, scale, root);
        assert!((note - expected).abs() < 0.01, "{semitones}: {note}, not {expected}");
    }
}

#[test]
fn a_voltage_between_two_notes_does_not_flutter() {
    let mut rig = Rig::default();
    // around half a semitone, 0.05 semitones up and down
    let noise = rig.add("noise", &[]);
    let source = rig.add("offset", &[("amount", 0.08), ("offset", 0.5 / 12.0)]);
    let quantizer = rig.add("quantizer", &[("scale", 0.0)]);
    rig.connect((noise, "out"), (source, "in"));
    rig.connect((source, "out"), (quantizer, "in"));
    let mut playing = rig.probe((quantizer, "out"), None);
    playing.play(300);
    let signal = playing.play(200);
    assert_eq!(signal.iter().filter(|volts| **volts != signal[0]).count(), 0);
}

#[test]
fn a_glide_takes_its_time_and_arrives() {
    let mut rig = Rig::default();
    let balcony = rig.add("balcony", &[]);
    let glide = rig.add("glide", &[("time", 200.0)]);
    rig.connect((balcony, "switch1"), (glide, "in"));
    let mut playing = rig.probe((glide, "out"), None);
    playing.play(10);
    playing.0.set_param(balcony, "switch1", 1.0);
    // half of the time is 90 % of the way
    let half = playing.after(100);
    assert!((half - 4.5).abs() < 0.05, "{half}");
    assert!((playing.after(100) - 4.95).abs() < 0.02);
    assert!((playing.after(1000) - 5.0).abs() < 1e-4);
}

#[test]
fn the_first_note_does_not_glide() {
    let mut rig = Rig::default();
    let source = rig.add("balcony", &[("switch1", 1.0)]);
    let glide = rig.add("glide", &[("time", 5000.0)]);
    rig.connect((source, "switch1"), (glide, "in"));
    assert_near(rig.probe((glide, "out"), None).after(1), 5.0);
}

#[test]
fn folding_adds_harmonics_and_stays_in_range() {
    let crossings = |fold: f32, cv: bool| {
        let mut rig = Rig::default();
        let vco = rig.add("vco", &[("wave", 3.0)]);
        let folder = rig.add("folder", &[("fold", fold)]);
        rig.connect((vco, "out"), (folder, "in"));
        if cv {
            let balcony = rig.add("balcony", &[("switch1", 1.0)]);
            rig.connect((balcony, "switch1"), (folder, "cv"));
        }
        let mut playing = rig.probe((folder, "out"), None);
        playing.play(100);
        let signal = playing.play(500);
        assert!(peak(&signal) <= 5.001);
        rises(&signal, 0.0)
    };
    let plain = crossings(0.0, false);
    assert!(plain.abs_diff(131) <= 1, "{plain}");
    assert!(crossings(100.0, false) > 3 * plain);
    assert_eq!(crossings(0.0, true), crossings(100.0, false));
}

#[test]
fn the_divider_counts_from_the_first_pulse() {
    let pulses = |socket: &str| {
        let mut rig = Rig::default();
        // 32 pulses in 2 s
        let clock = rig.add("clock", &[("tempo", 240.0), ("beat", 2.0)]);
        let divider = rig.add("divider", &[]);
        rig.connect((clock, "clock"), (divider, "clock"));
        let gate = rig.probe((divider, socket), None).play(1990);
        // the first pulse may start at the first sample, where there is no rise to count
        assert!(gate[480] > 4.9, "{socket}");
        rises(&gate[480..], 2.5) + 1
    };
    assert_eq!(["div2", "div4", "div8", "div16"].map(pulses), [16, 8, 4, 2]);
}

/// Which steps play, in two rounds.
fn rhythm(steps: f32, hits: f32, rotate: f32) -> String {
    let mut rig = Rig::default();
    // 125 ms for each step
    let clock = rig.add("clock", &[("tempo", 120.0), ("beat", 2.0)]);
    let euclid = rig.add("euclid", &[("steps", steps), ("hits", hits), ("rotate", rotate)]);
    rig.connect((clock, "clock"), (euclid, "clock"));
    let gate = rig.probe((euclid, "out"), None).play(125 * 2 * steps as usize);
    let step = |step: usize| if gate[step * 6000 + 1500] > 2.5 { 'x' } else { '.' };
    (0..2 * steps as usize).map(step).collect()
}

#[test]
fn euclid_spreads_the_hits() {
    assert_eq!(rhythm(8.0, 3.0, 0.0), "x..x..x.x..x..x.");
    assert_eq!(rhythm(8.0, 3.0, 3.0), "x..x.x..x..x.x..");
    assert_eq!(rhythm(4.0, 1.0, 0.0), "x...x...");
    assert_eq!(rhythm(3.0, 0.0, 0.0), "......");
    // more hits than steps is every step
    assert_eq!(rhythm(3.0, 16.0, 0.0), "xxxxxx");
}
