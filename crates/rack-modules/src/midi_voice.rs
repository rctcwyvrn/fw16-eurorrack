use rackkit_core::prelude::*;
use rackkit_dsp::voice::{NoteStart, Voice};

/// MIDI key 60 is C4, which is 0 V.
const C4_KEY: f32 = 60.0;

/// One voice of the MIDI input: a note as control voltages.
#[derive(Init, Default)]
pub struct MidiVoice {
    /// 1 V per octave.
    pub pitch: f32,
    /// From 0 to 1.
    pub velocity: f32,
    gate: bool,
    /// What the last sample of the gate was.
    was_high: bool,
    /// The gate must drop for one sample, so that an envelope starts again.
    gap: bool,
    used: bool,
}

impl MidiVoice {
    /// The gate at the next sample.
    pub fn next_gate(&mut self) -> bool {
        self.was_high = self.gate && !core::mem::take(&mut self.gap);
        self.was_high
    }
}

impl Voice for MidiVoice {
    fn start(&mut self, note: &NoteStart) {
        self.pitch = (f32::from(note.note.key) - C4_KEY) / 12.0;
        self.velocity = note.velocity;
        // not `gate`: a release and a new note can come between two samples
        self.gap = self.was_high;
        self.gate = true;
        self.used = true;
    }

    fn release(&mut self) {
        self.gate = false;
    }

    /// The envelope after the gate is another module, so a voice cannot know when its sound ends.
    /// It counts as sounding for good. RackKit then gives a new note the voice that was released
    /// first, whose sound had the most time to fade.
    fn is_sounding(&self) -> bool {
        self.used
    }
}
