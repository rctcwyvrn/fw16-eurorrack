use alloc::vec::Vec;

use crate::Voicing;
use crate::wire::Wire;

/// How many voices each module puts out. `voicings` has the modules in patch order.
///
/// Voices spread along the cables until nothing changes. Counts only grow and have a limit, so this
/// also ends for loops.
pub(crate) fn voice_counts(voicings: &[Voicing], wires: &[Wire]) -> Vec<usize> {
    let mut counts: Vec<usize> = voicings
        .iter()
        .map(|voicing| match voicing {
            Voicing::Spread(voices) => *voices,
            Voicing::PerVoice | Voicing::Mix => 1,
        })
        .collect();
    let mut changed = true;
    while changed {
        changed = false;
        for wire in wires {
            if voicings[wire.to] == Voicing::PerVoice && counts[wire.from] > counts[wire.to] {
                counts[wire.to] = counts[wire.from];
                changed = true;
            }
        }
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;
    use Voicing::{Mix, PerVoice, Spread};

    #[test]
    fn voices_spread_until_a_mix() {
        let wire = |from, to| Wire { from, output: 0, to, input: 0 };
        // the cables are listed backwards, so one pass is not enough
        let wires = [wire(3, 4), wire(2, 3), wire(1, 2), wire(0, 1)];
        let counts = voice_counts(&[Spread(4), PerVoice, PerVoice, Mix, PerVoice], &wires);
        assert_eq!(counts, [4, 4, 4, 1, 1]);
    }
}
