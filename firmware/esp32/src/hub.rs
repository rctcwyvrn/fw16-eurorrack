use embassy_time::{Duration, Instant, with_timeout};
use embedded_io_async::Write;
use esp_hal::Async;
use esp_hal::uart::UartTx;
use esp_hal::usb::usb_serial_jtag::UsbSerialJtagTx;
use rack_link::encode;
use rack_panel::{Action, Event, Relay};

use crate::patch::PatchMemory;
use crate::{EVENTS, lights};

/// The computer may be off or may not listen. The music must not wait for it.
const LAPTOP_PATIENCE: Duration = Duration::from_millis(100);

/// Takes the events one after the other and does what the relay says.
pub async fn run(
    mut relay: Relay,
    mut memory: Option<PatchMemory>,
    mut daisy: UartTx<'static, Async>,
    mut laptop: UsbSerialJtagTx<'static, Async>,
) -> ! {
    lights::PRESSED.signal(*relay.switches());
    let mut event = Event::Start;
    loop {
        let switched = matches!(event, Event::Switch { .. });
        for action in relay.handle(event, Instant::now().as_millis()) {
            // Errors are ignored: a lost message to the Daisy or the computer can't be helped, and
            // a patch that was not stored still plays.
            match action {
                Action::Daisy(message) => {
                    let _ = daisy.write_all(&encode(&message)).await;
                }
                Action::Laptop(answer) => {
                    let bytes = encode(&answer);
                    let send = async {
                        laptop.write_all(&bytes).await?;
                        laptop.flush_async().await
                    };
                    let _ = with_timeout(LAPTOP_PATIENCE, send).await;
                }
                Action::Save(patch) => {
                    // the switches stand still for a moment: the chip can't run while it writes
                    if let Some(memory) = &mut memory {
                        let _ = memory.save(&patch);
                    }
                }
            }
        }
        if switched {
            lights::PRESSED.signal(*relay.switches());
        }
        event = EVENTS.receive().await;
    }
}
