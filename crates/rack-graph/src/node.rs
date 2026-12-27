use alloc::boxed::Box;
use alloc::vec::Vec;
use core::array;
use rackkit_core::prelude::{AudioBlock, Event, Signal};

use crate::{BLOCK, Block, MAX_CHANNELS, MAX_INPUTS, Module, ModuleSpec, Voicing};

pub(crate) const SILENCE: Block = [0.0; BLOCK];

/// The voices of one output, as a range of the engine's buffers.
#[derive(Clone, Copy)]
pub(crate) struct Source {
    pub first: usize,
    pub voices: usize,
}

/// A module in the running rack.
pub(crate) struct Node {
    pub id: u16,
    pub spec: &'static ModuleSpec,
    /// One processor for each voice, or one for all of them.
    pub copies: Vec<Box<dyn Module>>,
    pub voices: usize,
    /// Where the outputs start in the buffers: all voices of output 0, then of output 1.
    pub first: usize,
    pub inputs: [Option<Source>; MAX_INPUTS],
}

/// Memory that the nodes share while they process.
pub(crate) struct Scratch {
    /// Where a processor writes, so it can read its own last output at the same time.
    pub outputs: [Block; MAX_CHANNELS],
    /// The summed voices for the inputs of a [`Voicing::Mix`] module.
    pub sums: [Block; MAX_INPUTS],
}

impl Node {
    /// Applies `set` to every voice. Returns `false` if any of them refused.
    pub fn for_all(&mut self, set: impl Fn(&mut dyn Module) -> bool) -> bool {
        let mut ok = true;
        // not `all`, which stops at the first `false`: every voice must get the value
        for copy in &mut self.copies {
            ok &= set(copy.as_mut());
        }
        ok
    }

    pub fn process(
        &mut self,
        buffers: &mut [Block],
        Scratch { outputs, sums }: &mut Scratch,
        midi: &[Event],
        sample_rate: f32,
    ) {
        let mix = self.spec.voicing == Voicing::Mix;
        if mix {
            for (sum, source) in sums.iter_mut().zip(&self.inputs) {
                *sum = SILENCE;
                for voice in source.iter().flat_map(|s| &buffers[s.first..s.first + s.voices]) {
                    add(sum, voice);
                }
            }
        }

        let events = if self.spec.midi_input { midi } else { &[] };
        let audio_count = self.spec.audio_inputs.len();
        let copies = self.copies.len();
        let channels = self.spec.outputs.len() * self.voices / copies;
        for (copy, module) in self.copies.iter_mut().enumerate() {
            outputs[..channels].fill(SILENCE);
            {
                let input = |number: usize| -> Option<&[f32]> {
                    let source = self.inputs.get(number).copied().flatten()?;
                    Some(match (mix, source.voices) {
                        (true, _) => &sums[number],
                        // a mono cable feeds every voice
                        (false, 1) => &buffers[source.first],
                        (false, voices) if copy < voices => &buffers[source.first + copy],
                        (false, _) => &SILENCE,
                    })
                };
                let audio: [&[f32]; MAX_INPUTS] =
                    array::from_fn(|number| input(number).unwrap_or(&SILENCE));
                let cv: [Option<Signal>; MAX_INPUTS] =
                    array::from_fn(|number| input(audio_count + number).map(Signal::samples));
                let mut free = outputs.iter_mut();
                let mut channel: [&mut [f32]; MAX_CHANNELS] =
                    array::from_fn(|_| free.next().map_or(&mut [][..], |block| &mut block[..]));
                let mut block = AudioBlock::new(
                    &audio[..audio_count],
                    &mut channel[..channels],
                    BLOCK,
                    sample_rate,
                )
                .with_cv_signals(&cv);
                module.process(&mut block, events);
            }
            // with one copy the channels are already in the order of the buffers
            for (channel, output) in outputs[..channels].iter().enumerate() {
                buffers[self.first + channel * copies + copy] = *output;
            }
        }
    }
}

pub(crate) fn add(sum: &mut Block, block: &Block) {
    for (sum, sample) in sum.iter_mut().zip(block) {
        *sum += sample;
    }
}
