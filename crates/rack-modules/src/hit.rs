use rack_graph::UNIT_VOLTS;

use crate::gate::{Edge, Gate};

/// Reads the trigger of a drum together with its accent.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hit {
    trigger: Gate,
}

impl Hit {
    /// How hard a new hit is, from 0 to 1. `None` if nothing hits at this sample.
    pub fn read(&mut self, trigger: f32, accent: f32) -> Option<f32> {
        let hit = self.trigger.read(trigger) == Edge::Rise;
        hit.then_some((accent / UNIT_VOLTS).clamp(0.0, 1.0))
    }
}
