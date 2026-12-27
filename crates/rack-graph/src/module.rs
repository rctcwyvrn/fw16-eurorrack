use rackkit_core::prelude::AudioBlock;

/// One running processor with its type erased.
///
/// RackKit's `Processor` has associated types, so a rack of different processors cannot hold it
/// directly. The engine holds this instead.
pub trait Module: Send {
    /// Sets a knob to a display value. Returns `false` for an unknown key or a value that is not
    /// finite.
    fn set_param(&mut self, key: &str, value: f32) -> bool;

    /// Processes one block. The engine has already attached the CV signals.
    fn process(&mut self, block: &mut AudioBlock);
}
