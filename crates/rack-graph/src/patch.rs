use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

use crate::{Cable, KnobMap, Place, Socket};

/// The version of the patch format this crate reads and writes.
pub const PATCH_VERSION: u32 = 1;

/// A saved rack: the file on disk and the data sent to the card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Patch {
    pub version: u32,
    pub modules: Vec<ModuleEntry>,
    pub cables: Vec<Cable>,
    #[serde(default)]
    pub knobs: Vec<KnobMap>,
}

/// One module in a patch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModuleEntry {
    /// Unique in the patch. Cables refer to it.
    pub id: u16,
    /// The key of the module kind, for example `"vco"`.
    pub kind: String,
    /// Knob values in display units. Knobs that are not here keep their default.
    #[serde(default)]
    pub params: BTreeMap<String, f32>,
    /// The Daisy that runs the module. Reserved: the engine ignores it until there are two.
    #[serde(default)]
    pub chip: u8,
    /// Always written: the format on the way to the card cannot leave a field out.
    #[serde(default)]
    pub place: Option<Place>,
}

impl Default for Patch {
    fn default() -> Self {
        Self { version: PATCH_VERSION, modules: Vec::new(), cables: Vec::new(), knobs: Vec::new() }
    }
}

impl Patch {
    /// Adds a module with the next free id and returns the id.
    pub fn add(&mut self, kind: &str) -> u16 {
        let id = self.modules.iter().map(|module| module.id + 1).max().unwrap_or(0);
        self.modules.push(ModuleEntry {
            id,
            kind: kind.into(),
            params: BTreeMap::new(),
            chip: 0,
            place: None,
        });
        id
    }

    /// Adds a cable from an output to an input. [`Engine::new`](crate::Engine::new) checks it.
    pub fn connect(&mut self, from: (u16, &str), to: (u16, &str)) {
        self.cables.push(Cable { from: Socket::new(from.0, from.1), to: Socket::new(to.0, to.1) });
    }
}
