use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
use esp_hal::gpio::Level;
use esp_hal::peripherals::{GPIO21, RMT, RMT_CH0};
use esp_hal::rmt::{PulseCode, Rmt, RmtConfig, TxConfig};
use esp_hal::time::Rate;
use rack_panel::{LIGHTS, SWITCHES, lights};

/// The switches that are pressed. A new value changes the lights.
pub static PRESSED: Signal<CriticalSectionRawMutex, [bool; SWITCHES]> = Signal::new();

const BITS: usize = LIGHTS * 24;

/// Sets the lights under the switches (WS2812). Each bit is one pulse, and its length is the value.
#[embassy_executor::task]
pub async fn show(sender: RMT<'static>, channel: RMT_CH0<'static>, pin: GPIO21<'static>) {
    // one tick is 50 ns
    let speed = TxConfig::default().with_tick_rate(Rate::from_mhz(20));
    let sender = Rmt::new(sender, RmtConfig::default()).expect("the speed is possible");
    let mut line = sender.tx_channel(channel, speed).expect("the speed is possible").with_pin(pin);
    let zero = PulseCode::new(Level::High, 8, Level::Low, 17);
    let one = PulseCode::new(Level::High, 16, Level::Low, 9);
    let mut pulses = [zero; BITS];
    loop {
        let colors = lights(&PRESSED.wait().await);
        let bits =
            colors.iter().flatten().flat_map(|byte| (0..8).rev().map(move |n| byte >> n & 1));
        for (pulse, bit) in pulses.iter_mut().zip(bits) {
            *pulse = if bit == 1 { one } else { zero };
        }
        // half a millisecond; a gap in it would show the wrong colours until the next change
        let _ = line.transmit(&pulses);
    }
}
