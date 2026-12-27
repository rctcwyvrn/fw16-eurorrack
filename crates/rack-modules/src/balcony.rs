use rack_graph::{RackModule, UNIT_VOLTS};
use rackkit_core::prelude::*;

const SWITCHES: usize = 16;
const KNOBS: usize = 4;
const PITCH: usize = SWITCHES + KNOBS;
const GATE: usize = PITCH + 1;

/// The app or the ESP32 sets these when someone touches the panel.
#[derive(Params)]
pub struct BalconyParams {
    #[param(key = "switch1", name = "Switch 1", default = false)]
    pub switch1: ParamBool,
    #[param(key = "switch2", name = "Switch 2", default = false)]
    pub switch2: ParamBool,
    #[param(key = "switch3", name = "Switch 3", default = false)]
    pub switch3: ParamBool,
    #[param(key = "switch4", name = "Switch 4", default = false)]
    pub switch4: ParamBool,
    #[param(key = "switch5", name = "Switch 5", default = false)]
    pub switch5: ParamBool,
    #[param(key = "switch6", name = "Switch 6", default = false)]
    pub switch6: ParamBool,
    #[param(key = "switch7", name = "Switch 7", default = false)]
    pub switch7: ParamBool,
    #[param(key = "switch8", name = "Switch 8", default = false)]
    pub switch8: ParamBool,
    #[param(key = "switch9", name = "Switch 9", default = false)]
    pub switch9: ParamBool,
    #[param(key = "switch10", name = "Switch 10", default = false)]
    pub switch10: ParamBool,
    #[param(key = "switch11", name = "Switch 11", default = false)]
    pub switch11: ParamBool,
    #[param(key = "switch12", name = "Switch 12", default = false)]
    pub switch12: ParamBool,
    #[param(key = "switch13", name = "Switch 13", default = false)]
    pub switch13: ParamBool,
    #[param(key = "switch14", name = "Switch 14", default = false)]
    pub switch14: ParamBool,
    #[param(key = "switch15", name = "Switch 15", default = false)]
    pub switch15: ParamBool,
    #[param(key = "switch16", name = "Switch 16", default = false)]
    pub switch16: ParamBool,
    #[param(key = "knob1", name = "Knob 1", default = 0.0, min = 0.0, max = 100.0, unit = "%")]
    pub knob1: ParamF32,
    #[param(key = "knob2", name = "Knob 2", default = 0.0, min = 0.0, max = 100.0, unit = "%")]
    pub knob2: ParamF32,
    #[param(key = "knob3", name = "Knob 3", default = 0.0, min = 0.0, max = 100.0, unit = "%")]
    pub knob3: ParamF32,
    #[param(key = "knob4", name = "Knob 4", default = 0.0, min = 0.0, max = 100.0, unit = "%")]
    pub knob4: ParamF32,
}

impl BalconyParams {
    fn switches(&self) -> [bool; SWITCHES] {
        [
            &self.switch1,
            &self.switch2,
            &self.switch3,
            &self.switch4,
            &self.switch5,
            &self.switch6,
            &self.switch7,
            &self.switch8,
            &self.switch9,
            &self.switch10,
            &self.switch11,
            &self.switch12,
            &self.switch13,
            &self.switch14,
            &self.switch15,
            &self.switch16,
        ]
        .map(ParamBool::get)
    }
}

/// The switches and knobs on the back of the laptop.
///
/// Each switch has its own gate. `pitch` and `gate` also turn them into a small keyboard: switch 1
/// is C4, each next one is a semitone higher, and the last switch pressed sounds.
#[derive(Init)]
pub struct Balcony {
    before: [bool; SWITCHES],
    playing: Option<usize>,
    /// The last note, which keeps its pitch while it fades out.
    volts: f32,
}

impl Processor for Balcony {
    type Params = BalconyParams;
    const NAME: &'static str = "Balcony";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, GATE as u8 + 1);

    fn process_audio(&mut self, block: &mut AudioBlock, params: &BalconyParams) {
        let now = params.switches();
        let pressed = (0..SWITCHES).rev().find(|&i| now[i] && !self.before[i]);
        self.before = now;
        if pressed.is_some() {
            self.playing = pressed;
        } else if !self.playing.is_some_and(|switch| now[switch]) {
            self.playing = now.iter().rposition(|on| *on);
        }
        if let Some(switch) = self.playing {
            self.volts = switch as f32 / 12.0;
        }

        for (switch, on) in now.into_iter().enumerate() {
            fill(block, switch, if on { UNIT_VOLTS } else { 0.0 });
        }
        let knobs = [&params.knob1, &params.knob2, &params.knob3, &params.knob4];
        for (knob, param) in knobs.into_iter().enumerate() {
            let position = param.smoothed();
            if let Some(output) = block.output(SWITCHES + knob) {
                for (i, sample) in output.iter_mut().enumerate() {
                    *sample = position.at(i) / 100.0 * UNIT_VOLTS;
                }
            }
        }
        fill(block, PITCH, self.volts);
        fill(block, GATE, if self.playing.is_some() { UNIT_VOLTS } else { 0.0 });
        if pressed.is_some() {
            // a gap of one sample, so that an envelope starts again for each press
            if let Some(first) = block.output(GATE).and_then(|gate| gate.first_mut()) {
                *first = 0.0;
            }
        }
    }
}

fn fill(block: &mut AudioBlock, output: usize, volts: f32) {
    if let Some(output) = block.output(output) {
        output.fill(volts);
    }
}

impl RackModule for Balcony {
    const KEY: &'static str = "balcony";
    const OUTPUTS: &'static [&'static str] = &[
        "switch1", "switch2", "switch3", "switch4", "switch5", "switch6", "switch7", "switch8",
        "switch9", "switch10", "switch11", "switch12", "switch13", "switch14", "switch15",
        "switch16", "knob1", "knob2", "knob3", "knob4", "pitch", "gate",
    ];
}
