use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use core::array;
use rackkit_core::prelude::{AudioBlock, Signal};

use crate::order::process_order;
use crate::voices::voice_counts;
use crate::wire::resolve;
use crate::{
    BLOCK, Block, MAX_CHANNELS, MAX_INPUTS, Module, ModuleKind, ModuleSpec, PATCH_VERSION, Patch,
    PatchError, Voicing,
};

const SILENCE: Block = [0.0; BLOCK];

/// The voices of one output, as a range of `Engine::buffers`.
#[derive(Clone, Copy)]
struct Source {
    first: usize,
    voices: usize,
}

/// A module in the running rack.
struct Node {
    id: u16,
    spec: &'static ModuleSpec,
    /// One processor for each voice, or one for all of them.
    copies: Vec<Box<dyn Module>>,
    voices: usize,
    /// Where the outputs start in `Engine::buffers`: all voices of output 0, then of output 1.
    first: usize,
    inputs: [Option<Source>; MAX_INPUTS],
}

/// A running patch.
pub struct Engine {
    /// In process order.
    nodes: Vec<Node>,
    /// The newest block of every voice of every output. A reader that runs before its source finds
    /// the previous block here, which is what makes feedback cables work.
    buffers: Vec<Block>,
    /// Where a processor writes, so it can read its own last output at the same time.
    outputs: Box<[Block]>,
    /// The summed voices for the inputs of a [`Voicing::Mix`] module.
    sums: Box<[Block]>,
    sample_rate: f32,
}

impl Engine {
    /// Checks `patch` and builds it from the kinds in `catalog`. This allocates, so do it outside
    /// the audio thread.
    pub fn new(
        patch: &Patch,
        catalog: &'static [ModuleKind],
        sample_rate: f32,
    ) -> Result<Self, PatchError> {
        if patch.version != PATCH_VERSION {
            return Err(PatchError::Version(patch.version));
        }
        let mut kinds = Vec::with_capacity(patch.modules.len());
        for (i, entry) in patch.modules.iter().enumerate() {
            if patch.modules[..i].iter().any(|other| other.id == entry.id) {
                return Err(PatchError::DuplicateModule(entry.id));
            }
            let kind = catalog.iter().find(|kind| kind.spec.key == entry.kind);
            kinds.push(kind.ok_or_else(|| PatchError::UnknownKind {
                module: entry.id,
                kind: entry.kind.clone(),
            })?);
        }

        let specs: Vec<&ModuleSpec> = kinds.iter().map(|kind| &kind.spec).collect();
        let voicings: Vec<Voicing> = specs.iter().map(|spec| spec.voicing).collect();
        let wires = resolve(patch, &specs)?;
        let voices = voice_counts(&voicings, &wires);
        let mut firsts = Vec::with_capacity(kinds.len());
        let mut buffer_count = 0;
        for (spec, voices) in specs.iter().zip(&voices) {
            firsts.push(buffer_count);
            buffer_count += spec.outputs.len() * voices;
        }

        let mut nodes = Vec::with_capacity(kinds.len());
        for module in process_order(kinds.len(), &wires) {
            let entry = &patch.modules[module];
            let copies = match voicings[module] {
                Voicing::PerVoice => voices[module],
                Voicing::Mix | Voicing::Spread(_) => 1,
            };
            let mut node = Node {
                id: entry.id,
                spec: &kinds[module].spec,
                copies: (0..copies).map(|_| (kinds[module].make)(sample_rate)).collect(),
                voices: voices[module],
                first: firsts[module],
                inputs: [None; MAX_INPUTS],
            };
            for wire in wires.iter().filter(|wire| wire.to == module) {
                node.inputs[wire.input] = Some(Source {
                    first: firsts[wire.from] + wire.output * voices[wire.from],
                    voices: voices[wire.from],
                });
            }
            for (key, value) in &entry.params {
                if !node.set_param(key, *value) {
                    return Err(PatchError::BadParam { module: entry.id, key: key.clone() });
                }
            }
            nodes.push(node);
        }
        Ok(Self {
            nodes,
            buffers: vec![SILENCE; buffer_count],
            outputs: vec![SILENCE; MAX_CHANNELS].into_boxed_slice(),
            sums: vec![SILENCE; MAX_INPUTS].into_boxed_slice(),
            sample_rate,
        })
    }

    /// Turns a knob while the patch plays. Returns `false` if there is no such module or knob, or
    /// if the value is not finite.
    pub fn set_param(&mut self, module: u16, key: &str, value: f32) -> bool {
        let node = self.nodes.iter_mut().find(|node| node.id == module);
        node.is_some_and(|node| node.set_param(key, value))
    }

    /// Plays one block and writes the main output.
    pub fn process(&mut self, left: &mut Block, right: &mut Block) {
        *left = SILENCE;
        *right = SILENCE;
        let Self { nodes, buffers, outputs, sums, sample_rate } = self;
        for node in nodes {
            node.process(buffers, outputs, sums, *sample_rate);
            if node.spec.main_out {
                for voice in 0..node.voices {
                    add(left, &buffers[node.first + voice]);
                    add(right, &buffers[node.first + node.voices + voice]);
                }
            }
        }
    }
}

impl Node {
    fn set_param(&mut self, key: &str, value: f32) -> bool {
        let mut ok = true;
        // not `all`, which stops at the first `false`: every voice must get the value
        for copy in &mut self.copies {
            ok &= copy.set_param(key, value);
        }
        ok
    }

    fn process(
        &mut self,
        buffers: &mut [Block],
        outputs: &mut [Block],
        sums: &mut [Block],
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
                module.process(&mut block);
            }
            // with one copy the channels are already in the order of the buffers
            for (channel, output) in outputs[..channels].iter().enumerate() {
                buffers[self.first + channel * copies + copy] = *output;
            }
        }
    }
}

fn add(sum: &mut Block, block: &Block) {
    for (sum, sample) in sum.iter_mut().zip(block) {
        *sum += sample;
    }
}
