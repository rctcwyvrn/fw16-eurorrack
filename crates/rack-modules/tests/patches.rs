//! The patches in `patches/`: they load, they sound, and they do not clip.

mod rig;
use rack_graph::{BLOCK, Engine, Patch};
use rack_modules::CATALOG;
use rackkit_core::prelude::{MidiMessage, Note};

fn load(name: &str) -> Engine {
    let path = format!("{}/../../patches/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let patch: Patch = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    Engine::new(&patch, CATALOG, 48_000.0).unwrap()
}

/// The peak of two seconds.
fn peak(engine: &mut Engine) -> f32 {
    let (mut left, mut right) = ([0.0; BLOCK], [0.0; BLOCK]);
    (0..2 * 48_000 / BLOCK).fold(0.0, |peak, _| {
        engine.process(&mut left, &mut right);
        rig::peak(&left).max(rig::peak(&right)).max(peak)
    })
}

#[test]
fn poly_plays_a_chord_and_then_is_silent() {
    let mut engine = load("poly");
    assert_eq!(peak(&mut engine), 0.0);
    let notes = [48, 55, 60, 64].map(|key| Note::new(0, key));
    for note in notes {
        engine.midi(MidiMessage::NoteOn { note, velocity: 1.0 });
    }
    let loud = peak(&mut engine);
    assert!(loud > 0.2 && loud < 1.0, "{loud}");
    for note in notes {
        engine.midi(MidiMessage::NoteOff { note, velocity: 0.0 });
    }
    peak(&mut engine);
    assert!(peak(&mut engine) < 1e-4);
}

#[test]
fn some_patches_play_by_themselves() {
    for name in ["sequence", "random", "space", "drums"] {
        let loud = peak(&mut load(name));
        assert!(loud > 0.1 && loud < 1.0, "{name}: {loud}");
    }
}
