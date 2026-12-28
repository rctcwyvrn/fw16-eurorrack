//! Sending the patch to a simulated card on a real (virtual) serial line.

use std::io::{ErrorKind, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rack_graph::Patch;
use rack_link::{Decoder, Load, ToCard, encode};
use rack_modules::CATALOG;
use rack_player::Card;
use serialport::{SerialPort, TTYPort};

use super::bench::Bench;

/// Answers like the Daisy and writes down the patches. It stops when it is dropped.
struct SimulatedCard {
    port: String,
    patches: Arc<Mutex<Vec<Patch>>>,
    running: Arc<AtomicBool>,
}

impl SimulatedCard {
    fn new() -> Self {
        let (mut line, other_end) = TTYPort::pair().unwrap();
        let port = other_end.name().unwrap();
        // or nobody else can open it
        drop(other_end);
        let patches = Arc::new(Mutex::new(Vec::new()));
        let running = Arc::new(AtomicBool::new(true));
        let card = Self { port, patches: patches.clone(), running: running.clone() };
        std::thread::spawn(move || {
            let (mut card, _blocks) = Card::new(CATALOG, 48_000.0);
            let mut decoder = Decoder::<ToCard>::new();
            let mut byte = [0];
            while running.load(Ordering::Relaxed) {
                match line.read(&mut byte) {
                    Ok(1) => {}
                    Err(problem) if problem.kind() == ErrorKind::TimedOut => continue,
                    // nobody has opened the other end
                    _ => {
                        std::thread::sleep(Duration::from_millis(1));
                        continue;
                    }
                }
                let Some(Ok(message)) = decoder.push(byte[0]) else { continue };
                if let ToCard::Patch(patch) = &message {
                    patches.lock().unwrap().push(patch.clone());
                }
                if let Some(answer) = card.hear(message, || Load { average: 0, worst: 0 }) {
                    line.write_all(&encode(&answer)).unwrap();
                }
            }
        });
        card
    }
}

impl Drop for SimulatedCard {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
    }
}

/// Presses the button and returns what the window says in the end.
fn send(bench: &mut Bench) -> String {
    bench.click("Send to card");
    let start = Instant::now();
    while bench.app().status.starts_with("Sending") {
        assert!(start.elapsed() < Duration::from_secs(10), "no answer");
        std::thread::sleep(Duration::from_millis(5));
        bench.window.run();
    }
    bench.app().status.clone()
}

#[test]
fn the_card_gets_the_patch_in_the_window_each_time() {
    let card = SimulatedCard::new();
    let mut bench = Bench::new();
    bench.app().sending.port = Some(card.port.clone());
    bench.add(&["VCO"]);
    assert_eq!(send(&mut bench), "The card plays this patch");
    bench.add(&["VCF"]);
    assert_eq!(send(&mut bench), "The card plays this patch");
    let patches = card.patches.lock().unwrap();
    assert_eq!(patches.len(), 2);
    assert_eq!(patches[0].modules.len(), 1);
    assert_eq!(patches[1], *bench.app().rack.patch());
}

#[test]
fn a_missing_card_is_a_message_and_not_a_crash() {
    let mut bench = Bench::new();
    bench.app().sending.port = Some("/dev/no-such-card".into());
    let status = send(&mut bench);
    assert!(status.starts_with("Cannot send to the card: cannot open /dev/no-such-card"));
    // and it can be tried again
    assert_eq!(send(&mut bench), status);
}
