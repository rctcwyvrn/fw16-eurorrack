//! The modules of the rack. Each file has one RackKit processor.
#![no_std]

mod output;
mod vca;
mod vco;

pub use output::Output;
pub use vca::Vca;
pub use vco::Vco;

use rack_graph::ModuleKind;

/// Every kind of module that a patch can use.
pub static CATALOG: &[ModuleKind] =
    &[ModuleKind::of::<Vco>(), ModuleKind::of::<Vca>(), ModuleKind::of::<Output>()];
