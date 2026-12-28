//! The ESP32 between a computer and a real card.

use rack_graph::Patch;
use rack_link::{FromCard, LINK_VERSION, Load, Midi, ToCard};
use rack_modules::CATALOG;
use rack_panel::{Action, Event, Relay, SWITCHES};
use rack_player::{Blocks, Card};

/// An ESP32 with a Daisy on its line. What the computer hears and what is stored is written down.
struct Desk {
    relay: Relay,
    card: Card,
    blocks: Blocks,
    now: u64,
    heard: Vec<FromCard>,
    saved: Vec<Patch>,
}

impl Desk {
    fn new(patch: Option<Patch>) -> Self {
        let (card, blocks) = Card::new(CATALOG, 48_000.0);
        let (relay, heard, saved) = (Relay::new(patch), Vec::new(), Vec::new());
        Self { relay, card, blocks, now: 0, heard, saved }
    }

    fn tell(&mut self, event: Event) {
        let mut events = vec![event];
        while let Some(event) = events.pop() {
            for action in self.relay.handle(event, self.now) {
                match action {
                    Action::Daisy(message) => {
                        let load = || Load { average: 1, worst: 2 };
                        events.extend(self.card.hear(message, load).map(Event::Daisy));
                    }
                    Action::Laptop(answer) => self.heard.push(answer),
                    Action::Save(patch) => self.saved.push(patch),
                }
            }
        }
        // time for the new patch to fade in
        self.level();
    }

    fn restart_daisy(&mut self) {
        (self.card, self.blocks) = Card::new(CATALOG, 48_000.0);
        self.tell(Event::Daisy(FromCard::Started));
    }

    /// The last sample after 100 ms.
    fn level(&mut self) -> f32 {
        let mut out = vec![0.0; 9600];
        self.blocks.fill(&mut out);
        out[9598]
    }
}

fn balcony(output: &str) -> Patch {
    let mut patch = Patch::default();
    let (balcony, out) = (patch.add("balcony"), patch.add("output"));
    patch.connect((balcony, output), (out, "left"));
    patch
}

fn theremin() -> Patch {
    let mut patch = Patch::default();
    patch.add("theremin");
    patch
}

#[test]
fn plays_the_stored_patch_without_a_computer() {
    let mut desk = Desk::new(Some(balcony("switch2")));
    desk.tell(Event::Start);
    assert_eq!(desk.level(), 0.0);
    desk.tell(Event::Switch { number: 1, on: true });
    assert!(desk.level() > 0.05);
    desk.tell(Event::Switch { number: 1, on: false });
    assert_eq!(desk.level(), 0.0);
    assert!(desk.heard.is_empty() && desk.saved.is_empty());
}

#[test]
fn a_restarted_daisy_gets_the_patch_the_switches_and_the_knobs() {
    let mut desk = Desk::new(Some(balcony("switch2")));
    desk.tell(Event::Start);
    desk.tell(Event::Switch { number: 1, on: true });
    let loud = desk.level();
    desk.restart_daisy();
    assert_eq!(desk.level(), loud);

    desk.tell(Event::Laptop(ToCard::Patch(balcony("knob3"))));
    desk.tell(Event::Knob { number: 2, position: 0.5 });
    let half = desk.level();
    assert!(half > 0.02);
    desk.restart_daisy();
    assert_eq!(desk.level(), half);
    assert_eq!(desk.heard, [FromCard::Accepted]);
}

#[test]
fn stores_a_patch_only_if_it_is_good_and_new() {
    let mut desk = Desk::new(None);
    desk.tell(Event::Start);
    for patch in [balcony("switch1"), balcony("switch1"), theremin(), balcony("switch2")] {
        desk.tell(Event::Laptop(ToCard::Patch(patch)));
    }
    assert_eq!(desk.saved, [balcony("switch1"), balcony("switch2")]);
    assert!(matches!(
        desk.heard[..],
        [FromCard::Accepted, FromCard::Accepted, FromCard::Refused(_), FromCard::Accepted]
    ));
}

#[test]
fn round_midi_sounds() {
    let mut patch = Patch::default();
    let (midi, out) = (patch.add("midi-in"), patch.add("output"));
    patch.connect((midi, "gate"), (out, "left"));
    let mut desk = Desk::new(Some(patch));
    desk.tell(Event::Start);
    desk.tell(Event::Midi(Midi::new(&[0x90, 60, 100]).unwrap()));
    assert!(desk.level() > 0.05);
}

#[test]
fn the_computer_gets_the_answers_to_its_own_questions_only() {
    let stored = balcony("switch1");
    let mut relay = Relay::new(Some(stored));
    let started = relay.handle(Event::Daisy(FromCard::Started), 0);
    assert_eq!(started.len(), SWITCHES + 1);
    relay.handle(Event::Laptop(ToCard::Hello), 1);
    // the answer to the stored patch
    assert_eq!(relay.handle(Event::Daisy(FromCard::Accepted), 2), []);
    let hello = FromCard::Hello { link_version: LINK_VERSION };
    assert_eq!(relay.handle(Event::Daisy(hello.clone()), 3), [Action::Laptop(hello.clone())]);
    // nobody asked
    assert_eq!(relay.handle(Event::Daisy(hello), 4), []);
}

#[test]
fn a_lost_answer_does_not_mix_up_the_next_ones() {
    let mut relay = Relay::new(None);
    let load = FromCard::Load(Load { average: 1, worst: 2 });
    // of another kind
    relay.handle(Event::Laptop(ToCard::Hello), 0);
    relay.handle(Event::Laptop(ToCard::Load), 1);
    let actions = relay.handle(Event::Daisy(load.clone()), 2);
    assert_eq!(actions, [Action::Laptop(load)]);
    // of the same kind, but long ago: the first patch must not be stored
    relay.handle(Event::Laptop(ToCard::Patch(balcony("switch1"))), 10);
    relay.handle(Event::Laptop(ToCard::Patch(balcony("switch2"))), 5000);
    let actions = relay.handle(Event::Daisy(FromCard::Accepted), 5001);
    assert_eq!(actions, [Action::Laptop(FromCard::Accepted), Action::Save(balcony("switch2"))]);
}

#[test]
fn different_versions_are_noticed() {
    let mut relay = Relay::new(None);
    relay.handle(Event::Laptop(ToCard::Hello), 0);
    let old = FromCard::Hello { link_version: LINK_VERSION - 1 };
    let [Action::Laptop(FromCard::Hello { link_version })] = relay.handle(Event::Daisy(old), 1)[..]
    else {
        panic!("no answer")
    };
    assert_eq!(link_version, 0);
}
