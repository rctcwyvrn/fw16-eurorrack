use alloc::boxed::Box;
use rackkit_core::prelude::*;

use crate::{BLOCK, Module};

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
    fn set_param(&mut self, key: &str, value: f32) -> bool {
        self.params.set_checked_by_key(key, value).is_ok()
    }

    fn process(&mut self, block: &mut AudioBlock) {
        let mut events = BlockEvents::new(&[], &self.params);
        self.processor.process_block(block, &self.params, &mut events);
    }
}
