use std::sync::{Arc, Mutex};

use rack_graph::{Engine, Patch, PatchError};
use rack_host::{Blocks, Command, audio};
use rack_modules::CATALOG;
use rackkit_core::prelude::MidiMessage;
use rtrb::{Consumer, Producer, RingBuffer};

use crate::layout::BALCONY;

pub type MidiQueue = Arc<Mutex<Producer<Command>>>;

/// The window's end of the connection to the audio thread.
pub struct Link {
    commands: Producer<Command>,
    retired: Consumer<Box<Engine>>,
    /// The way in for the MIDI thread. The lock is only between keyboards, never with the audio.
    pub midi: MidiQueue,
}

impl Link {
    /// Starts with an empty rack.
    pub fn new() -> (Self, Blocks) {
        let (commands, from_window) = RingBuffer::new(1024);
        let (midi, from_keyboard) = RingBuffer::new(1024);
        let silence = engine(&Patch::default(), &[]).expect("an empty patch is valid");
        let (blocks, retired) = Blocks::new(silence, vec![from_window, from_keyboard]);
        (Self { commands, retired, midi: Arc::new(Mutex::new(midi)) }, blocks)
    }

    /// Plays another patch. `switches` are held down on the balcony at this moment.
    pub fn play(&mut self, patch: &Patch, switches: &[&str]) -> Result<(), PatchError> {
        let next = engine(patch, switches)?;
        self.send(Command::Swap(next));
        Ok(())
    }

    pub fn turn(&mut self, module: u16, key: &'static str, value: f32) {
        self.send(Command::Param { module, key, value });
    }

    pub fn midi(&mut self, message: MidiMessage) {
        self.send(Command::Midi(message));
    }

    /// Frees the engines that have finished, away from the audio thread.
    pub fn tidy(&mut self) {
        while self.retired.pop().is_ok() {}
    }

    fn send(&mut self, command: Command) {
        self.tidy();
        // full only if the sound has stopped
        let _ = self.commands.push(command);
    }
}

fn engine(patch: &Patch, switches: &[&str]) -> Result<Box<Engine>, PatchError> {
    let mut engine = Box::new(Engine::new(patch, CATALOG, audio::SAMPLE_RATE as f32)?);
    for module in patch.modules.iter().filter(|module| module.kind == BALCONY) {
        for switch in switches {
            engine.set_param(module.id, switch, 1.0);
        }
    }
    Ok(engine)
}
