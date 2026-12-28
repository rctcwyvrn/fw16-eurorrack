//! The command that makes the card wait for a new program, over a serial port without a card.

use std::io::Read;
use std::thread;
use std::time::Duration;

use rack_link::{Decoder, ToCard};
use rack_send::start_installer;
use serialport::{SerialPort, TTYPort};

/// The card's end, and the path of the computer's end.
fn line() -> (TTYPort, String) {
    let (mut card, computer) = TTYPort::pair().unwrap();
    card.set_timeout(Duration::from_secs(5)).unwrap();
    (card, computer.name().unwrap())
}

/// Waits for the next message.
fn heard(card: &mut TTYPort) -> ToCard {
    let mut decoder = Decoder::new();
    let mut byte = [0];
    loop {
        // the computer may not have opened its end yet
        if card.read_exact(&mut byte).is_err() {
            thread::sleep(Duration::from_millis(5));
        } else if let Some(message) = decoder.push(byte[0]) {
            return message.unwrap();
        }
    }
}

#[test]
fn the_card_goes_away() {
    let (mut card, path) = line();
    let restart = thread::spawn(move || heard(&mut card));
    start_installer(Some(&path)).unwrap();
    assert_eq!(restart.join().unwrap(), ToCard::Install);
}

#[test]
fn a_card_that_stays_is_a_problem() {
    let (mut card, path) = line();
    let stay = thread::spawn(move || {
        heard(&mut card);
        card
    });
    assert!(start_installer(Some(&path)).is_err());
    drop(stay.join().unwrap());
}
