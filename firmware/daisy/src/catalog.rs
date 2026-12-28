//! The modules that this program knows.

#[cfg(not(feature = "alone"))]
pub use rack_modules::CATALOG;

/// What `sequence.json` and `poly.json` need. The small program has no space for more.
#[cfg(feature = "alone")]
pub static CATALOG: &[rack_graph::ModuleKind] = {
    use rack_graph::ModuleKind;
    use rack_modules::*;
    &[
        ModuleKind::of::<MidiIn>(),
        ModuleKind::of::<Clock>(),
        ModuleKind::of::<Sequencer>(),
        ModuleKind::of::<Vco>(),
        ModuleKind::of::<Lfo>(),
        ModuleKind::of::<Vcf>(),
        ModuleKind::of::<Adsr>(),
        ModuleKind::of::<Vca>(),
        ModuleKind::of::<Mixer>(),
        ModuleKind::of::<Output>(),
    ]
};
