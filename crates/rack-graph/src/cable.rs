use alloc::string::String;
use serde::{Deserialize, Serialize};

/// One end of a cable: a socket of a module, by name.
///
/// Sockets are named, not numbered, so that adding one to a module does not break saved patches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Socket {
    /// The id of the module in the patch.
    pub module: u16,
    /// The key of the socket, for example `"pitch"`.
    pub key: String,
}

impl Socket {
    pub fn new(module: u16, key: &str) -> Self {
        Self { module, key: key.into() }
    }
}

/// A cable from an output to an input. An output can feed many cables; an input takes only one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cable {
    pub from: Socket,
    pub to: Socket,
}
