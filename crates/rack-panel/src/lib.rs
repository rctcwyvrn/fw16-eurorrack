//! What the ESP32 does, without its pins: it reads switches and knobs, lights the switches, stores
//! the patch and stands between the computer and the Daisy. It is `no_std`, and its tests run on
//! the computer.
#![no_std]

extern crate alloc;

mod grid;
mod knob;
mod lights;
mod memory;
mod relay;
mod switch;

pub use grid::{COLUMNS, ROWS, light, switch};
pub use knob::Knob;
pub use lights::{LIGHTS, lights};
pub use memory::{Memory, MemoryError};
pub use relay::{Action, Event, Relay};
pub use switch::Switch;

pub const SWITCHES: usize = 16;
pub const KNOBS: usize = 4;
