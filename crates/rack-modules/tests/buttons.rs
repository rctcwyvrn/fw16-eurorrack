//! MIDI Buttons.

mod rig;
use rig::*;

/// The controller of the first button.
const FIRST: u8 = 32;

fn buttons(params: &[(&str, f32)], left: &str, right: &str) -> Playing {
    let mut rig = Rig::default();
    let buttons = rig.add("midi-buttons", params);
    rig.probe((buttons, left), Some((buttons, right)))
}

#[test]
fn each_button_has_its_own_gate() {
    let mut playing = buttons(&[], "button1", "button8");
    let mut gates = |controller, value| {
        playing.controller(controller, value);
        let (first, last) = playing.both(1);
        (first[5].round(), last[5].round())
    };
    assert_eq!(gates(FIRST, 1.0), (5.0, 0.0));
    assert_eq!(gates(FIRST + 7, 1.0), (5.0, 5.0));
    assert_eq!(gates(FIRST, 0.0), (0.0, 5.0));
    // the controllers next to the buttons
    assert_eq!(gates(FIRST - 1, 1.0), (0.0, 5.0));
    assert_eq!(gates(FIRST + 8, 1.0), (0.0, 5.0));
}

#[test]
fn the_buttons_can_be_other_controllers_on_one_channel() {
    // the tests play on channel 1
    for (channel, volts) in [(0.0, 5.0), (1.0, 5.0), (2.0, 0.0)] {
        let mut playing = buttons(&[("first", 48.0), ("channel", channel)], "button1", "button2");
        playing.controller(FIRST, 1.0);
        assert_near(playing.after(1), 0.0);
        playing.controller(48, 1.0);
        assert_near(playing.after(1), volts);
    }
}

#[test]
fn notes_do_nothing() {
    let mut playing = buttons(&[], "button1", "button2");
    playing.on(FIRST);
    assert_near(peak(&playing.play(5)), 0.0);
}

#[test]
fn a_very_short_press_is_not_lost() {
    let mut playing = buttons(&[], "button1", "button2");
    playing.controller(FIRST, 1.0);
    playing.controller(FIRST, 0.0);
    let gate = playing.play(10);
    assert_near(peak(&gate), 5.0);
    assert_near(*gate.last().unwrap(), 0.0);
}

#[test]
fn a_fast_second_press_starts_the_gate_again() {
    let mut playing = buttons(&[], "button1", "button2");
    playing.controller(FIRST, 1.0);
    playing.play(10);
    playing.controller(FIRST, 0.0);
    playing.controller(FIRST, 1.0);
    let gate = playing.play(1);
    assert_near(gate[0], 0.0);
    assert_near(gate[1], 5.0);
}

#[test]
fn a_knob_presses_once_when_it_passes_the_middle() {
    let mut playing = buttons(&[], "button1", "button2");
    let mut gate = Vec::new();
    for step in 0..=127 {
        playing.controller(FIRST, step as f32 / 127.0);
        gate.extend(playing.play(1));
    }
    assert_near(gate[gate.len() / 4], 0.0);
    assert_near(*gate.last().unwrap(), 5.0);
    assert_eq!(rises(&gate, 1.0), 1);
}
