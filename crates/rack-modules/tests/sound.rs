//! Patches of the real modules, rendered without a sound card.

use rack_graph::{BLOCK, Engine, Patch};
use rack_modules::CATALOG;

const SAMPLE_RATE: usize = 48_000;

/// One second of the left channel, after 100 ms for the knobs to settle.
fn render(patch: &Patch) -> Vec<f32> {
    let mut engine = Engine::new(patch, CATALOG, SAMPLE_RATE as f32).unwrap();
    let (mut left, mut right) = ([0.0; BLOCK], [0.0; BLOCK]);
    let mut sound = Vec::new();
    while sound.len() < SAMPLE_RATE * 11 / 10 {
        engine.process(&mut left, &mut right);
        sound.extend_from_slice(&left);
    }
    sound.split_off(SAMPLE_RATE / 10)
}

fn set(patch: &mut Patch, module: u16, key: &str, value: f32) {
    let entry = patch.modules.iter_mut().find(|entry| entry.id == module).unwrap();
    entry.params.insert(key.into(), value);
}

/// VCO (sine) -> VCA -> output at full volume. Returns the ids of the VCO and the VCA.
fn voice() -> (Patch, u16, u16) {
    let mut patch = Patch::default();
    let (vco, vca, output) = (patch.add("vco"), patch.add("vca"), patch.add("output"));
    patch.connect((vco, "out"), (vca, "in"));
    patch.connect((vca, "out"), (output, "left"));
    set(&mut patch, vco, "wave", 3.0);
    set(&mut patch, output, "volume", 100.0);
    (patch, vco, vca)
}

fn frequency(sound: &[f32]) -> usize {
    sound.windows(2).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count()
}

fn peak(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |peak, sample| sample.abs().max(peak))
}

#[test]
fn the_vco_is_in_tune() {
    // semitones from C4, and the note in Hz
    for (tune, hz) in [(0.0, 262_usize), (9.0, 440), (21.0, 880), (-15.0, 110)] {
        let (mut patch, vco, _) = voice();
        set(&mut patch, vco, "tune", tune);
        let measured = frequency(&render(&patch));
        assert!(measured.abs_diff(hz) <= 1, "{tune} st: {measured} Hz, not {hz} Hz");
    }
}

#[test]
fn full_scale_reaches_the_speaker_as_one() {
    let (patch, _, _) = voice();
    assert!((peak(&render(&patch)) - 1.0).abs() < 0.01);
}

#[test]
fn the_vca_gain_scales_the_level() {
    for (gain, level) in [(50.0, 0.5), (0.0, 0.0)] {
        let (mut patch, _, vca) = voice();
        set(&mut patch, vca, "gain", gain);
        assert!((peak(&render(&patch)) - level).abs() < 0.01);
    }
}

#[test]
fn a_square_wave_gates_the_vca() {
    let (mut patch, _, vca) = voice();
    let gate = patch.add("vco");
    set(&mut patch, gate, "wave", 1.0);
    set(&mut patch, gate, "tune", -24.0);
    patch.connect((gate, "out"), (vca, "level"));
    let sound = render(&patch);
    // the negative half of the square closes the VCA completely
    let silent = sound.iter().filter(|sample| **sample == 0.0).count() as f32;
    let share = silent / sound.len() as f32;
    assert!((share - 0.5).abs() < 0.05, "{share} of the sound is silent");
    assert!((peak(&sound) - 1.0).abs() < 0.05);
}

#[test]
fn one_volt_is_one_octave() {
    // A triangle spends the same time at each voltage. So the mean frequency is C4 times the mean
    // of 2^v for v from -5 V to 5 V, which is (2^5 - 2^-5) / (10 ln 2) = 4.61.
    let (mut patch, vco, _) = voice();
    let sweep = patch.add("vco");
    set(&mut patch, sweep, "wave", 2.0);
    patch.connect((sweep, "out"), (vco, "pitch"));
    let ratio = frequency(&render(&patch)) as f32 / 261.63;
    assert!((ratio - 4.61).abs() < 0.1, "the mean pitch is {ratio} times C4");
}
