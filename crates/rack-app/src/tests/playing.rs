//! The balcony, the computer's keys and MIDI knobs.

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
fn the_mouse_and_the_keys_press_switches() {
    let mut bench = gated("Balcony", "Balcony 0 switch10 output");
    assert_eq!(bench.listen(), 0.0);
    bench.hold_mouse("Switch 10", true);
    assert!(bench.listen() > 0.03);
    bench.hold_mouse("Switch 10", false);
    assert_eq!(bench.listen(), 0.0);

    // the second key of the second row
    bench.key(Key::W, true);
    assert!(bench.listen() > 0.03);
    // it stays down while the patch changes, and does not end up in the file
    bench.add(&["LFO"]);
    assert!(bench.listen() > 0.03);
    assert!(bench.app().rack.patch().modules[0].params.is_empty());
    bench.key(Key::W, false);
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
fn the_balcony_knobs_are_voltages() {
    let mut bench = gated("Balcony", "Balcony 0 knob3 output");
    let knob = bench.at("Balcony Knob 3");
    bench.drag(knob, knob - eframe::egui::vec2(0.0, 300.0));
    assert_eq!(bench.app().rack.patch().modules[0].params["knob3"], 100.0);
    assert!(bench.listen() > 0.03);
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
