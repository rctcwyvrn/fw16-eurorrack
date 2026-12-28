//! Messages over a serial line, also a bad one.

use rack_graph::{Patch, Place};
use rack_link::{Broken, Decoder, FromCard, LONGEST, Load, Midi, ToCard, encode};
use serde::de::DeserializeOwned;

fn receive<T: DeserializeOwned>(bytes: &[u8]) -> Vec<Result<T, Broken>> {
    let mut decoder = Decoder::new();
    bytes.iter().filter_map(|byte| decoder.push(*byte)).collect()
}

fn patches() -> Vec<Patch> {
    ["poly", "sequence", "balcony"]
        .map(|name| {
            let path = format!("{}/../../patches/{name}.json", env!("CARGO_MANIFEST_DIR"));
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
        })
        .into()
}

#[test]
fn every_message_arrives_unchanged() {
    let mut messages = vec![
        ToCard::Hello,
        ToCard::Load,
        ToCard::Param { module: 300, key: "cutoff".into(), value: 1234.5 },
        ToCard::Switch { number: 15, on: true },
        ToCard::Knob { number: 0, position: 0.0 },
        ToCard::Midi(Midi::new(&[0x90, 60, 0]).unwrap()),
    ];
    messages.extend(patches().into_iter().map(ToCard::Patch));
    // one module with a place, one without
    let mut placed = patches().remove(0);
    placed.modules[0].place = Some(Place { row: 1, column: 0 });
    messages.push(ToCard::Patch(placed));
    let line: Vec<u8> = messages.iter().flat_map(encode).collect();
    assert_eq!(receive(&line), messages.into_iter().map(Ok).collect::<Vec<_>>());

    let answers = [
        FromCard::Hello { link_version: 1 },
        FromCard::Accepted,
        FromCard::Refused("no".into()),
        FromCard::Load(Load { average: 270, worst: 1200 }),
        FromCard::Started,
    ];
    let line: Vec<u8> = answers.iter().flat_map(encode).collect();
    assert_eq!(receive(&line), answers.map(Ok));
}

#[test]
fn a_damaged_byte_loses_at_most_two_messages_and_never_changes_one() {
    let first = ToCard::Patch(patches().remove(0));
    let messages = [first, ToCard::Switch { number: 3, on: true }, ToCard::Load];
    let line: Vec<u8> = messages.iter().flat_map(encode).collect();
    for position in 0..line.len() {
        for flip in [0x01, 0x80, 0xff, line[position]] {
            let mut bad = line.clone();
            bad[position] ^= flip;
            let good: Vec<ToCard> = receive(&bad).into_iter().flatten().collect();
            assert!(good.iter().all(|message| messages.contains(message)));
            assert!(good.len() + 2 >= messages.len(), "byte {position}");
        }
    }
}

#[test]
fn a_receiver_that_starts_in_the_middle_recovers() {
    let mut line = encode(&ToCard::Patch(patches().remove(0)));
    line.drain(..100);
    line.extend(encode(&ToCard::Hello));
    assert_eq!(receive(&line), [Err(Broken), Ok(ToCard::Hello)]);
}

#[test]
fn a_message_that_never_ends_does_not_fill_the_memory() {
    let mut line = vec![7; LONGEST * 3];
    line.push(0);
    line.extend(encode(&ToCard::Hello));
    assert_eq!(receive(&line), [Err(Broken), Ok(ToCard::Hello)]);
}

#[test]
fn a_patch_is_short_enough_for_a_slow_line() {
    let patch = patches().remove(0);
    let bytes = encode(&ToCard::Patch(patch)).len();
    println!("poly.json takes {bytes} bytes");
    assert!(bytes < 800);
}
