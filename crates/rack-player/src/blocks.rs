use alloc::boxed::Box;
use alloc::vec::Vec;
use rack_graph::{BLOCK, Block, Engine};
use rtrb::{Consumer, Producer, RingBuffer};

use crate::Command;
use crate::held::Held;

/// A new patch fades out the old one and fades itself in, each in this many samples (5 ms).
const FADE: f32 = 240.0;

/// Plays an engine: carries out commands, and cuts the engine's fixed blocks to the size that the
/// sound card asks for.
pub struct Blocks {
    engine: Box<Engine>,
    queues: Vec<Consumer<Command>>,
    /// The next engine, while the current one fades out.
    next: Option<Box<Engine>>,
    /// Engines that have finished. The audio thread must not free memory, so somebody else does.
    retired: Producer<Box<Engine>>,
    held: Held,
    gain: f32,
    left: Block,
    right: Block,
    /// How much of the current block has been played.
    played: usize,
}

impl Blocks {
    /// Also returns the queue of the engines that were replaced. Empty it now and then: while it
    /// is full, a new engine has to wait.
    pub fn new(
        engine: Box<Engine>,
        queues: Vec<Consumer<Command>>,
    ) -> (Self, Consumer<Box<Engine>>) {
        let (retired, finished) = RingBuffer::new(8);
        let blocks = Self {
            engine,
            queues,
            next: None,
            retired,
            held: Held::new(),
            gain: 1.0,
            left: [0.0; BLOCK],
            right: [0.0; BLOCK],
            played: BLOCK,
        };
        (blocks, finished)
    }

    /// Fills `out` with stereo frames. It runs on the audio thread: no locks and no memory.
    pub fn fill(&mut self, out: &mut [f32]) {
        for frame in out.as_chunks_mut::<2>().0 {
            if self.played == BLOCK {
                self.obey();
                self.engine.process(&mut self.left, &mut self.right);
                self.fade();
                self.played = 0;
            }
            frame[0] = self.left[self.played];
            frame[1] = self.right[self.played];
            self.played += 1;
        }
    }

    /// Carries out the waiting commands. Those behind a swap are meant for the new engine, so they
    /// wait until it plays.
    fn obey(&mut self) {
        for queue in &mut self.queues {
            while self.next.is_none()
                && let Ok(command) = queue.pop()
            {
                match command {
                    Command::Midi(message) => {
                        self.held.hear(message);
                        self.engine.midi(message);
                    }
                    Command::Param { module, key, value } => {
                        self.engine.set_param(module, key, value);
                    }
                    Command::Swap(engine) => self.next = Some(engine),
                }
            }
        }
    }

    fn fade(&mut self) {
        let step = if self.next.is_some() { -1.0 / FADE } else { 1.0 / FADE };
        for (left, right) in self.left.iter_mut().zip(&mut self.right) {
            self.gain = (self.gain + step).clamp(0.0, 1.0);
            *left *= self.gain;
            *right *= self.gain;
        }
        if self.gain == 0.0
            && !self.retired.is_full()
            && let Some(next) = self.next.take()
        {
            let old = core::mem::replace(&mut self.engine, next);
            // there is room: only this thread fills the queue
            let _ = self.retired.push(old);
            self.held.repeat(&mut self.engine);
        }
    }
}
