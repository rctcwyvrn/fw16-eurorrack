use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use rack_graph::{Engine, ModuleKind, Patch};
use rack_link::{FromCard, LINK_VERSION, Load, ToCard};
use rackkit_core::prelude::MidiMessage;
use rtrb::{Consumer, Producer, RingBuffer};

use crate::{Blocks, Command};

/// The part of the card that listens to messages. It makes engines and tells the audio thread what
/// to play, so it may allocate and take its time.
pub struct Card {
    catalog: &'static [ModuleKind],
    sample_rate: f32,
    commands: Producer<Command>,
    retired: Consumer<Box<Engine>>,
    modules: Vec<Module>,
}

/// A module of the patch that plays.
struct Module {
    id: u16,
    keys: Vec<&'static str>,
}

impl Card {
    /// Starts with an empty rack.
    pub fn new(catalog: &'static [ModuleKind], sample_rate: f32) -> (Self, Blocks) {
        let silence = Engine::new(&Patch::default(), catalog, sample_rate);
        let silence = Box::new(silence.expect("an empty patch is valid"));
        let (commands, queue) = RingBuffer::new(256);
        let (blocks, retired) = Blocks::new(silence, vec![queue]);
        let card = Self { catalog, sample_rate, commands, retired, modules: Vec::new() };
        (card, blocks)
    }

    /// Whether no patch with a module has arrived yet.
    pub fn is_empty(&self) -> bool {
        self.modules.is_empty()
    }

    /// Obeys a message and returns the answer, if it gets one. `load` measures the processor.
    pub fn hear(&mut self, message: ToCard, load: impl FnOnce() -> Load) -> Option<FromCard> {
        // frees the engines that have finished
        while self.retired.pop().is_ok() {}
        match message {
            ToCard::Hello => return Some(FromCard::Hello { link_version: LINK_VERSION }),
            // the hardware's part, and this one knows no hardware
            ToCard::Install => {}
            ToCard::Load => return Some(FromCard::Load(load())),
            ToCard::Patch(patch) => {
                return Some(match self.play(&patch) {
                    Ok(()) => FromCard::Accepted,
                    Err(problem) => FromCard::Refused(problem),
                });
            }
            ToCard::Param { module, key, value } => {
                let module = self.modules.iter().find(|other| other.id == module);
                let key = module.and_then(|module| module.keys.iter().find(|own| **own == key));
                if let (Some(module), Some(key)) = (module, key) {
                    let command = Command::Param { module: module.id, key, value };
                    let _ = self.commands.push(command);
                }
            }
            ToCard::Midi(midi) => {
                if let Some(message) = MidiMessage::from_bytes(midi.as_bytes()) {
                    let _ = self.commands.push(Command::Midi(message));
                }
            }
        }
        None
    }

    fn play(&mut self, patch: &Patch) -> Result<(), String> {
        let engine = Engine::new(patch, self.catalog, self.sample_rate)
            .map_err(|problem| problem.to_string())?;
        let swap = Command::Swap(Box::new(engine));
        // full only if the sound has stopped or patches come faster than they fade
        self.commands.push(swap).map_err(|_| "the card is busy, try again".to_string())?;
        self.modules = patch
            .modules
            .iter()
            .filter_map(|entry| {
                let kind = self.catalog.iter().find(|kind| kind.spec.key == entry.kind)?;
                let keys = kind.params().iter().map(|param| param.key()).collect();
                Some(Module { id: entry.id, keys })
            })
            .collect();
        Ok(())
    }
}
