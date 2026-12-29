//! The modules of the rack. Each file has one RackKit processor.
#![no_std]

extern crate alloc;

mod adsr;
mod clock;
mod divider;
mod drum_body;
mod echo;
mod euclid;
mod folder;
mod gate;
mod gate_out;
mod glide;
mod hat;
mod hit;
mod kick;
mod lfo;
mod midi_buttons;
mod midi_in;
mod midi_pads;
mod midi_voice;
mod mixer;
mod noise;
mod offset;
mod output;
mod pulse_time;
mod quantizer;
mod reverb;
mod sample_hold;
mod sequencer;
mod snare;
mod vca;
mod vcf;
mod vco;
mod voice_sum;

pub use adsr::Adsr;
pub use clock::Clock;
pub use divider::Divider;
pub use echo::Echo;
pub use euclid::Euclid;
pub use folder::Folder;
pub use glide::Glide;
pub use hat::Hat;
pub use kick::Kick;
pub use lfo::Lfo;
pub use midi_buttons::MidiButtons;
pub use midi_in::MidiIn;
pub use midi_pads::MidiPads;
pub use mixer::Mixer;
pub use noise::Noise;
pub use offset::Offset;
pub use output::Output;
pub use quantizer::Quantizer;
pub use reverb::Reverb;
pub use sample_hold::SampleHold;
pub use sequencer::Sequencer;
pub use snare::Snare;
pub use vca::Vca;
pub use vcf::Vcf;
pub use vco::Vco;
pub use voice_sum::VoiceSum;

use rack_graph::ModuleKind;

/// Added inside echoes: far too quiet to hear, but it keeps a fading tail away from the tiny numbers
/// that make a computer's processor slow.
const QUIET: f32 = 1e-12;

/// Every kind of module that a patch can use.
pub static CATALOG: &[ModuleKind] = &[
    ModuleKind::of::<MidiIn>(),
    ModuleKind::of::<MidiPads>(),
    ModuleKind::of::<MidiButtons>(),
    ModuleKind::of::<Clock>(),
    ModuleKind::of::<Divider>(),
    ModuleKind::of::<Euclid>(),
    ModuleKind::of::<Sequencer>(),
    ModuleKind::of::<Quantizer>(),
    ModuleKind::of::<Glide>(),
    ModuleKind::of::<Vco>(),
    ModuleKind::of::<Noise>(),
    ModuleKind::of::<Kick>(),
    ModuleKind::of::<Snare>(),
    ModuleKind::of::<Hat>(),
    ModuleKind::of::<Lfo>(),
    ModuleKind::of::<SampleHold>(),
    ModuleKind::of::<Offset>(),
    ModuleKind::of::<Vcf>(),
    ModuleKind::of::<Folder>(),
    ModuleKind::of::<Adsr>(),
    ModuleKind::of::<Vca>(),
    ModuleKind::of::<Mixer>(),
    ModuleKind::of::<VoiceSum>(),
    ModuleKind::of::<Echo>(),
    ModuleKind::of::<Reverb>(),
    ModuleKind::of::<Output>(),
];
