use embassy_time::{Duration, Ticker};
use esp_hal::analog::adc::{Adc, AdcConfig, Attenuation};
use esp_hal::peripherals::{ADC1, GPIO1, GPIO2, GPIO4, GPIO5};
use rack_panel::{Event, KNOBS, Knob};

use crate::EVENTS;

/// The middle pins of the knobs, from the left.
pub struct Pins(pub GPIO1<'static>, pub GPIO2<'static>, pub GPIO4<'static>, pub GPIO5<'static>);

/// Reads all knobs every 2 ms.
#[embassy_executor::task]
pub async fn read(converter: ADC1<'static>, pins: Pins) {
    let mut config = AdcConfig::new();
    // the widest range, about 0 to 3.1 V
    let range = Attenuation::_11dB;
    let mut pins = (
        config.enable_pin(pins.0, range),
        config.enable_pin(pins.1, range),
        config.enable_pin(pins.2, range),
        config.enable_pin(pins.3, range),
    );
    let mut converter = Adc::new(converter, config).expect("nothing else uses it");
    let mut knobs: [Knob; KNOBS] = Default::default();
    let mut ticker = Ticker::every(Duration::from_millis(2));
    loop {
        ticker.next().await;
        let readings = [
            converter.read_blocking(&mut pins.0),
            converter.read_blocking(&mut pins.1),
            converter.read_blocking(&mut pins.2),
            converter.read_blocking(&mut pins.3),
        ];
        for (number, (knob, reading)) in knobs.iter_mut().zip(readings).enumerate() {
            let Ok(reading) = reading else { continue };
            if let Some(position) = knob.read(reading) {
                EVENTS.send(Event::Knob { number: number as u8, position }).await;
            }
        }
    }
}
