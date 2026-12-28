//! The card as the computer and the ESP32 see it: messages in, answers and sound out.

use rack_graph::{Engine, Patch};
use rack_link::{FromCard, LINK_VERSION, Load, Midi, ToCard};
use rack_modules::CATALOG;
use rack_player::{Blocks, Card};

const RATE: f32 = 48_000.0;

fn tell(card: &mut Card, message: ToCard) -> Option<FromCard> {
    card.hear(message, || Load { average: 1, worst: 2 })
}

/// The last sample after 100 ms.
fn level(blocks: &mut Blocks) -> f32 {
    let mut out = vec![0.0; 9600];
    blocks.fill(&mut out);
    out[9598]
}

/// A balcony module, one of whose outputs is the sound.
fn balcony(output: &str) -> Patch {
    let mut patch = Patch::default();
    let (balcony, out) = (patch.add("balcony"), patch.add("output"));
    patch.connect((balcony, output), (out, "left"));
    patch
}

#[test]
fn answers_questions() {
    let (mut card, _blocks) = Card::new(CATALOG, RATE);
    let hello = FromCard::Hello { link_version: LINK_VERSION };
    assert_eq!(tell(&mut card, ToCard::Hello), Some(hello));
    let load = FromCard::Load(Load { average: 1, worst: 2 });
    assert_eq!(tell(&mut card, ToCard::Load), Some(load));
}

#[test]
fn a_switch_sounds_and_stays_down_in_the_next_patch() {
    let (mut card, mut blocks) = Card::new(CATALOG, RATE);
    let patch = || ToCard::Patch(balcony("switch16"));
    assert_eq!(tell(&mut card, patch()), Some(FromCard::Accepted));
    assert_eq!(level(&mut blocks), 0.0);
    assert_eq!(tell(&mut card, ToCard::Switch { number: 15, on: true }), None);
    let loud = level(&mut blocks);
    assert!(loud > 0.05);

    assert_eq!(tell(&mut card, patch()), Some(FromCard::Accepted));
    assert_eq!(level(&mut blocks), loud);
    tell(&mut card, ToCard::Switch { number: 15, on: false });
    assert_eq!(level(&mut blocks), 0.0);
}

#[test]
fn a_knob_keeps_its_position_in_the_next_patch() {
    let (mut card, mut blocks) = Card::new(CATALOG, RATE);
    tell(&mut card, ToCard::Knob { number: 3, position: 0.5 });
    tell(&mut card, ToCard::Patch(balcony("knob4")));
    let half = level(&mut blocks);
    assert!(half > 0.02);
    tell(&mut card, ToCard::Knob { number: 3, position: 1.0 });
    assert!((level(&mut blocks) - 2.0 * half).abs() < 1e-3);
}

#[test]
fn a_midi_note_sounds() {
    let (mut card, mut blocks) = Card::new(CATALOG, RATE);
    let mut patch = Patch::default();
    let (midi, out) = (patch.add("midi-in"), patch.add("output"));
    patch.connect((midi, "gate"), (out, "left"));
    tell(&mut card, ToCard::Patch(patch));
    level(&mut blocks);
    tell(&mut card, ToCard::Midi(Midi::new(&[0x90, 60, 100]).unwrap()));
    assert!(level(&mut blocks) > 0.05);
    tell(&mut card, ToCard::Midi(Midi::new(&[0x80, 60, 0]).unwrap()));
    assert_eq!(level(&mut blocks), 0.0);
}

#[test]
fn a_bad_patch_is_refused_with_the_reason_and_the_old_one_plays_on() {
    let (mut card, mut blocks) = Card::new(CATALOG, RATE);
    tell(&mut card, ToCard::Patch(balcony("switch1")));
    tell(&mut card, ToCard::Switch { number: 0, on: true });
    let loud = level(&mut blocks);
    let mut bad = Patch::default();
    bad.add("theremin");
    let reason = Engine::new(&bad, CATALOG, RATE).err().unwrap().to_string();
    assert_eq!(tell(&mut card, ToCard::Patch(bad)), Some(FromCard::Refused(reason)));
    assert_eq!(level(&mut blocks), loud);
    // and its modules can still be reached
    let param = |value| ToCard::Param { module: 1, key: "volume".into(), value };
    tell(&mut card, param(0.0));
    assert!(level(&mut blocks).abs() < 1e-4);
}

#[test]
fn nonsense_does_no_harm() {
    let (mut card, mut blocks) = Card::new(CATALOG, RATE);
    tell(&mut card, ToCard::Patch(balcony("switch1")));
    for message in [
        ToCard::Switch { number: 16, on: true },
        ToCard::Knob { number: 200, position: 1.0 },
        ToCard::Knob { number: 0, position: f32::NAN },
        ToCard::Param { module: 9, key: "volume".into(), value: 1.0 },
        ToCard::Param { module: 1, key: "nothing".into(), value: 1.0 },
        ToCard::Param { module: 1, key: "volume".into(), value: f32::INFINITY },
        ToCard::Midi(Midi { length: 200, bytes: [0xff; 3] }),
    ] {
        assert_eq!(tell(&mut card, message), None);
    }
    assert_eq!(level(&mut blocks), 0.0);
}

#[test]
fn many_patches_in_a_row_all_free_their_engines() {
    let (mut card, mut blocks) = Card::new(CATALOG, RATE);
    for _ in 0..50 {
        assert_eq!(tell(&mut card, ToCard::Patch(balcony("switch1"))), Some(FromCard::Accepted));
        level(&mut blocks);
    }
}
