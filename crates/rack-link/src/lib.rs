//! The messages between the computer, the ESP32 and the Daisy, and how they travel over a serial
//! line. All three use this crate, so it is `no_std`.
#![no_std]

extern crate alloc;

mod checksum;
mod decoder;
mod encode;
mod message;

pub use decoder::{Broken, Decoder, LONGEST};
pub use encode::encode;
pub use message::{FromCard, LINK_VERSION, Load, Midi, ToCard};
