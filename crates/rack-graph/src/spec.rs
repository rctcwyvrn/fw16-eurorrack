use rackkit_core::prelude::CvInfo;

/// How a module handles cables that carry several voices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Voicing {
    /// One copy of the processor for each voice of its widest input. The default.
    PerVoice,
    /// One copy, whose inputs get the sum of all voices, for example a mixer or the output.
    Mix,
    /// One copy that makes this many voices itself, for example a MIDI input. The processor has a
    /// channel for each voice of each output: all voices of the first output, then of the second.
    Spread(usize),
}

/// What the engine and the app need to know about a kind of module.
#[derive(Debug)]
pub struct ModuleSpec {
    /// The permanent key in patch files.
    pub key: &'static str,
    /// The name on the front panel.
    pub name: &'static str,
    pub audio_inputs: &'static [&'static str],
    pub cv_inputs: &'static [CvInfo],
    pub outputs: &'static [&'static str],
    pub voicing: Voicing,
    /// The module gets the messages of the MIDI keyboard.
    pub midi_input: bool,
    /// The first two outputs go to the left and right speaker.
    pub main_out: bool,
}

impl ModuleSpec {
    /// The number of an input: audio inputs first, then CV inputs.
    pub fn input(&self, key: &str) -> Option<usize> {
        let audio = self.audio_inputs.iter().copied();
        let cv = self.cv_inputs.iter().map(CvInfo::key);
        audio.chain(cv).position(|input| input == key)
    }

    /// The number of an output.
    pub fn output(&self, key: &str) -> Option<usize> {
        self.outputs.iter().position(|output| *output == key)
    }
}
