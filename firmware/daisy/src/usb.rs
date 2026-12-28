use daisy_embassy::usb::UsbPeripherals;
use embassy_futures::join::join;
use embassy_stm32::peripherals::USB_OTG_FS;
use embassy_stm32::{bind_interrupts, usb};
use embassy_usb::Builder;
use embassy_usb::class::cdc_acm::{CdcAcmClass, State};
use embassy_usb::driver::EndpointError;

use crate::listener::{Listener, SharedCard};

bind_interrupts!(struct Interrupts {
    OTG_FS => usb::InterruptHandler<USB_OTG_FS>;
});

const PACKET: usize = 64;

/// The Daisy's own USB socket: a serial port of the computer, for patches and tests on the desk.
#[embassy_executor::task]
pub async fn listen(peripherals: UsbPeripherals<'static>, card: &'static SharedCard) {
    let mut received = [0; 256];
    let mut config = usb::Config::default();
    // the socket does not tell the chip whether the computer gives power
    config.vbus_detection = false;
    let pins = peripherals.pins;
    let driver = usb::Driver::new_fs(
        peripherals.usb_otg_fs,
        Interrupts,
        pins.DP,
        pins.DN,
        &mut received,
        config,
    );

    // Ids for tests on one's own desk (pid.codes). A product would need its own.
    let mut config = embassy_usb::Config::new(0x1209, 0x0001);
    config.manufacturer = Some("Homemade");
    // rack-send looks for this name
    config.product = Some("Framework 16 rack");

    let (mut descriptor, mut capabilities, mut control) = ([0; 256], [0; 256], [0; 64]);
    let mut state = State::new();
    let mut builder =
        Builder::new(driver, config, &mut descriptor, &mut capabilities, &mut [], &mut control);
    let mut port = CdcAcmClass::new(&mut builder, &mut state, PACKET as u16);
    let mut device = builder.build();

    let serve = async {
        loop {
            port.wait_connection().await;
            // ends when the cable is pulled out
            let _ = converse(&mut port, Listener::new(card)).await;
        }
    };
    join(device.run(), serve).await;
}

async fn converse<'d>(
    port: &mut CdcAcmClass<'d, usb::Driver<'d, USB_OTG_FS>>,
    mut listener: Listener,
) -> Result<(), EndpointError> {
    let mut bytes = [0; PACKET];
    loop {
        let count = port.read_packet(&mut bytes).await?;
        let answers = listener.hear(&bytes[..count]).await;
        for packet in answers.chunks(PACKET) {
            port.write_packet(packet).await?;
        }
        if !answers.is_empty() && answers.len() % PACKET == 0 {
            // only a short packet ends a transfer
            port.write_packet(&[]).await?;
        }
    }
}
