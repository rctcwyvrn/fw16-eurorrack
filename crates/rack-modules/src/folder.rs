use rack_graph::{RackModule, UNIT_VOLTS};
use rackkit_core::prelude::*;
use rackkit_dsp::waveshaper::Wavefolder;

#[derive(Params)]
pub struct FolderParams {
    #[param(key = "fold", name = "Fold", default = 25.0, min = 0.0, max = 100.0, unit = "%")]
    pub fold: ParamF32,
    /// 5 V turns the knob all the way
    #[param(key = "cv", name = "Fold CV", min = -5.0, max = 5.0)]
    pub cv: CvInput,
}

/// Folds the peaks of a wave back, which makes a plain sine or triangle bright. High notes with
/// much fold alias.
#[derive(Init)]
pub struct Folder {
    #[init(with = Wavefolder::new())]
    folder: Wavefolder,
}

impl Processor for Folder {
    type Params = FolderParams;
    const NAME: &'static str = "Folder";
    const CHANNELS: ChannelLayout = ChannelLayout::MONO;

    fn process_audio(&mut self, block: &mut AudioBlock, params: &FolderParams) {
        let controls = (params.fold.smoothed(), block.cv(&params.cv));
        block.map_samples_with(controls, |_channel, sample, (fold, cv)| {
            self.folder.set_gain((fold / 100.0 + cv / UNIT_VOLTS).clamp(0.0, 1.0));
            self.folder.process(sample / UNIT_VOLTS) * UNIT_VOLTS
        });
    }
}

impl RackModule for Folder {
    const KEY: &'static str = "folder";
    const AUDIO_INPUTS: &'static [&'static str] = &["in"];
    const OUTPUTS: &'static [&'static str] = &["out"];
}
