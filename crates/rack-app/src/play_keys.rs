use eframe::egui::{Event, Key, Ui};
use rack_host::Keys;
use rackkit_core::prelude::{MidiMessage, Note};

const PADS: usize = 16;

/// The note of the first pad, where the MIDI Pads module expects it.
const FIRST_PAD: u8 = 36;

/// The keys of the pads: two rows of eight.
const PAD_KEYS: [Key; PADS] = [
    Key::Num1,
    Key::Num2,
    Key::Num3,
    Key::Num4,
    Key::Num5,
    Key::Num6,
    Key::Num7,
    Key::Num8,
    Key::Q,
    Key::W,
    Key::E,
    Key::R,
    Key::T,
    Key::Y,
    Key::U,
    Key::I,
];

/// What the computer's keys play. Both are MIDI notes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Pads,
    Piano,
}

#[derive(Default)]
pub struct PlayKeys {
    mode: Mode,
    piano: Keys,
    pads: [bool; PADS],
}

impl PlayKeys {
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// Changes what the keys play, and lets go of everything.
    pub fn set_mode(&mut self, mode: Mode, play: impl FnMut(MidiMessage)) {
        self.release_all(play);
        self.mode = mode;
    }

    /// Reads the keys of this frame and passes their notes to `play`.
    pub fn read(&mut self, ui: &Ui, mut play: impl FnMut(MidiMessage)) {
        if !ui.input(|input| input.focused) {
            // another window gets the end of a held key
            self.release_all(play);
            return;
        }
        for event in ui.input(|input| input.events.clone()) {
            let Event::Key { key, physical_key, pressed, repeat: false, modifiers } = event else {
                continue;
            };
            // by place, so that they form the same rows on every keyboard
            let key = physical_key.unwrap_or(key);
            // Ctrl+O is a command, but a key that goes up always counts
            if pressed && (modifiers.command || modifiers.alt) {
                continue;
            }
            match self.mode {
                Mode::Pads => {
                    if let Some(pad) = PAD_KEYS.iter().position(|other| *other == key) {
                        self.pads[pad] = pressed;
                        let note = FIRST_PAD + pad as u8;
                        play(if pressed { note_on(note) } else { note_off(note) });
                    }
                }
                Mode::Piano => self.piano_key(key, pressed, &mut play),
            }
        }
    }

    fn piano_key(&mut self, key: Key, pressed: bool, play: &mut impl FnMut(MidiMessage)) {
        match (key, pressed) {
            (Key::Z, true) => self.piano.shift(-1),
            (Key::X, true) => self.piano.shift(1),
            _ => {}
        }
        let mut letters = key.name().chars();
        let (Some(letter), None) = (letters.next(), letters.next()) else { return };
        if pressed && let Some(note) = self.piano.press(letter) {
            play(note_on(note));
        } else if !pressed && let Some(note) = self.piano.release(letter) {
            play(note_off(note));
        }
    }

    fn release_all(&mut self, mut play: impl FnMut(MidiMessage)) {
        for (pad, held) in self.pads.iter_mut().enumerate() {
            if std::mem::take(held) {
                play(note_off(FIRST_PAD + pad as u8));
            }
        }
        self.piano.release_all().map(note_off).for_each(play);
    }
}

fn note_on(note: u8) -> MidiMessage {
    MidiMessage::NoteOn { note: Note::new(0, note), velocity: 0.8 }
}

fn note_off(note: u8) -> MidiMessage {
    MidiMessage::NoteOff { note: Note::new(0, note), velocity: 0.5 }
}
