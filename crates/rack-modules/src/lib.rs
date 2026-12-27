//! The modules of the rack. Each file has one RackKit processor.
#![no_std]

mod adsr;
mod balcony;
mod clock;
mod gate;
mod lfo;
mod midi_in;
mod midi_voice;
mod mixer;
mod output;
mod sequencer;
mod vca;
mod vcf;
mod vco;
mod voice_sum;

pub use adsr::Adsr;
pub use balcony::Balcony;
pub use clock::Clock;
pub use lfo::Lfo;
pub use midi_in::MidiIn;
pub use mixer::Mixer;
pub use output::Output;
pub use sequencer::Sequencer;
pub use vca::Vca;
pub use vcf::Vcf;
pub use vco::Vco;
pub use voice_sum::VoiceSum;

use rack_graph::ModuleKind;

/// Every kind of module that a patch can use.
pub static CATALOG: &[ModuleKind] = &[
    ModuleKind::of::<MidiIn>(),
    ModuleKind::of::<Balcony>(),
    ModuleKind::of::<Clock>(),
    ModuleKind::of::<Sequencer>(),
    ModuleKind::of::<Vco>(),
    ModuleKind::of::<Lfo>(),
    ModuleKind::of::<Vcf>(),
    ModuleKind::of::<Adsr>(),
    ModuleKind::of::<Vca>(),
    ModuleKind::of::<Mixer>(),
    ModuleKind::of::<VoiceSum>(),
    ModuleKind::of::<Output>(),
];
