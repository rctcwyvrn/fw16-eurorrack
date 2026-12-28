use esp_hal::peripherals::{GPIO16, UART2};
use esp_hal::uart::{Config, UartRx};
use rack_link::Midi;
use rack_panel::Event;
use rackkit_core::prelude::MidiParser;

use crate::EVENTS;

/// The speed of every round MIDI cable.
const BAUD: u32 = 31_250;

/// The round MIDI socket.
#[embassy_executor::task]
pub async fn listen(port: UART2<'static>, pin: GPIO16<'static>) {
    // each byte counts at once: waiting for more would delay the note
    let config = Config::default().with_baudrate(BAUD);
    let mut line =
        UartRx::new(port, config).expect("the speed is possible").with_rx(pin).into_async();
    let mut parser = MidiParser::new();
    let mut byte = [0];
    loop {
        if line.read_async(&mut byte).await.is_err() {
            // some bytes are lost, so the rest of the message means nothing
            parser = MidiParser::new();
            continue;
        }
        if let Some(message) = parser.push(byte[0])
            && let Some(midi) = Midi::new(message.to_raw().as_bytes())
        {
            EVENTS.send(Event::Midi(midi)).await;
        }
    }
}
