use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use rack_graph::{Engine, ModuleKind, Patch, PatchError};
use rack_link::{FromCard, LINK_VERSION, Load, ToCard};
use rackkit_core::prelude::MidiMessage;
use rtrb::{Consumer, Producer, RingBuffer};

use crate::{Blocks, Command};

/// The module that stands for the switches and knobs on the back of the laptop.
const BALCONY: &str = "balcony";
const SWITCHES: usize = 16;
const KNOBS: usize = 4;

/// The part of the card that listens to messages. It makes engines and tells the audio thread what
/// to play, so it may allocate and take its time.
pub struct Card {
    catalog: &'static [ModuleKind],
    sample_rate: f32,
    commands: Producer<Command>,
    retired: Consumer<Box<Engine>>,
    modules: Vec<Module>,
    /// What the player holds and where the knobs stand. A new patch has to start from there.
    switches: [bool; SWITCHES],
    /// `None` until the knob has told its position.
    knobs: [Option<f32>; KNOBS],
}

/// A module of the patch that plays.
struct Module {
    id: u16,
    balcony: bool,
    keys: Vec<&'static str>,
}

impl Card {
    /// Starts with an empty rack.
    pub fn new(catalog: &'static [ModuleKind], sample_rate: f32) -> (Self, Blocks) {
        let silence = Engine::new(&Patch::default(), catalog, sample_rate);
        let silence = Box::new(silence.expect("an empty patch is valid"));
        let (commands, queue) = RingBuffer::new(256);
        let (blocks, retired) = Blocks::new(silence, vec![queue]);
        let card = Self {
            catalog,
            sample_rate,
            commands,
            retired,
            modules: Vec::new(),
            switches: [false; SWITCHES],
            knobs: [None; KNOBS],
        };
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
            ToCard::Switch { number, on } => {
                if let Some(switch) = self.switches.get_mut(usize::from(number)) {
                    *switch = on;
                    self.turn_balcony(&switch_key(number.into()), switch_value(on));
                }
            }
            ToCard::Knob { number, position } => {
                if let Some(knob) = self.knobs.get_mut(usize::from(number)) {
                    let position = position.clamp(0.0, 1.0);
                    *knob = Some(position);
                    self.turn_balcony(&knob_key(number.into()), knob_value(position));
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
        let engine = self.engine(patch).map_err(|problem| problem.to_string())?;
        let swap = Command::Swap(Box::new(engine));
        // full only if the sound has stopped or patches come faster than they fade
        self.commands.push(swap).map_err(|_| "the card is busy, try again".to_string())?;
        self.modules = patch
            .modules
            .iter()
            .filter_map(|entry| {
                let kind = self.catalog.iter().find(|kind| kind.spec.key == entry.kind)?;
                let keys = kind.params().iter().map(|param| param.key()).collect();
                Some(Module { id: entry.id, balcony: entry.kind == BALCONY, keys })
            })
            .collect();
        Ok(())
    }

    fn engine(&self, patch: &Patch) -> Result<Engine, PatchError> {
        let mut engine = Engine::new(patch, self.catalog, self.sample_rate)?;
        for module in patch.modules.iter().filter(|module| module.kind == BALCONY) {
            for (number, on) in self.switches.iter().enumerate() {
                engine.set_param(module.id, &switch_key(number), switch_value(*on));
            }
            for (number, position) in self.knobs.iter().enumerate() {
                if let Some(position) = position {
                    engine.set_param(module.id, &knob_key(number), knob_value(*position));
                }
            }
        }
        Ok(engine)
    }

    fn turn_balcony(&mut self, key: &str, value: f32) {
        for module in self.modules.iter().filter(|module| module.balcony) {
            if let Some(key) = module.keys.iter().find(|own| **own == key) {
                let _ = self.commands.push(Command::Param { module: module.id, key, value });
            }
        }
    }
}

fn switch_key(number: usize) -> String {
    format!("switch{}", number + 1)
}

fn switch_value(on: bool) -> f32 {
    if on { 1.0 } else { 0.0 }
}

fn knob_key(number: usize) -> String {
    format!("knob{}", number + 1)
}

/// The balcony's knobs count in percent.
fn knob_value(position: f32) -> f32 {
    position * 100.0
}
