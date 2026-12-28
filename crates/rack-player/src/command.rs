use alloc::boxed::Box;
use rack_graph::Engine;
use rackkit_core::prelude::MidiMessage;

/// What the audio thread can be told while it plays. Nothing here is freed there: a key is
/// static, and an engine goes back to the sender when the next one replaces it.
pub enum Command {
    Midi(MidiMessage),
    Param { module: u16, key: &'static str, value: f32 },
    Swap(Box<Engine>),
}
