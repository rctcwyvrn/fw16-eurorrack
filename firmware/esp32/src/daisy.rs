use esp_hal::Async;
use esp_hal::peripherals::{GPIO17, GPIO18, UART1};
use esp_hal::uart::{Config, RxConfig, Uart, UartRx};
use rack_link::{Decoder, FromCard};
use rack_panel::Event;

use crate::EVENTS;

/// The same as in the Daisy's program.
const BAUD: u32 = 1_000_000;

pub fn open(
    port: UART1<'static>,
    send: GPIO17<'static>,
    receive: GPIO18<'static>,
) -> Uart<'static, Async> {
    // Report each byte. Otherwise short messages wait for a pause in the line, and in Espressif's
    // emulator that signal can get lost, so that the line stays silent for good.
    let receive_at_once = RxConfig::default().with_fifo_full_threshold(1);
    Uart::new(port, Config::default().with_baudrate(BAUD).with_rx(receive_at_once))
        .expect("the speed is possible")
        .with_tx(send)
        .with_rx(receive)
        .into_async()
}

#[embassy_executor::task]
pub async fn listen(mut line: UartRx<'static, Async>) {
    let mut decoder = Decoder::<FromCard>::new();
    let mut bytes = [0; 64];
    loop {
        // an error means lost bytes, and the decoder notices those by itself
        let Ok(count) = line.read_async(&mut bytes).await else { continue };
        for byte in &bytes[..count] {
            if let Some(Ok(answer)) = decoder.push(*byte) {
                EVENTS.send(Event::Daisy(answer)).await;
            }
        }
    }
}
