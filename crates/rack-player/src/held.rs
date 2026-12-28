use alloc::vec::Vec;
use rack_graph::Engine;
use rackkit_core::prelude::{MidiMessage, Note};

/// More keys than two hands hold down.
const NOTES: usize = 16;

/// What the player holds right now. A new engine has to hear it again, or a held chord would stop
/// each time someone plugs a cable.
pub struct Held {
    /// In the order they were pressed.
    notes: Vec<(Note, f32)>,
    wheel: Option<MidiMessage>,
    pedal: Option<MidiMessage>,
    bend: Option<MidiMessage>,
}

impl Held {
    pub fn new() -> Self {
        Self { notes: Vec::with_capacity(NOTES), wheel: None, pedal: None, bend: None }
    }

    /// Remembers a message. It never allocates.
    pub fn hear(&mut self, message: MidiMessage) {
        match message {
            MidiMessage::NoteOn { note, velocity } => {
                self.release(note);
                if self.notes.len() == NOTES {
                    self.notes.remove(0);
                }
                self.notes.push((note, velocity));
            }
            MidiMessage::NoteOff { note, .. } => self.release(note),
            MidiMessage::ControlChange { controller: 1, .. } => self.wheel = Some(message),
            MidiMessage::ControlChange { controller: 64, .. } => self.pedal = Some(message),
            MidiMessage::PitchBend { .. } => self.bend = Some(message),
            _ => {}
        }
    }

    /// Tells a new engine everything that is still held.
    pub fn repeat(&self, engine: &mut Engine) {
        for message in [self.wheel, self.pedal, self.bend].into_iter().flatten() {
            engine.midi(message);
        }
        for (note, velocity) in &self.notes {
            engine.midi(MidiMessage::NoteOn { note: *note, velocity: *velocity });
        }
    }

    fn release(&mut self, note: Note) {
        self.notes.retain(|(held, _)| *held != note);
    }
}
