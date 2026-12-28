use core::future::pending;

use embassy_futures::select::{Either, select};
use embassy_time::Timer;
use embassy_usb::class::midi::MidiPacketReader;
use embassy_usb::class::midi::host::{MidiError, MidiHost};
use embassy_usb::host::{BusController, BusHandle, BusRoute, BusState, bus};
use embassy_usb_driver::Speed;
use embassy_usb_driver::host::{DeviceEvent, PipeError, UsbHostAllocator, UsbHostController};
use rack_link::Midi;

use crate::sounding::Sounding;

/// What a device says about itself. A Korg nano needs about 100 bytes.
const DESCRIPTION: usize = 512;
/// The largest packet at this speed.
const PACKET: usize = 64;

/// Waits for a device at `port` and passes on its MIDI. When it is pulled out, `hear` gets the end
/// of everything that it still holds. A device without MIDI is ignored. It never ends.
pub async fn listen<'d, C: UsbHostController<'d>>(
    port: C,
    state: &'d BusState,
    mut hear: impl AsyncFnMut(Midi),
) {
    let (mut port, bus) = bus(port, state);
    let mut connected = None;
    loop {
        let speed = match connected.take() {
            Some(speed) => speed,
            None => port.wait_for_connection().await,
        };
        let mut sounding = Sounding::new();
        let play = async {
            play(&bus, speed, &mut sounding, &mut hear).await;
            pending::<()>().await
        };
        // side by side: the port tells the reader about the end only while someone waits for it
        if let Either::Second(again) = select(play, end(&mut port)).await {
            connected = again;
        }
        for message in sounding.ends() {
            hear(message).await;
        }
    }
}

/// Waits until the device is gone. Returns the speed if one is already there again.
async fn end<'d, C: UsbHostController<'d>>(port: &mut BusController<'d, C>) -> Option<Speed> {
    loop {
        match port.wait_for_device_event().await {
            DeviceEvent::Disconnected => return None,
            DeviceEvent::Connected(speed) => return Some(speed),
            _ => {}
        }
    }
}

/// Ends if there is no MIDI to expect from the device.
async fn play<'d, A: UsbHostAllocator<'d>>(
    bus: &BusHandle<'d, A>,
    speed: Speed,
    sounding: &mut Sounding,
    hear: &mut impl AsyncFnMut(Midi),
) {
    let mut description = [0; DESCRIPTION];
    let Ok((device, length)) = bus.enumerate(BusRoute::Direct(speed), &mut description).await
    else {
        return;
    };
    let Ok(mut midi) = MidiHost::new(bus, &description[..length], &device) else { return };

    let mut bytes = [0; PACKET];
    loop {
        let count = match midi.read_transfer(&mut bytes).await {
            Ok(count) => count,
            Err(MidiError::NoEndpoint | MidiError::Transfer(PipeError::Disconnected)) => return,
            Err(_) => {
                // some messages are lost, but the next ones may be good
                Timer::after_millis(10).await;
                continue;
            }
        };
        for packet in MidiPacketReader::new(&bytes[..count]).into_iter().flatten() {
            // the pieces of a system exclusive message would look like short messages
            if packet.is_sysex() || packet.event().is_empty() {
                continue;
            }
            if let Some(message) = Midi::new(packet.event()) {
                sounding.hear(message);
                hear(message).await;
            }
        }
    }
}
