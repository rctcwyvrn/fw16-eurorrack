use daisy_embassy::pins::{SeedPin29, SeedPin30};
use embassy_stm32::Peri;
use embassy_stm32::peripherals::USB_OTG_HS;
use rack_link::ToCard;
use rack_usb_midi::BusState;

use crate::listener::SharedCard;
use crate::{host_port, meter};

static BUS: BusState = BusState::new();

/// The socket for a Korg nano, on pins 36 and 37. Any other USB MIDI device works as well.
#[embassy_executor::task]
pub async fn listen(
    port: Peri<'static, USB_OTG_HS>,
    minus: SeedPin29<'static>,
    plus: SeedPin30<'static>,
    card: &'static SharedCard,
) {
    let port = host_port::start(port, minus, plus);
    rack_usb_midi::listen(port, &BUS, async |midi| {
        card.lock().await.hear(ToCard::Midi(midi), meter::take);
    })
    .await;
}
