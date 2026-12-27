//! The modules that shape and control sound.

mod rig;
use rig::*;

#[test]
fn an_envelope_follows_a_switch() {
    let mut rig = Rig::default();
    let balcony = rig.add("balcony", &[]);
    let adsr = rig.add("adsr", &[("sustain", 60.0), ("decay", 50.0), ("release", 50.0)]);
    rig.connect((balcony, "switch7"), (adsr, "gate"));
    let mut playing = rig.probe((adsr, "out"), None);
    assert_eq!(playing.after(10), 0.0);
    playing.0.set_param(balcony, "switch7", 1.0);
    let attack = playing.play(200);
    assert!(peak(&attack) > 4.9);
    assert_near(*attack.last().unwrap(), 3.0);
    playing.0.set_param(balcony, "switch7", 0.0);
    assert_near(playing.after(100), 0.0);
}

#[test]
fn the_balcony_is_a_small_keyboard() {
    let mut rig = Rig::default();
    let balcony = rig.add("balcony", &[("knob2", 50.0)]);
    let mut playing = rig.probe((balcony, "gate"), Some((balcony, "pitch")));
    let mut press = |switch: &str, on: f32| {
        playing.0.set_param(balcony, switch, on);
        let (gate, pitch) = playing.both(1);
        (gate[0], gate[1], pitch[1])
    };
    let near = |(first, gate, pitch), expected: (f32, f32, f32)| {
        assert_near(first, expected.0);
        assert_near(gate, expected.1);
        assert_near(pitch, expected.2);
    };
    near(press("switch1", 1.0), (0.0, 5.0, 0.0));
    // the last switch sounds, and its envelope starts again
    near(press("switch13", 1.0), (0.0, 5.0, 1.0));
    near(press("switch13", 0.0), (5.0, 5.0, 0.0));
    near(press("switch1", 0.0), (0.0, 0.0, 0.0));
}

#[test]
fn a_balcony_knob_is_a_voltage() {
    let mut rig = Rig::default();
    let balcony = rig.add("balcony", &[("knob2", 50.0)]);
    let mut playing = rig.probe((balcony, "knob2"), None);
    assert_near(playing.after(100), 2.5);
}

#[test]
fn the_clock_keeps_its_tempo() {
    for (beat, pulses) in [(0.0, 4), (1.0, 8), (2.0, 16)] {
        let mut rig = Rig::default();
        let clock = rig.add("clock", &[("tempo", 120.0), ("beat", beat)]);
        // the first pulse starts at the first sample, so it does not count as a rise
        assert_eq!(rises(&rig.probe((clock, "clock"), None).play(2001), 2.5), pulses);
    }
}

#[test]
fn a_sequence_plays_its_steps_and_starts_again_after_a_stop() {
    let mut rig = Rig::default();
    // eighth notes at 120 BPM: 250 ms each
    let clock = rig.add("clock", &[]);
    let steps = [("length", 3.0), ("step1", 12.0), ("on2", 0.0), ("step3", 24.0)];
    let sequencer = rig.add("sequencer", &steps);
    rig.connect((clock, "clock"), (sequencer, "clock"));
    rig.connect((clock, "reset"), (sequencer, "reset"));
    let mut playing = rig.probe((sequencer, "gate"), Some((sequencer, "pitch")));
    let step = |playing: &mut Playing| {
        let (gate, pitch) = playing.both(250);
        // in the first half of the step the gate is open
        (gate[2400].round(), pitch[2400].round())
    };
    // the second step is a rest and keeps the pitch
    let steps = [(5.0, 1.0), (0.0, 1.0), (5.0, 2.0), (5.0, 1.0), (0.0, 1.0)];
    assert_eq!([(); 5].map(|()| step(&mut playing)), steps);
    playing.0.set_param(clock, "run", 0.0);
    assert_eq!(step(&mut playing).0, 0.0);
    playing.0.set_param(clock, "run", 1.0);
    assert_eq!(step(&mut playing), (5.0, 1.0));
}

#[test]
fn the_lfo_keeps_its_rate() {
    let mut rig = Rig::default();
    let lfo = rig.add("lfo", &[("rate", 5.0)]);
    let signal = rig.probe((lfo, "out"), None).play(2050);
    assert_eq!(rises(&signal, 0.0), 10);
    assert_near(peak(&signal), 5.0);
}

#[test]
fn the_filter_closes_and_a_cv_opens_it() {
    let level = |cutoff: f32, cv: bool| {
        let mut rig = Rig::default();
        let vco = rig.add("vco", &[("wave", 3.0), ("tune", 24.0)]);
        let vcf = rig.add("vcf", &[("cutoff", cutoff)]);
        let balcony = rig.add("balcony", &[("switch1", 1.0)]);
        rig.connect((vco, "out"), (vcf, "in"));
        if cv {
            rig.connect((balcony, "switch1"), (vcf, "cv"));
        }
        let mut playing = rig.probe((vcf, "out"), None);
        playing.play(200);
        peak(&playing.play(100))
    };
    // a sine of 1047 Hz
    assert!(level(15000.0, false) > 3.5);
    assert!(level(200.0, false) < 0.05);
    // 5 V are five octaves: 200 Hz becomes 6400 Hz
    assert!(level(200.0, true) > 3.5);
}

#[test]
fn a_mixer_keeps_the_voices_apart_and_a_sum_joins_them() {
    let notes = |through: &str, socket: &str| {
        let mut rig = Rig::default();
        let midi = rig.add("midi-in", &[]);
        let joined = rig.add(through, &[]);
        rig.connect((midi, "gate"), (joined, socket));
        // the filter of an envelope counts the voices: each one that is open adds 5 V
        let adsr = rig.add("adsr", &[("sustain", 100.0)]);
        rig.connect((joined, "out"), (adsr, "gate"));
        let mut playing = rig.probe((adsr, "out"), None);
        playing.on(60);
        playing.on(64);
        playing.on(67);
        playing.after(100)
    };
    assert_near(notes("mixer", "in3"), 15.0);
    assert_near(notes("voice-sum", "in"), 5.0);
}

#[test]
fn the_mixer_adds_with_levels() {
    let mut rig = Rig::default();
    let balcony = rig.add("balcony", &[("switch1", 1.0), ("switch2", 1.0)]);
    let mixer = rig.add("mixer", &[("level2", 50.0), ("level4", 0.0)]);
    rig.connect((balcony, "switch1"), (mixer, "in1"));
    rig.connect((balcony, "switch2"), (mixer, "in2"));
    rig.connect((balcony, "switch2"), (mixer, "in4"));
    assert_near(rig.probe((mixer, "out"), None).after(100), 7.5);
}
