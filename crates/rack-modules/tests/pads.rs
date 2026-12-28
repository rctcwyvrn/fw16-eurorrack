//! MIDI Pads.

mod rig;
use rig::*;

fn pads(params: &[(&str, f32)], left: &str, right: &str) -> Playing {
    let mut rig = Rig::default();
    let pads = rig.add("midi-pads", params);
    rig.probe((pads, left), Some((pads, right)))
}

#[test]
fn each_pad_has_its_own_gate() {
    let mut playing = pads(&[], "pad1", "pad16");
    let mut gates = |hit: &dyn Fn(&mut Playing)| {
        hit(&mut playing);
        let (first, last) = playing.both(1);
        (first[5].round(), last[5].round())
    };
    assert_eq!(gates(&|_| ()), (0.0, 0.0));
    assert_eq!(gates(&|playing| playing.on(PAD1)), (5.0, 0.0));
    assert_eq!(gates(&|playing| playing.on(PAD1 + 15)), (5.0, 5.0));
    assert_eq!(gates(&|playing| playing.off(PAD1)), (0.0, 5.0));
    // the notes next to the pads
    assert_eq!(gates(&|playing| playing.on(PAD1 - 1)), (0.0, 5.0));
    assert_eq!(gates(&|playing| playing.on(PAD1 + 16)), (0.0, 5.0));
}

#[test]
fn the_pads_can_be_other_notes_on_one_channel() {
    // the tests play on channel 1
    for (channel, volts) in [(0.0, 5.0), (1.0, 5.0), (2.0, 0.0)] {
        let mut playing = pads(&[("first", 60.0), ("channel", channel)], "pad1", "pad2");
        playing.on(PAD1);
        assert_near(playing.after(1), 0.0);
        playing.on(60);
        assert_near(playing.after(1), volts);
    }
}

#[test]
fn a_very_short_hit_is_not_lost() {
    let mut playing = pads(&[], "pad1", "gate");
    playing.on(PAD1);
    playing.off(PAD1);
    let (pad, gate) = playing.both(10);
    assert_near(peak(&pad), 5.0);
    assert_near(peak(&gate), 5.0);
    assert_near(*pad.last().unwrap(), 0.0);
    assert_near(*gate.last().unwrap(), 0.0);
}

#[test]
fn a_fast_second_hit_starts_the_gate_again() {
    let mut playing = pads(&[], "pad1", "pad2");
    playing.on(PAD1);
    playing.play(10);
    playing.off(PAD1);
    playing.on(PAD1);
    let gate = playing.play(1);
    assert_near(gate[0], 0.0);
    assert_near(gate[1], 5.0);
}

#[test]
fn the_pads_are_a_small_keyboard() {
    let mut playing = pads(&[], "gate", "pitch");
    let mut now = |hit: &dyn Fn(&mut Playing)| {
        hit(&mut playing);
        let (gate, pitch) = playing.both(1);
        [gate[0], gate[1], pitch[1]].map(|volts| (volts * 100.0).round() / 100.0)
    };
    assert_eq!(now(&|playing| playing.on(PAD1)), [5.0, 5.0, 0.0]);
    // the last pad sounds, and its envelope starts again
    assert_eq!(now(&|playing| playing.on(PAD1 + 12)), [0.0, 5.0, 1.0]);
    assert_eq!(now(&|playing| playing.off(PAD1 + 12)), [5.0, 5.0, 0.0]);
    // the pitch stays while the sound fades
    assert_eq!(now(&|playing| playing.on(PAD1 + 7)), [0.0, 5.0, 0.58]);
    assert_eq!(now(&|playing| playing.off(PAD1)), [5.0, 5.0, 0.58]);
    assert_eq!(now(&|playing| playing.off(PAD1 + 7)), [0.0, 0.0, 0.58]);
}

#[test]
fn a_harder_hit_has_a_higher_velocity() {
    let mut playing = pads(&[], "velocity", "pad1");
    assert_near(playing.after(1), 0.0);
    // `on` plays at half of the full velocity
    playing.on(PAD1);
    assert_near(playing.after(1), 2.5);
    playing.off(PAD1);
    assert_near(playing.after(1), 2.5);
}
