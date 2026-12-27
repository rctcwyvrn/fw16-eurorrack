use alloc::vec;
use alloc::vec::Vec;

use crate::wire::Wire;

/// The order in which to process `count` modules, so that each runs after the modules that feed it.
///
/// A loop has no such order. The search then breaks it at one cable, whose reader runs first and
/// sees the previous block: a delay of one block. Only cables inside a loop can get this delay.
pub(crate) fn process_order(count: usize, wires: &[Wire]) -> Vec<usize> {
    let mut sources = vec![Vec::new(); count];
    for wire in wires {
        sources[wire.to].push(wire.from);
    }
    let mut order = Vec::with_capacity(count);
    let mut seen = vec![false; count];
    // depth first with its own stack: a long chain must not overflow the stack of the Daisy
    let mut stack: Vec<(usize, usize)> = Vec::new();
    for root in 0..count {
        if seen[root] {
            continue;
        }
        seen[root] = true;
        stack.push((root, 0));
        while let Some((module, next)) = stack.last_mut() {
            if let Some(&source) = sources[*module].get(*next) {
                *next += 1;
                if !seen[source] {
                    seen[source] = true;
                    stack.push((source, 0));
                }
            } else {
                order.push(*module);
                stack.pop();
            }
        }
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wire(from: usize, to: usize) -> Wire {
        Wire { from, output: 0, to, input: 0 }
    }

    #[test]
    fn sources_run_first() {
        assert_eq!(process_order(3, &[wire(2, 1), wire(1, 0)]), [2, 1, 0]);
    }

    #[test]
    fn a_loop_does_not_delay_the_modules_after_it() {
        // 1 and 2 form a loop, and 1 feeds 0
        let order = process_order(3, &[wire(1, 0), wire(2, 1), wire(1, 2)]);
        assert_eq!(order, [2, 1, 0]);
    }

    #[test]
    fn a_module_can_feed_itself() {
        assert_eq!(process_order(1, &[wire(0, 0)]), [0]);
    }
}
