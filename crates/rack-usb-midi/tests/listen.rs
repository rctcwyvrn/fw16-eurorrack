//! A MIDI device is plugged in, played and pulled out.

mod port;

use std::cell::RefCell;

use embassy_futures::block_on;
use embassy_futures::select::select;
use embassy_time::Timer;
use embassy_usb_driver::host::{DeviceEvent, PipeError};
use port::{KORG, MOUSE, Port};
use rack_usb_midi::{BusState, listen};

/// Runs `script` with a port that is listened to, and returns the messages that arrived.
fn heard(script: impl AsyncFnOnce(&Port)) -> Vec<Vec<u8>> {
    let (port, messages) = (Port::default(), RefCell::new(Vec::new()));
    let state = Box::leak(Box::new(BusState::new()));
    let listening = listen(port.clone(), state, async |midi| {
        messages.borrow_mut().push(midi.as_bytes().to_vec());
    });
    block_on(select(listening, script(&port)));
    messages.into_inner()
}

/// Enough for finding a device, which takes a few milliseconds.
async fn wait() {
    Timer::after_millis(60).await;
}

const NOTE: [u8; 4] = [0x09, 0x90, 60, 100];

#[test]
fn messages_arrive_in_order() {
    let messages = heard(async |port| {
        port.plug_in(KORG);
        port.send(Ok(&[0x09, 0x90, 60, 100, 0x0b, 0xb0, 1, 64, 0x0e, 0xe0, 0, 64]));
        port.send(Ok(&[0x08, 0x80, 60, 0]));
        // another cable of the same device, a program change, the clock, and unused space
        port.send(Ok(&[0x19, 0x99, 36, 1, 0x0c, 0xc0, 5, 0, 0x0f, 0xf8, 0, 0, 0, 0, 0, 0]));
        wait().await;
    });
    let expected: [&[u8]; 7] = [
        &[0x90, 60, 100],
        &[0xb0, 1, 64],
        &[0xe0, 0, 64],
        &[0x80, 60, 0],
        &[0x99, 36, 1],
        &[0xc0, 5],
        &[0xf8],
    ];
    assert_eq!(messages, expected);
}

#[test]
fn pulling_the_cable_ends_what_is_held() {
    let messages = heard(async |port| {
        port.plug_in(KORG);
        // two keys, one of them let go, then the pedal and the bend on another channel
        port.send(Ok(&[0x09, 0x90, 60, 100, 0x09, 0x90, 64, 100, 0x09, 0x90, 60, 0]));
        port.send(Ok(&[0x0b, 0xb2, 64, 127, 0x0e, 0xe2, 0, 90]));
        wait().await;
        port.pull_out();
        wait().await;
    });
    assert_eq!(messages[5..], [[0x80, 64, 0], [0xb2, 64, 0], [0xe2, 0, 64]]);
}

#[test]
fn it_plays_again_after_each_time_it_was_pulled_out() {
    let messages = heard(async |port| {
        // more often than there are addresses
        for _ in 0..200 {
            port.plug_in(KORG);
            port.send(Ok(&NOTE));
            Timer::after_millis(8).await;
            port.pull_out();
            Timer::after_millis(1).await;
        }
    });
    let once = [[0x90, 60, 100], [0x80, 60, 0]];
    assert_eq!(messages, once.repeat(200));
}

#[test]
fn a_loose_plug_starts_the_device_again() {
    let messages = heard(async |port| {
        port.plug_in(KORG);
        port.send(Ok(&NOTE));
        wait().await;
        // the port may report only the new connection
        port.plug_in(KORG);
        wait().await;
        port.send(Ok(&NOTE));
        wait().await;
    });
    assert_eq!(messages, [[0x90, 60, 100], [0x80, 60, 0], [0x90, 60, 100]]);
}

#[test]
fn other_devices_and_damaged_descriptions_do_no_harm() {
    let mut no_length = KORG.to_vec();
    no_length[18] = 0;
    let mut too_long = KORG.to_vec();
    too_long[3] = 0xff;
    for description in [MOUSE, &no_length, &too_long, &KORG[..40], &[]] {
        let messages = heard(async |port| {
            port.plug_in(description);
            wait().await;
            port.pull_out();
            wait().await;
            port.plug_in(KORG);
            port.send(Ok(&NOTE));
            wait().await;
        });
        assert_eq!(messages, [[0x90, 60, 100]], "{description:?}");
    }
}

#[test]
fn failed_transfers_do_not_stop_it() {
    let messages = heard(async |port| {
        port.plug_in(KORG);
        port.send(Err(PipeError::BadResponse));
        port.send(Ok(&[0x09, 0x90, 60]));
        port.send(Ok(&[]));
        port.event(DeviceEvent::Overcurrent);
        wait().await;
        port.send(Ok(&NOTE));
        wait().await;
    });
    assert_eq!(messages, [[0x90, 60, 100]]);
}

#[test]
fn system_exclusive_messages_are_dropped() {
    let messages = heard(async |port| {
        port.plug_in(KORG);
        port.send(Ok(&[0x04, 0xf0, 0x42, 0x40, 0x04, 1, 2, 3, 0x07, 4, 5, 0xf7]));
        port.send(Ok(&[0x05, 0xf7, 0, 0, 0x06, 9, 0xf7, 0]));
        port.send(Ok(&NOTE));
        wait().await;
    });
    assert_eq!(messages, [[0x90, 60, 100]]);
}
