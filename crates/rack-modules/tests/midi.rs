//! The MIDI keyboard as control voltages.

mod rig;
use rackkit_core::prelude::MidiMessage;
use rig::*;

fn probe(left: &str, params: &[(&str, f32)]) -> Playing {
    let mut rig = Rig::default();
    let midi = rig.add("midi-in", params);
    rig.probe((midi, left), Some((midi, "pitch")))
}

#[test]
fn a_note_has_a_pitch_a_gate_and_a_velocity() {
    let mut playing = probe("gate", &[]);
    assert_eq!(playing.after(1), 0.0);
    playing.on(72);
    let (gate, pitch) = playing.both(1);
    assert_near(gate[0], 5.0);
    assert_near(pitch[0], 1.0);
    playing.off(72);
    let (gate, pitch) = playing.both(1);
    assert_near(gate[0], 0.0);
    // the pitch stays, so that the note fades out in tune
    assert_near(pitch[0], 1.0);

    let mut playing = probe("velocity", &[]);
    playing.on(60);
    assert_near(playing.after(1), 2.5);
}

#[test]
fn four_notes_sound_and_a_fifth_takes_the_oldest() {
    let mut playing = probe("gate", &[]);
    for (count, key) in (1..=4).zip([60, 72, 84, 96]) {
        playing.on(key);
        assert_near(playing.after(1), 5.0 * count as f32);
    }
    playing.on(36);
    let (gate, pitch) = playing.both(1);
    // one gate drops for a sample, so its envelope starts again
    assert_near(gate[0], 15.0);
    assert_near(gate[1], 20.0);
    assert_near(pitch[0], -2.0 + 1.0 + 2.0 + 3.0);
    // the release of the stolen note does not end the new one
    playing.off(60);
    assert_near(playing.after(1), 20.0);
    playing.off(36);
    assert_near(playing.after(1), 15.0);
}

#[test]
fn a_new_note_leaves_the_last_one_to_fade_out() {
    let mut playing = probe("gate", &[]);
    for key in [72, 84] {
        playing.on(key);
        playing.play(1);
        playing.off(key);
        playing.play(1);
    }
    // both voices keep their pitch: 1 V and 2 V
    assert_near(playing.both(1).1[0], 3.0);
}

#[test]
fn a_repeated_note_starts_again_even_within_one_block() {
    let mut playing = probe("gate", &[]);
    playing.on(60);
    playing.play(1);
    playing.off(60);
    playing.on(60);
    assert_eq!(rises(&playing.play(1), 2.5), 1);
}

#[test]
fn the_pedal_holds_notes() {
    let mut playing = probe("gate", &[]);
    playing.controller(64, 1.0);
    playing.on(60);
    playing.play(1);
    playing.off(60);
    assert_near(playing.after(5), 5.0);
    playing.controller(64, 0.0);
    assert_near(playing.after(1), 0.0);
}

#[test]
fn the_wheels_move_all_voices() {
    let mut playing = probe("mod", &[]);
    playing.controller(1, 1.0);
    playing.0.midi(MidiMessage::PitchBend { channel: 0, value: 1.0 });
    let (wheel, pitch) = playing.both(200);
    assert_near(*wheel.last().unwrap(), 20.0);
    // two semitones for each of four voices
    assert_near(*pitch.last().unwrap(), 4.0 * 2.0 / 12.0);
}

#[test]
fn a_channel_can_be_chosen() {
    // the test plays on the first channel
    for (channel, volts) in [(1.0, 5.0), (2.0, 0.0)] {
        let mut playing = probe("gate", &[("channel", channel)]);
        playing.on(60);
        assert_near(playing.after(1), volts);
    }
}
