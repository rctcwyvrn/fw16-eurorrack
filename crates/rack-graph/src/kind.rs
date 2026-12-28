use alloc::boxed::Box;
use alloc::vec::Vec;
use rackkit_core::prelude::{Param, Params};

use crate::hosted::Hosted;
use crate::{MAX_CHANNELS, MAX_INPUTS, Module, ModuleSpec, RackModule, VOICES, Voicing};

/// An entry of the catalog: a description and a way to make the module.
pub struct ModuleKind {
    pub spec: ModuleSpec,
    pub(crate) make: fn(f32) -> Box<dyn Module>,
    params: fn() -> Vec<Param>,
}

impl ModuleKind {
    /// Describes `M`. Use it in a `static`, so that a wrong description stops the build.
    pub const fn of<M: RackModule>() -> Self {
        let cv_inputs = <M::Params as Params>::CV_INPUTS;
        let voices = match M::VOICING {
            Voicing::Spread(voices) => voices,
            Voicing::PerVoice | Voicing::Mix => 1,
        };
        assert!(voices >= 1 && voices <= VOICES, "too many voices");
        assert!(M::AUDIO_INPUTS.len() + cv_inputs.len() <= MAX_INPUTS, "too many inputs");
        assert!(M::OUTPUTS.len() * voices <= MAX_CHANNELS, "too many outputs");
        assert!(
            M::CHANNELS.inputs as usize == M::AUDIO_INPUTS.len(),
            "AUDIO_INPUTS needs one name for each input channel"
        );
        assert!(
            M::CHANNELS.outputs as usize == M::OUTPUTS.len() * voices,
            "OUTPUTS does not match the output channels"
        );
        assert!(!M::MAIN_OUT || M::OUTPUTS.len() == 2, "the main output needs left and right");
        Self {
            spec: ModuleSpec {
                key: M::KEY,
                name: M::NAME,
                audio_inputs: M::AUDIO_INPUTS,
                cv_inputs,
                outputs: M::OUTPUTS,
                voicing: M::VOICING,
                midi_input: M::MIDI_PORTS.input,
                main_out: M::MAIN_OUT,
            },
            make: Hosted::<M>::boxed,
            params: || M::Params::default().list_all().collect(),
        }
    }

    /// The knobs in the order of the front panel, each with its default value.
    pub fn params(&self) -> Vec<Param> {
        (self.params)()
    }
}
