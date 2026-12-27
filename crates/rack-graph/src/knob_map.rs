use alloc::string::String;
use serde::{Deserialize, Serialize};

/// A knob of a MIDI keyboard that turns a knob of a module. It is part of the patch, so the card
/// follows it without the app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnobMap {
    /// The number of the MIDI controller, 0 to 127, on any channel.
    pub controller: u8,
    pub module: u16,
    pub key: String,
}
