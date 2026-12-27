//! Plays a patch file.

mod args;
mod audio;
mod blocks;
mod keyboard;
mod keys;
mod midi;

use anyhow::{Context, Result};
use rack_graph::{Engine, Patch};
use rack_modules::CATALOG;

use args::Args;

fn main() -> Result<()> {
    let args = match Args::parse(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(problem) => {
            eprintln!("{problem}\n\n{}", args::USAGE);
            std::process::exit(2);
        }
    };
    let Some(path) = &args.patch else {
        for port in midi::ports()? {
            println!("{port}");
        }
        return Ok(());
    };

    let text = std::fs::read_to_string(path).with_context(|| format!("cannot read {path}"))?;
    let patch: Patch =
        serde_json::from_str(&text).with_context(|| format!("{path} is not a patch"))?;
    let engine = Engine::new(&patch, CATALOG, audio::SAMPLE_RATE as f32)
        .with_context(|| format!("cannot load {path}"))?;

    // each queue has one writer, so that no thread ever waits for another
    let (from_midi, midi_queue) = rtrb::RingBuffer::new(256);
    let (from_keys, keys_queue) = rtrb::RingBuffer::new(256);
    // these stop when they are dropped, so they stay until the end
    let _stream = audio::play(engine, vec![midi_queue, keys_queue])?;
    let _midi = midi::connect(args.midi.as_deref(), from_midi)?;
    keyboard::run(from_keys)
}
