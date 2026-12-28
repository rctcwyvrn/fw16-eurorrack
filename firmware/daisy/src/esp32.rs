use daisy_embassy::pins::{SeedPin13, SeedPin14};
use embassy_stm32::peripherals::USART1;
use embassy_stm32::usart::{BufferedInterruptHandler, BufferedUart, Config};
use embassy_stm32::{Peri, bind_interrupts};
use embedded_io_async::{Read, Write};
use static_cell::ConstStaticCell;

use rack_link::{FromCard, encode};

use crate::listener::{Listener, SharedCard};

bind_interrupts!(struct Interrupts {
    USART1 => BufferedInterruptHandler<USART1>;
});

const BAUD: u32 = 1_000_000;

/// Holds what arrives in 40 ms, while a patch loads.
static RECEIVED: ConstStaticCell<[u8; 4096]> = ConstStaticCell::new([0; 4096]);
static SENDING: ConstStaticCell<[u8; 256]> = ConstStaticCell::new([0; 256]);

/// The serial line to the ESP32, which passes on the switches, the knobs, round MIDI and patches.
#[embassy_executor::task]
pub async fn listen(
    port: Peri<'static, USART1>,
    send: SeedPin13<'static>,
    receive: SeedPin14<'static>,
    card: &'static SharedCard,
) {
    let mut config = Config::default();
    config.baudrate = BAUD;
    let (sending, received) = (SENDING.take(), RECEIVED.take());
    let mut line = BufferedUart::new(port, receive, send, sending, received, Interrupts, config)
        .expect("the speed is possible");
    // it answers with the stored patch, the switches and the knobs
    let _ = line.write_all(&encode(&FromCard::Started)).await;
    let mut listener = Listener::new(card);
    let mut bytes = [0; 64];
    loop {
        // an error means lost bytes, and the listener notices those by itself
        let Ok(count) = line.read(&mut bytes).await else { continue };
        let answers = listener.hear(&bytes[..count]).await;
        let _ = line.write_all(&answers).await;
    }
}
