use rackkit_core::prelude::Processor;

use crate::Voicing;

/// A RackKit processor with the names a rack needs. RackKit has channel counts but no socket
/// names, and no CV outputs: here every output is an audio channel that carries volts.
pub trait RackModule: Processor {
    /// The permanent key in patch files.
    const KEY: &'static str;
    /// One name for each input channel.
    const AUDIO_INPUTS: &'static [&'static str] = &[];
    /// One name for each output channel, or for each group of voices with [`Voicing::Spread`].
    const OUTPUTS: &'static [&'static str];
    const VOICING: Voicing = Voicing::PerVoice;
    /// See [`ModuleSpec::main_out`](crate::ModuleSpec::main_out).
    const MAIN_OUT: bool = false;
}
