//! The computer's keys and MIDI knobs.

use eframe::egui::{Event, Key};
use egui_kittest::kittest::Queryable;

use super::bench::Bench;

/// A gate directly to the speaker, which is easy to measure.
fn gated(module: &str, socket: &str) -> Bench {
    let mut bench = Bench::new();
    bench.add(&[module, "Output"]);
    bench.plug(socket, "Output 1 left input");
    bench
}

#[test]
fn the_keys_play_pads() {
    let mut bench = gated("MIDI Pads", "MIDI Pads 0 pad10 output");
    assert_eq!(bench.listen(), 0.0);
    // the second key of the second row
    bench.key(Key::W, true);
    assert!(bench.listen() > 0.03);
    bench.key(Key::W, false);
    assert_eq!(bench.listen(), 0.0);

    // a held pad goes up when the keys change to the piano
    bench.key(Key::W, true);
    bench.click("Piano");
    assert_eq!(bench.listen(), 0.0);
}

#[test]
fn the_keys_are_a_piano_and_let_go_with_the_window() {
    let mut bench = gated("MIDI In", "MIDI In 0 gate output");
    bench.key(Key::A, true);
    assert_eq!(bench.listen(), 0.0);
    bench.key(Key::A, false);
    bench.click("Piano");
    bench.key(Key::A, true);
    assert!(bench.listen() > 0.03);
    bench.key(Key::A, false);
    assert_eq!(bench.listen(), 0.0);

    bench.key(Key::A, true);
    bench.window.input_mut().focused = false;
    bench.window.event(Event::WindowFocused(false));
    bench.window.run();
    assert_eq!(bench.listen(), 0.0);
}

#[test]
fn a_knob_learns_a_midi_knob() {
    let mut bench = Bench::new();
    bench.add(&["VCF"]);
    bench.window.get_by_label("VCF 0 Resonance").click_secondary();
    bench.window.run();
    bench.click("Follow a MIDI knob");
    bench.app().hear_controller(21, 0.5);
    let resonance = |bench: &mut Bench| bench.app().rack.patch().modules[0].params["resonance"];
    assert_eq!(resonance(&mut bench), 50.0);
    bench.app().hear_controller(21, 0.25);
    bench.app().hear_controller(22, 1.0);
    assert_eq!(resonance(&mut bench), 25.0);

    bench.window.run();
    bench.window.get_by_label("VCF 0 Resonance").click_secondary();
    bench.window.run();
    bench.click("Stop following MIDI knob 21");
    assert!(bench.app().rack.patch().knobs.is_empty());
}
