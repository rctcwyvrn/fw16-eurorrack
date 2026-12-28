//! Sends a patch to the card and plays it from a MIDI keyboard.

mod port;

use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use rack_graph::Patch;
use rack_host::midi;
use rack_link::{FromCard, Load, Midi, ToCard};

use port::Port;

const USAGE: &str = "usage: rack-send PATCH.json [--port PATH]";

fn main() -> Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let (path, port) = match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [path] if !path.starts_with('-') => (path, None),
        [path, "--port", port] | ["--port", port, path] => (path, Some(port)),
        _ => bail!("{USAGE}"),
    };
    let text = std::fs::read_to_string(path).with_context(|| format!("cannot read {path}"))?;
    let patch: Patch =
        serde_json::from_str(&text).with_context(|| format!("{path} is not a patch"))?;

    let mut port = Port::open(port)?;
    match port.ask(&ToCard::Patch(patch))? {
        FromCard::Accepted => println!("the card plays {path}"),
        FromCard::Refused(reason) => bail!("the card refused {path}: {reason}"),
        other => bail!("the card gave an odd answer: {other:?}"),
    }

    let (notes, played) = channel();
    let forward = notes.clone();
    let keyboard = midi::connect(None, move |message| {
        let _ = forward.send(message);
    })?;
    println!("MIDI: {}", keyboard.as_ref().map_or("no keyboard found", |keyboard| &keyboard.name));

    // forgets the work of loading the patch
    port.ask(&ToCard::Load)?;
    let mut asked = Instant::now();
    loop {
        let wait = Duration::from_secs(1).saturating_sub(asked.elapsed());
        match played.recv_timeout(wait) {
            Ok(message) => {
                if let Some(midi) = Midi::new(message.to_raw().as_bytes()) {
                    port.send(&ToCard::Midi(midi))?;
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => unreachable!("`notes` is still here"),
        }
        if asked.elapsed() >= Duration::from_secs(1) {
            asked = Instant::now();
            if let FromCard::Load(Load { average, worst }) = port.ask(&ToCard::Load)? {
                let percent = |load| f32::from(load) / 10.0;
                println!("load {:.1} %, worst {:.1} %", percent(average), percent(worst));
            }
        }
    }
}
