use serde::{Deserialize, Serialize};

/// Where a module sits in the rack. The app counts columns in its own unit; the engine ignores it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    pub row: u16,
    pub column: u16,
}
