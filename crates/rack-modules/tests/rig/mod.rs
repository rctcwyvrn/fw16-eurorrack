//! A rack for tests: build a patch, play it, look at a socket in volts.
#![allow(dead_code)] // each test file uses a part of it

use rack_graph::{BLOCK, Engine, Patch};
use rack_modules::CATALOG;
use rackkit_core::prelude::{MidiMessage, Note};

/// The notes of the first two pads of a MIDI Pads module.
pub const PAD1: u8 = 36;
pub const PAD2: u8 = 37;

/// The output module divides by 5 V and by this, so that four voices of 5 V do not clip.
const VOICES: f32 = 4.0;

pub struct Rig {
    pub patch: Patch,
    output: u16,
}

impl Default for Rig {
    fn default() -> Self {
        let mut patch = Patch::default();
        let output = patch.add("output");
        Self { patch, output }
    }
}

impl Rig {
    pub fn add(&mut self, kind: &str, params: &[(&str, f32)]) -> u16 {
        let id = self.patch.add(kind);
        let entry = self.patch.modules.last_mut().unwrap();
        entry.params = params.iter().map(|(key, value)| ((*key).into(), *value)).collect();
        id
    }

    /// A constant voltage. Connect its socket `out`.
    pub fn volts(&mut self, volts: f32) -> u16 {
        self.add("offset", &[("offset", volts)])
    }

    pub fn connect(&mut self, from: (u16, &str), to: (u16, &str)) {
        self.patch.connect(from, to);
    }

    /// Starts the patch with a probe on one socket, or on two.
    pub fn probe(mut self, left: (u16, &str), right: Option<(u16, &str)>) -> Playing {
        self.patch.connect(left, (self.output, "left"));
        if let Some(right) = right {
            self.patch.connect(right, (self.output, "right"));
        }
        Playing(Engine::new(&self.patch, CATALOG, 48_000.0).unwrap())
    }
}

pub struct Playing(pub Engine);

impl Playing {
    /// Plays at least `ms` and returns the volts of both probes, with all voices added.
    pub fn both(&mut self, ms: usize) -> (Vec<f32>, Vec<f32>) {
        let (mut all_left, mut all_right) = (Vec::new(), Vec::new());
        let (mut left, mut right) = ([0.0; BLOCK], [0.0; BLOCK]);
        for _ in 0..(ms * 48).div_ceil(BLOCK) {
            self.0.process(&mut left, &mut right);
            all_left.extend(left.map(|sample| sample * 5.0 * VOICES));
            all_right.extend(right.map(|sample| sample * 5.0 * VOICES));
        }
        (all_left, all_right)
    }

    pub fn play(&mut self, ms: usize) -> Vec<f32> {
        self.both(ms).0
    }

    /// The last sample after `ms`.
    pub fn after(&mut self, ms: usize) -> f32 {
        *self.play(ms).last().unwrap()
    }

    pub fn on(&mut self, key: u8) {
        self.0.midi(MidiMessage::NoteOn { note: Note::new(0, key), velocity: 0.5 });
    }

    pub fn off(&mut self, key: u8) {
        self.0.midi(MidiMessage::NoteOff { note: Note::new(0, key), velocity: 0.0 });
    }

    pub fn controller(&mut self, controller: u8, value: f32) {
        self.0.midi(MidiMessage::ControlChange { channel: 0, controller, value });
    }
}

/// How often the signal rises through `level`.
pub fn rises(signal: &[f32], level: f32) -> usize {
    signal.windows(2).filter(|pair| pair[0] < level && pair[1] >= level).count()
}

pub fn peak(signal: &[f32]) -> f32 {
    signal.iter().fold(0.0, |peak, volts| volts.abs().max(peak))
}

#[track_caller]
pub fn assert_near(value: f32, expected: f32) {
    assert!((value - expected).abs() < 0.02, "{value} is not {expected}");
}
