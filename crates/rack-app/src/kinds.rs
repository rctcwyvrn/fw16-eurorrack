use std::sync::LazyLock;

use rack_graph::ModuleSpec;
use rack_modules::CATALOG;
use rackkit_core::prelude::Param;

use crate::layout::Layout;

/// A kind of module with everything the window needs to draw it.
pub struct Kind {
    pub spec: &'static ModuleSpec,
    pub params: Vec<Param>,
    pub layout: Layout,
}

static KINDS: LazyLock<Vec<Kind>> = LazyLock::new(|| {
    let kinds = CATALOG.iter().map(|kind| {
        let params = kind.params();
        let layout = Layout::new(&kind.spec, &params);
        Kind { spec: &kind.spec, params, layout }
    });
    kinds.collect()
});

pub fn all() -> &'static [Kind] {
    &KINDS
}

/// The kind with this key. A patch in the window has passed the engine's checks, so its kinds
/// always exist.
pub fn kind(key: &str) -> &'static Kind {
    KINDS.iter().find(|kind| kind.spec.key == key).expect("the engine knows every kind")
}

impl Kind {
    pub fn param(&self, key: &str) -> Option<&Param> {
        self.params.iter().find(|param| param.key() == key)
    }
}
