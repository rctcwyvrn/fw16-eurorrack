use daisy_embassy::pins::{SeedPin13, SeedPin14};
use embassy_stm32::gpio::Pull;
use embassy_stm32::peripherals::USART1;
use embassy_stm32::usart::{BufferedInterruptHandler, BufferedUart, Config};
use embassy_stm32::{Peri, bind_interrupts};
use rack_link::{Midi, ToCard};
use rackkit_core::prelude::MidiParser;
use static_cell::ConstStaticCell;

use crate::listener::SharedCard;
use crate::meter;

bind_interrupts!(struct Interrupts {
    USART1 => BufferedInterruptHandler<USART1>;
});

/// The speed of every round MIDI cable.
const BAUD: u32 = 31_250;

/// Holds what arrives in 300 ms, while a patch loads or is stored.
static RECEIVED: ConstStaticCell<[u8; 1024]> = ConstStaticCell::new([0; 1024]);
static SENDING: ConstStaticCell<[u8; 1]> = ConstStaticCell::new([0]);

/// The round MIDI socket, on pin 15. The library has no buffered port that only receives, so pin 14
/// would send, but nothing does.
#[embassy_executor::task]
pub async fn listen(
    port: Peri<'static, USART1>,
    send: SeedPin13<'static>,
    receive: SeedPin14<'static>,
    card: &'static SharedCard,
) {
    let mut config = Config::default();
    config.baudrate = BAUD;
    // silence if nothing is connected
    config.rx_pull = Pull::Up;
    // each byte counts at once: waiting for more would delay the note
    config.eager_reads = Some(1);
    let (sending, received) = (SENDING.take(), RECEIVED.take());
    let mut line = BufferedUart::new(port, receive, send, sending, received, Interrupts, config)
        .expect("the speed is possible");
    let mut parser = MidiParser::new();
    let mut bytes = [0; 16];
    loop {
        let Ok(count) = embedded_io_async::Read::read(&mut line, &mut bytes).await else {
            // some bytes are lost, so the rest of the message means nothing
            parser = MidiParser::new();
            continue;
        };
        for byte in &bytes[..count] {
            if let Some(message) = parser.push(*byte)
                && let Some(midi) = Midi::new(message.to_raw().as_bytes())
            {
                card.lock().await.hear(ToCard::Midi(midi), meter::take);
            }
        }
    }
}
