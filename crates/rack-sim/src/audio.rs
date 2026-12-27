use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, Stream, StreamConfig};
use rack_graph::Engine;
use rackkit_core::prelude::MidiMessage;
use rtrb::Consumer;

use crate::blocks::Blocks;

/// The rate of the Daisy. Playing at the same rate here keeps the sound the same there.
pub const SAMPLE_RATE: u32 = 48_000;

/// About 5 ms: short enough to feel immediate.
const FRAMES: u32 = 256;

/// Plays `engine` on the default output until the stream is dropped.
pub fn play(engine: Engine, queues: Vec<Consumer<MidiMessage>>) -> Result<Stream> {
    let device =
        cpal::default_host().default_output_device().context("there is no sound output")?;
    let config = StreamConfig {
        channels: 2,
        sample_rate: SAMPLE_RATE,
        buffer_size: BufferSize::Fixed(FRAMES),
    };
    let mut blocks = Blocks::new(engine, queues);
    let stream = device
        .build_output_stream(
            config,
            move |out: &mut [f32], _| blocks.fill(out),
            // the terminal is in raw mode, where a new line does not return to the left
            |problem| eprint!("sound: {problem}\r\n"),
            None,
        )
        .context("the sound output does not take 48 kHz stereo")?;
    stream.play()?;
    Ok(stream)
}
