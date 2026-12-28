use alloc::string::String;
use rack_graph::Patch;
use serde::{Deserialize, Serialize};

/// Both ends must have the same version: the messages carry no description of their layout. Raise
/// it when a message or the patch format changes.
pub const LINK_VERSION: u16 = 2;

/// What the card can be told. It answers each message except the ones for playing, which are
/// too frequent for that.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ToCard {
    /// Asks for [`FromCard::Hello`]. Its layout never changes, so any two versions can greet.
    Hello,
    /// Play this patch.
    Patch(Patch),
    /// Asks for [`FromCard::Load`].
    Load,
    /// Turn a knob of a module, in display units.
    Param { module: u16, key: String, value: f32 },
    /// A switch on the balcony, counted from 0.
    Switch { number: u8, on: bool },
    /// A knob on the balcony, counted from 0. Its position is between 0 and 1.
    Knob { number: u8, position: f32 },
    /// From any keyboard: round MIDI, USB, or one that the computer forwards.
    Midi(Midi),
}

/// The bytes of one short MIDI message. Unused ones are 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Midi {
    pub length: u8,
    pub bytes: [u8; 3],
}

impl Midi {
    /// Returns `None` if there are more than 3 bytes, as in a system exclusive message.
    pub fn new(message: &[u8]) -> Option<Self> {
        let mut bytes = [0; 3];
        bytes.get_mut(..message.len())?.copy_from_slice(message);
        Some(Self { length: message.len() as u8, bytes })
    }

    pub fn as_bytes(&self) -> &[u8] {
        // the length may come from the other end
        &self.bytes[..usize::from(self.length).min(3)]
    }
}

/// What the card answers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FromCard {
    Hello {
        link_version: u16,
    },
    /// The patch is good and plays now.
    Accepted,
    /// The last patch keeps playing. The text says why, for a person.
    Refused(String),
    Load(Load),
    /// Not an answer: the Daisy tells the ESP32 that it has just started and knows nothing.
    Started,
}

/// How busy the card's processor is with sound, in thousandths. At 1000 the sound breaks up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Load {
    /// Since the last question.
    pub average: u16,
    /// The worst block since the last question.
    pub worst: u16,
}
