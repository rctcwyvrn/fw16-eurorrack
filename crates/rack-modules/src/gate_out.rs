use rack_graph::UNIT_VOLTS;
use rackkit_core::prelude::AudioBlock;

/// Fills a gate output. With `again`, the gate drops for one sample first, so that an envelope
/// starts again.
pub fn gate(block: &mut AudioBlock, output: usize, high: bool, again: bool) {
    fill(block, output, if high { UNIT_VOLTS } else { 0.0 });
    if again && let Some(first) = block.output(output).and_then(|gate| gate.first_mut()) {
        *first = 0.0;
    }
}

pub fn fill(block: &mut AudioBlock, output: usize, volts: f32) {
    if let Some(output) = block.output(output) {
        output.fill(volts);
    }
}
