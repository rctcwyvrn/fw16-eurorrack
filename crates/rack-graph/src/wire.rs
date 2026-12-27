use alloc::vec::Vec;

use crate::{ModuleSpec, Patch, PatchError, Socket};

/// A cable with its names resolved to positions in the patch and numbers of sockets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Wire {
    pub from: usize,
    pub output: usize,
    pub to: usize,
    pub input: usize,
}

/// Resolves the cables of `patch`. `specs` has the description of each module, in patch order.
pub(crate) fn resolve(patch: &Patch, specs: &[&ModuleSpec]) -> Result<Vec<Wire>, PatchError> {
    let find = |socket: &Socket, number: fn(&ModuleSpec, &str) -> Option<usize>| {
        let module = patch.modules.iter().position(|module| module.id == socket.module);
        module
            .and_then(|module| Some((module, number(specs[module], &socket.key)?)))
            .ok_or_else(|| PatchError::UnknownSocket(socket.clone()))
    };
    let mut wires: Vec<Wire> = Vec::with_capacity(patch.cables.len());
    for cable in &patch.cables {
        let (from, output) = find(&cable.from, ModuleSpec::output)?;
        let (to, input) = find(&cable.to, ModuleSpec::input)?;
        if wires.iter().any(|wire| (wire.to, wire.input) == (to, input)) {
            return Err(PatchError::InputTaken(cable.to.clone()));
        }
        wires.push(Wire { from, output, to, input });
    }
    Ok(wires)
}
