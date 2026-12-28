use alloc::boxed::Box;
use rackkit_core::prelude::*;

use crate::{BLOCK, Module, position_to_value};

/// A processor with its own knob values.
///
/// Each voice has its own copy of the knobs too: smoothing moves forward on every block, so voices
/// that shared one copy would smooth several times too fast.
pub(crate) struct Hosted<P: Processor> {
    processor: Box<P>,
    params: P::Params,
}

impl<P: Processor> Hosted<P> {
    /// # Panics
    ///
    /// If the processor asks for buffer memory, which the rack does not hand out yet.
    pub(crate) fn boxed(sample_rate: f32) -> Box<dyn Module> {
        let config = ProcessConfig::new(sample_rate).with_max_block_frames(BLOCK);
        assert!(P::memory_len(config) == 0, "{} needs buffer memory", P::NAME);
        let params = P::Params::default();
        params.set_sample_rate(sample_rate);
        // made in the heap directly: a large processor would overflow the stack of the Daisy
        let mut processor: Box<P> = rackkit_place::make(sample_rate);
        processor.prepare(config, &params);
        Box::new(Self { processor, params })
    }
}

impl<P: Processor> Module for Hosted<P> {
    fn has_param(&self, key: &str) -> bool {
        self.params.list_all().any(|param| param.key() == key)
    }

    fn set_param(&mut self, key: &str, value: f32) -> bool {
        self.params.set_checked_by_key(key, value).is_ok()
    }

    fn set_position(&mut self, key: &str, position: f32) -> bool {
        let Some(param) = self.params.list_all().find(|param| param.key() == key) else {
            return false;
        };
        self.set_param(key, position_to_value(&param, position))
    }

    fn process(&mut self, block: &mut AudioBlock, events: &[Event]) {
        let mut events = BlockEvents::new(events, &self.params);
        self.processor.process_block(block, &self.params, &mut events);
    }
}
