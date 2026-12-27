use rackkit_core::prelude::{AudioBlock, Event};

/// One running processor with its type erased.
///
/// RackKit's `Processor` has associated types, so a rack of different processors cannot hold it
/// directly. The engine holds this instead.
pub trait Module: Send {
    fn has_param(&self, key: &str) -> bool;

    /// Sets a knob to a display value. Returns `false` for an unknown key or a value that is not
    /// finite.
    fn set_param(&mut self, key: &str, value: f32) -> bool;

    /// Turns a knob to a position from 0 to 1, along the scale of the knob. Returns `false` for an
    /// unknown key.
    fn set_position(&mut self, key: &str, position: f32) -> bool;

    /// Processes one block. The engine has already attached the CV signals.
    fn process(&mut self, block: &mut AudioBlock, events: &[Event]);
}
