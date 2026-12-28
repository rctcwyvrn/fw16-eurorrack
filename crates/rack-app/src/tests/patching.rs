//! Cables, knobs and modules.

use eframe::egui::{pos2, vec2};
use egui_kittest::kittest::Queryable;
use rack_graph::Place;

use super::bench::Bench;

#[test]
fn a_cable_makes_a_sound_and_pulling_it_out_ends_it() {
    let mut bench = Bench::new();
    bench.add(&["VCO", "Output"]);
    assert_eq!(bench.listen(), 0.0);
    bench.plug("VCO 0 out output", "Output 1 left input");
    assert_eq!(bench.cables(), ["0 out > 1 left"]);
    assert!(bench.listen() > 0.03);

    // from the input to nowhere
    bench.drag(bench.at("Output 1 left input"), pos2(900.0, 650.0));
    assert!(bench.cables().is_empty());
    assert_eq!(bench.listen(), 0.0);
}

#[test]
fn a_cable_can_start_at_either_end_and_move() {
    let mut bench = Bench::new();
    bench.add(&["VCO", "Output"]);
    bench.plug("Output 1 left input", "VCO 0 out output");
    assert_eq!(bench.cables(), ["0 out > 1 left"]);
    bench.plug("Output 1 left input", "Output 1 right input");
    assert_eq!(bench.cables(), ["0 out > 1 right"]);
    // back into the same socket
    let socket = bench.at("Output 1 right input");
    bench.drag(socket, socket + vec2(12.0, 0.0));
    assert_eq!(bench.cables(), ["0 out > 1 right"]);
    // an output does not fit into an output
    bench.plug("VCO 0 out output", "Output 1 left output");
    assert_eq!(bench.cables(), ["0 out > 1 right"]);
}

#[test]
fn an_input_holds_one_cable() {
    let mut bench = Bench::new();
    bench.add(&["VCO", "LFO", "VCA"]);
    bench.plug("VCO 0 out output", "VCA 2 in input");
    bench.plug("VCO 0 out output", "VCA 2 level input");
    bench.plug("LFO 1 out output", "VCA 2 level input");
    assert_eq!(bench.cables(), ["0 out > 2 in", "1 out > 2 level"]);
}

#[test]
fn a_knob_turns_while_the_patch_plays() {
    let mut bench = Bench::new();
    bench.add(&["VCO", "Output"]);
    bench.plug("VCO 0 out output", "Output 1 left input");
    let quiet = bench.listen();
    let knob = bench.at("Output 1 Volume");
    bench.drag(knob, knob - vec2(0.0, 60.0));
    let volume = bench.app().rack.patch().modules[1].params["volume"];
    assert!(volume > 40.0, "{volume}");
    assert!(bench.listen() > quiet * 1.4);

    for _ in 0..2 {
        bench.window.get_by_label("Output 1 Volume").click();
    }
    bench.window.run();
    assert_eq!(bench.app().rack.patch().modules[1].params["volume"], 25.0);
}

#[test]
fn modules_move_without_overlapping() {
    let mut bench = Bench::new();
    bench.add(&["VCO", "Output"]);
    let title = bench.at("VCO 0 title");
    let other = bench.at("Output 1 title");
    let place = |bench: &mut Bench| bench.app().rack.patch().modules[0].place.unwrap();
    // onto the other module: it stays beside it
    bench.drag(title, other);
    let beside = place(&mut bench);
    let taken = bench.app().rack.patch().modules[1].place.unwrap();
    assert_ne!(beside, taken);
    bench.drag(bench.at("VCO 0 title"), title + vec2(64.0 * 5.0, 350.0));
    assert_eq!(place(&mut bench), Place { row: 1, column: 5 });
}

#[test]
fn a_removed_module_takes_its_cables_along() {
    let mut bench = Bench::new();
    bench.add(&["VCO", "Output"]);
    bench.plug("VCO 0 out output", "Output 1 left input");
    bench.window.get_by_label("VCO 0 title").click_secondary();
    bench.window.run();
    bench.click("Remove");
    assert!(bench.cables().is_empty());
    assert_eq!(bench.app().rack.patch().modules.len(), 1);
    assert_eq!(bench.listen(), 0.0);
}
