use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use rackkit_core::prelude::{Event, EventKind, EventList, MidiMessage};

use crate::node::{Node, SILENCE, Scratch, Source, add};
use crate::order::process_order;
use crate::voices::voice_counts;
use crate::wire::resolve;
use crate::{
    Block, KnobMap, MAX_CHANNELS, MAX_INPUTS, ModuleKind, ModuleSpec, PATCH_VERSION, Patch,
    PatchError, Voicing,
};

/// A running patch.
pub struct Engine {
    /// In process order.
    nodes: Vec<Node>,
    /// The newest block of every voice of every output. A reader that runs before its source finds
    /// the previous block here, which is what makes feedback cables work.
    buffers: Vec<Block>,
    scratch: Box<Scratch>,
    /// The messages for the next block.
    midi: EventList,
    knobs: Vec<KnobMap>,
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
                if !node.for_all(|copy| copy.set_param(key, *value)) {
                    return Err(PatchError::BadParam { module: entry.id, key: key.clone() });
                }
            }
            nodes.push(node);
        }
        for KnobMap { module, key, .. } in &patch.knobs {
            let node = nodes.iter().find(|node| node.id == *module);
            if !node.is_some_and(|node| node.copies[0].has_param(key)) {
                return Err(PatchError::BadParam { module: *module, key: key.clone() });
            }
        }
        Ok(Self {
            nodes,
            buffers: vec![SILENCE; buffer_count],
            scratch: Box::new(Scratch {
                outputs: [SILENCE; MAX_CHANNELS],
                sums: [SILENCE; MAX_INPUTS],
            }),
            midi: EventList::new(),
            knobs: patch.knobs.clone(),
            sample_rate,
        })
    }

    /// Turns a knob while the patch plays. Returns `false` if there is no such module or knob, or
    /// if the value is not finite.
    pub fn set_param(&mut self, module: u16, key: &str, value: f32) -> bool {
        let node = self.nodes.iter_mut().find(|node| node.id == module);
        node.is_some_and(|node| node.for_all(|copy| copy.set_param(key, value)))
    }

    /// Plays a MIDI message at the start of the next block. A controller also turns the knobs that
    /// the patch maps to it. Returns `false` if too many messages wait already.
    pub fn midi(&mut self, message: MidiMessage) -> bool {
        if let MidiMessage::ControlChange { controller, value, .. } = message {
            for knob in self.knobs.iter().filter(|knob| knob.controller == controller) {
                if let Some(node) = self.nodes.iter_mut().find(|node| node.id == knob.module) {
                    node.for_all(|copy| copy.set_position(&knob.key, value));
                }
            }
        }
        self.midi.push(Event::new(0, EventKind::Midi(message))).is_ok()
    }

    /// Plays one block and writes the main output.
    pub fn process(&mut self, left: &mut Block, right: &mut Block) {
        *left = SILENCE;
        *right = SILENCE;
        for node in &mut self.nodes {
            node.process(
                &mut self.buffers,
                &mut self.scratch,
                self.midi.as_slice(),
                self.sample_rate,
            );
            if node.spec.main_out {
                for voice in 0..node.voices {
                    add(left, &self.buffers[node.first + voice]);
                    add(right, &self.buffers[node.first + node.voices + voice]);
                }
            }
        }
        self.midi.clear();
    }
}
