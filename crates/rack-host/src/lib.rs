//! Runs the engine on the computer. The player and the rack window share this crate.

pub mod audio;
mod keys;
pub mod midi;

pub use keys::Keys;
pub use rack_player::{Blocks, Command};
