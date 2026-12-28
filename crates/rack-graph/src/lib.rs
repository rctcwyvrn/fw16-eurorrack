//! The patch format and the engine that plays it.
//!
//! A [`Patch`] is plain data: modules, knob values and cables. [`Engine::new`] checks it against a
//! catalog of [`ModuleKind`]s and builds a running rack. The desktop app and the Daisy firmware
//! share this crate, so it is `no_std`. It allocates only while a patch loads, never while it plays.
#![no_std]

extern crate alloc;

mod cable;
mod engine;
mod error;
mod hosted;
mod kind;
mod knob_map;
mod knob_scale;
mod limits;
mod module;
mod node;
mod order;
mod patch;
mod place;
mod rack_module;
mod spec;
mod voices;
mod wire;

pub use cable::{Cable, Socket};
pub use engine::Engine;
pub use error::PatchError;
pub use kind::ModuleKind;
pub use knob_map::KnobMap;
pub use knob_scale::{position_to_value, value_to_position};
pub use limits::{BLOCK, Block, MAX_CHANNELS, MAX_INPUTS, UNIT_VOLTS, VOICES};
pub use module::Module;
pub use patch::{ModuleEntry, PATCH_VERSION, Patch};
pub use place::Place;
pub use rack_module::RackModule;
pub use spec::{ModuleSpec, Voicing};
