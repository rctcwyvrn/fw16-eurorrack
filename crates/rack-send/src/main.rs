//! Sends a patch to the card and plays it from a MIDI keyboard.

use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use rack_graph::Patch;
use rack_host::midi;
use rack_link::{FromCard, Load, Midi, ToCard};
use rack_send::{Port, send_patch, start_installer};

const USAGE: &str = "usage: rack-send PATCH.json [--port PATH]\n       \
    rack-send --install [--port PATH]\n\n\
    --install restarts the card so that it waits for a new program.\n\
    Without --port it looks for the card. PATH is for example /dev/ttyACM0.";

fn main() -> Result<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let (path, port) = match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["--install"] => return start_installer(None),
        ["--install", "--port", port] | ["--port", port, "--install"] => {
            return start_installer(Some(port));
        }
        [path] if !path.starts_with('-') => (path, None),
        [path, "--port", port] | ["--port", port, path] => (path, Some(port)),
        _ => bail!("{USAGE}"),
    };
    let text = std::fs::read_to_string(path).with_context(|| format!("cannot read {path}"))?;
    let patch: Patch =
        serde_json::from_str(&text).with_context(|| format!("{path} is not a patch"))?;

    let mut port = Port::open(port)?;
    send_patch(&mut port, patch)?;
    println!("the card plays {path}");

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
