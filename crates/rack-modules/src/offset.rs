use rack_graph::RackModule;
use rackkit_core::prelude::*;

#[derive(Params)]
pub struct OffsetParams {
    /// Below 0 % it also turns the signal upside down
    #[param(key = "amount", name = "Amount", default = 100.0, min = -100.0, max = 100.0, unit = "%")]
    pub amount: ParamF32,
    #[param(key = "offset", name = "Offset", default = 0.0, min = -5.0, max = 5.0, unit = "V")]
    pub offset: ParamF32,
}

/// Scales, inverts and shifts a signal, to fit a CV to its target. Without a cable at the input it
/// is a constant voltage.
#[derive(Init)]
pub struct Offset;

impl Processor for Offset {
    type Params = OffsetParams;
    const NAME: &'static str = "Offset";
    const CHANNELS: ChannelLayout = ChannelLayout::MONO;

    fn process_audio(&mut self, block: &mut AudioBlock, params: &OffsetParams) {
        let knobs = (params.amount.smoothed(), params.offset.smoothed());
        block.map_samples_with(knobs, |_channel, sample, (amount, offset)| {
            sample * amount / 100.0 + offset
        });
    }
}

impl RackModule for Offset {
    const KEY: &'static str = "offset";
    const AUDIO_INPUTS: &'static [&'static str] = &["in"];
    const OUTPUTS: &'static [&'static str] = &["out"];
}
