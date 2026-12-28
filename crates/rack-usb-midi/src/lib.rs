//! Plays a USB MIDI device, such as a Korg nano, without a computer in between.
#![no_std]

mod listen;
mod sounding;

pub use embassy_usb::host::BusState;
pub use listen::listen;
