//! Fixed sizes and voltage conventions of the rack.

/// Samples in one engine block: 2/3 ms at 48 kHz. It is also the delay of a feedback cable. The
/// Daisy asks for the same number at a time, so every block there has the same time to finish.
pub const BLOCK: usize = 32;

/// The most voices one cable carries.
pub const VOICES: usize = 4;

/// The most inputs of one module, audio and CV together.
pub const MAX_INPUTS: usize = 8;

/// The most output channels of one processor. A [`Voicing::Spread`](crate::Voicing::Spread) module
/// needs one for each voice of each output, so with 4 voices it can have 8 outputs.
pub const MAX_CHANNELS: usize = 32;

/// Full scale on a cable. Audio swings between -5 V and +5 V; envelopes and gates run from 0 V to
/// 5 V. Sharing one scale lets any output plug into any input. Pitch is 1 V per octave, 0 V = C4.
pub const UNIT_VOLTS: f32 = 5.0;

/// One block of one voice of one signal, in volts.
pub type Block = [f32; BLOCK];
