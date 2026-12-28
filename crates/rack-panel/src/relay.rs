use alloc::collections::VecDeque;
use alloc::vec::Vec;
use rack_graph::Patch;
use rack_link::{FromCard, LINK_VERSION, Midi, ToCard};

use crate::{KNOBS, SWITCHES};

/// The Daisy has answered after this many milliseconds, or it never will.
const PATIENCE: u64 = 2000;

/// The version that the computer gets to hear if the ESP32 and the Daisy have different ones. No
/// program has it, so `rack-send` asks to install both again.
const MIXED: u16 = 0;

/// Something that happens to the ESP32.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// The ESP32 has started.
    Start,
    Laptop(ToCard),
    Daisy(FromCard),
    Switch {
        number: u8,
        on: bool,
    },
    Knob {
        number: u8,
        position: f32,
    },
    /// From the round MIDI socket.
    Midi(Midi),
}

/// What the ESP32 has to do about it.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Daisy(ToCard),
    Laptop(FromCard),
    /// Keep this patch for the next start.
    Save(Patch),
}

/// Stands between the computer and the Daisy. It passes messages on in both directions, adds the
/// switches and knobs, and brings a Daisy that has just started up to date.
pub struct Relay {
    patch: Option<Patch>,
    switches: [bool; SWITCHES],
    /// `None` until the knob has told its position.
    knobs: [Option<f32>; KNOBS],
    /// The Daisy answers in the order of the questions, but an answer can get lost.
    questions: VecDeque<Question>,
}

struct Question {
    time: u64,
    kind: Kind,
}

enum Kind {
    Hello,
    Load,
    /// The computer sent this patch. It is stored once the Daisy accepts it.
    NewPatch(Patch),
    /// The ESP32 itself sent the stored patch, so the computer must not hear the answer.
    StoredPatch,
}

impl Relay {
    /// `patch` is the stored one.
    pub fn new(patch: Option<Patch>) -> Self {
        Self {
            patch,
            switches: [false; SWITCHES],
            knobs: [None; KNOBS],
            questions: VecDeque::new(),
        }
    }

    pub fn switches(&self) -> &[bool; SWITCHES] {
        &self.switches
    }

    /// `now` counts milliseconds.
    pub fn handle(&mut self, event: Event, now: u64) -> Vec<Action> {
        while self.questions.front().is_some_and(|question| question.time + PATIENCE < now) {
            self.questions.pop_front();
        }
        match event {
            Event::Start => self.bring_up_to_date(now),
            Event::Laptop(message) => {
                let kind = match &message {
                    ToCard::Hello => Some(Kind::Hello),
                    ToCard::Load => Some(Kind::Load),
                    ToCard::Patch(patch) => Some(Kind::NewPatch(patch.clone())),
                    ToCard::Param { .. }
                    | ToCard::Switch { .. }
                    | ToCard::Knob { .. }
                    | ToCard::Midi(_) => None,
                };
                self.questions.extend(kind.map(|kind| Question { time: now, kind }));
                [Action::Daisy(message)].into()
            }
            Event::Daisy(answer) => self.answer(answer, now),
            Event::Switch { number, on } => {
                let Some(switch) = self.switches.get_mut(usize::from(number)) else {
                    return Vec::new();
                };
                *switch = on;
                [Action::Daisy(ToCard::Switch { number, on })].into()
            }
            Event::Knob { number, position } => {
                let Some(knob) = self.knobs.get_mut(usize::from(number)) else {
                    return Vec::new();
                };
                *knob = Some(position);
                [Action::Daisy(ToCard::Knob { number, position })].into()
            }
            Event::Midi(midi) => [Action::Daisy(ToCard::Midi(midi))].into(),
        }
    }

    fn answer(&mut self, answer: FromCard, now: u64) -> Vec<Action> {
        if answer == FromCard::Started {
            // it has forgotten what it was asked
            self.questions.clear();
            return self.bring_up_to_date(now);
        }
        // the answers to earlier questions got lost
        while let Some(question) = self.questions.pop_front() {
            match (question.kind, &answer) {
                (Kind::Hello, FromCard::Hello { link_version }) => {
                    let link_version =
                        if *link_version == LINK_VERSION { LINK_VERSION } else { MIXED };
                    return [Action::Laptop(FromCard::Hello { link_version })].into();
                }
                (Kind::NewPatch(patch), FromCard::Accepted) => {
                    let mut actions = Vec::from([Action::Laptop(answer)]);
                    // the flash wears out a little with each patch
                    if self.patch.as_ref() != Some(&patch) {
                        self.patch = Some(patch.clone());
                        actions.push(Action::Save(patch));
                    }
                    return actions;
                }
                (Kind::Load, FromCard::Load(_)) | (Kind::NewPatch(_), FromCard::Refused(_)) => {
                    return [Action::Laptop(answer)].into();
                }
                (Kind::StoredPatch, FromCard::Accepted | FromCard::Refused(_)) => break,
                _ => {}
            }
        }
        Vec::new()
    }

    /// The Daisy may have started later than the ESP32, or the other way round.
    fn bring_up_to_date(&mut self, now: u64) -> Vec<Action> {
        let mut messages = Vec::new();
        for (number, on) in (0..).zip(self.switches) {
            messages.push(ToCard::Switch { number, on });
        }
        for (number, position) in (0..).zip(self.knobs) {
            messages.extend(position.map(|position| ToCard::Knob { number, position }));
        }
        if let Some(patch) = &self.patch {
            messages.push(ToCard::Patch(patch.clone()));
            self.questions.push_back(Question { time: now, kind: Kind::StoredPatch });
        }
        messages.into_iter().map(Action::Daisy).collect()
    }
}
