use rack_graph::{BLOCK, Block, Engine};
use rackkit_core::prelude::MidiMessage;
use rtrb::Consumer;

/// Cuts the engine's fixed blocks to the size that the sound card asks for.
pub struct Blocks {
    engine: Engine,
    queues: Vec<Consumer<MidiMessage>>,
    left: Block,
    right: Block,
    /// How much of the current block has been played.
    played: usize,
}

impl Blocks {
    pub fn new(engine: Engine, queues: Vec<Consumer<MidiMessage>>) -> Self {
        Self { engine, queues, left: [0.0; BLOCK], right: [0.0; BLOCK], played: BLOCK }
    }

    /// Fills `out` with stereo frames. It runs on the audio thread: no locks and no memory.
    pub fn fill(&mut self, out: &mut [f32]) {
        for frame in out.as_chunks_mut::<2>().0 {
            if self.played == BLOCK {
                for queue in &mut self.queues {
                    while let Ok(message) = queue.pop() {
                        self.engine.midi(message);
                    }
                }
                self.engine.process(&mut self.left, &mut self.right);
                self.played = 0;
            }
            frame[0] = self.left[self.played];
            frame[1] = self.right[self.played];
            self.played += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rack_graph::Patch;
    use rack_modules::CATALOG;

    #[test]
    fn the_size_of_the_buffer_does_not_change_the_sound() {
        let play = |sizes: &[usize]| {
            let mut patch = Patch::default();
            let (vco, output) = (patch.add("vco"), patch.add("output"));
            patch.connect((vco, "out"), (output, "left"));
            let engine = Engine::new(&patch, CATALOG, 48_000.0).unwrap();
            let mut blocks = Blocks::new(engine, Vec::new());
            let mut sound = Vec::new();
            for frames in sizes {
                let mut out = vec![0.0; frames * 2];
                blocks.fill(&mut out);
                sound.extend(out);
            }
            sound
        };
        let whole = play(&[480]);
        assert!(whole.iter().any(|sample| *sample != 0.0));
        assert_eq!(whole, play(&[1, 47, 48, 49, 100, 235]));
    }
}
