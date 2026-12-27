use alloc::string::String;
use core::fmt;

use crate::Socket;

/// Why a patch cannot be loaded.
#[derive(Debug, Clone, PartialEq)]
pub enum PatchError {
    /// The patch was saved in a format this build does not read.
    Version(u32),
    DuplicateModule(u16),
    UnknownKind {
        module: u16,
        kind: String,
    },
    /// The module has no such knob, or the value is not a finite number.
    BadParam {
        module: u16,
        key: String,
    },
    /// A cable names a module or a socket that does not exist.
    UnknownSocket(Socket),
    /// Two cables end in the same input. Combine them with a mixer instead.
    InputTaken(Socket),
}

impl fmt::Display for PatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Version(version) => write!(f, "patch format {version} is not supported"),
            Self::DuplicateModule(id) => write!(f, "two modules have the id {id}"),
            Self::UnknownKind { module, kind } => {
                write!(f, "module {module} has the unknown kind \"{kind}\"")
            }
            Self::BadParam { module, key } => {
                write!(f, "module {module} cannot set the knob \"{key}\"")
            }
            Self::UnknownSocket(socket) => {
                write!(f, "module {} has no socket \"{}\"", socket.module, socket.key)
            }
            Self::InputTaken(socket) => {
                write!(f, "input \"{}\" of module {} has two cables", socket.key, socket.module)
            }
        }
    }
}

impl core::error::Error for PatchError {}
