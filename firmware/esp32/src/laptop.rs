use esp_hal::Async;
use esp_hal::peripherals::{GPIO19, GPIO20, USB_DEVICE};
use esp_hal::usb::usb_serial_jtag::{UsbSerialJtag, UsbSerialJtagRx};
use rack_link::{Decoder, ToCard};
use rack_panel::Event;

use crate::EVENTS;

/// The chip's built-in USB serial port. It also installs programs, without pressing a button.
pub fn open(
    port: USB_DEVICE<'static>,
    plus: GPIO20<'static>,
    minus: GPIO19<'static>,
) -> UsbSerialJtag<'static, Async> {
    UsbSerialJtag::new(port, plus, minus, Default::default())
        .expect("these are its pins")
        .into_async()
}

#[embassy_executor::task]
pub async fn listen(mut port: UsbSerialJtagRx<'static, Async>) {
    let mut decoder = Decoder::<ToCard>::new();
    let mut bytes = [0; 64];
    loop {
        let Ok(count) = port.read_async(&mut bytes).await else { continue };
        for byte in &bytes[..count] {
            // a damaged message gets no answer, so the computer knows
            if let Some(Ok(message)) = decoder.push(*byte) {
                EVENTS.send(Event::Laptop(message)).await;
            }
        }
    }
}
