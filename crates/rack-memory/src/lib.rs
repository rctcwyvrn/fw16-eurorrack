//! The patch that the card keeps while the power is off.
#![no_std]

extern crate alloc;

mod memory;

pub use memory::{Memory, MemoryError};
