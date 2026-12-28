use rack_graph::RackModule;
use rackkit_core::prelude::*;
use rackkit_dsp::math::floor;

/// A new note has to be closer than the old one by this many semitones, so that a noisy voltage
/// between two notes does not flutter.
const STICKINESS: f32 = 0.1;

/// New scales go at the end: patch files keep the number.
#[derive(Variants, Clone, Copy, Debug, PartialEq)]
pub enum Scale {
    Chromatic,
    Major,
    Minor,
    #[variant(name = "Major pent.")]
    MajorPentatonic,
    #[variant(name = "Minor pent.")]
    MinorPentatonic,
    Blues,
}

impl Scale {
    /// Semitones above the root, from 0.
    fn notes(self) -> &'static [u8] {
        match self {
            Scale::Chromatic => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            Scale::Major => &[0, 2, 4, 5, 7, 9, 11],
            Scale::Minor => &[0, 2, 3, 5, 7, 8, 10],
            Scale::MajorPentatonic => &[0, 2, 4, 7, 9],
            Scale::MinorPentatonic => &[0, 3, 5, 7, 10],
            Scale::Blues => &[0, 3, 5, 6, 7, 10],
        }
    }

    /// The note of the scale that is closest to a pitch, both in semitones from C4.
    fn nearest(self, semitones: f32, root: f32) -> f32 {
        let octave = root + 12.0 * floor((semitones - root) / 12.0);
        // the pitch can also be closest to the root of the next octave
        let notes = self.notes().iter().map(|note| octave + f32::from(*note));
        notes.fold(octave + 12.0, |best, note| {
            if (note - semitones).abs() < (best - semitones).abs() { note } else { best }
        })
    }
}

#[derive(Params)]
pub struct QuantizerParams {
    #[param(key = "scale", name = "Scale", default = Scale::Major)]
    pub scale: ParamEnum<Scale>,
    /// Semitones above C
    #[param(key = "root", name = "Root", default = 0, min = 0, max = 11)]
    pub root: ParamI32,
}

/// Moves a pitch to the closest note of a scale.
#[derive(Init)]
pub struct Quantizer {
    /// The input that `note` belongs to. Not a number at the start, so the first sample sets it.
    #[init(with = f32::NAN)]
    volts: f32,
    /// In semitones from C4.
    #[init(with = f32::NAN)]
    note: f32,
    #[init(with = (Scale::Major, 0))]
    key: (Scale, i32),
}

impl Processor for Quantizer {
    type Params = QuantizerParams;
    const NAME: &'static str = "Quantizer";
    const CHANNELS: ChannelLayout = ChannelLayout::MONO;

    fn process_audio(&mut self, block: &mut AudioBlock, params: &QuantizerParams) {
        let key = (params.scale.get(), params.root.get());
        if key != self.key {
            // the old note may not be in the new scale
            (self.key, self.volts, self.note) = (key, f32::NAN, f32::NAN);
        }
        let (scale, root) = key;
        let Some((input, output)) = block.pair(0) else { return };
        for (sample, volts) in output.iter_mut().zip(input) {
            if *volts != self.volts {
                self.volts = *volts;
                let semitones = volts * 12.0;
                let nearest = scale.nearest(semitones, root as f32);
                let gain = (self.note - semitones).abs() - (nearest - semitones).abs();
                if self.note.is_nan() || gain > STICKINESS {
                    self.note = nearest;
                }
            }
            *sample = self.note / 12.0;
        }
    }
}

impl RackModule for Quantizer {
    const KEY: &'static str = "quantizer";
    const AUDIO_INPUTS: &'static [&'static str] = &["in"];
    const OUTPUTS: &'static [&'static str] = &["out"];
}
