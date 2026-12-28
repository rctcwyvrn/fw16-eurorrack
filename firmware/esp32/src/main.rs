//! The ESP32's program: it reads the switches, the knobs and round MIDI for the Daisy, stores the
//! patch and passes on what the computer says. The thinking is in `rack-panel`; this connects it
//! to the pins.
#![no_std]
#![no_main]

extern crate alloc;

mod daisy;
mod hub;
mod keys;
mod knobs;
mod laptop;
mod lights;
mod panic;
mod patch;
mod round_midi;

use embassy_executor::Spawner;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use esp_hal::clock::CpuClock;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig, Pin, Pull};
use esp_hal::timer::timg::TimerGroup;
use rack_panel::{Event, Relay};

esp_bootloader_esp_idf::esp_app_desc!();

/// A long patch exists several times while it passes through.
const HEAP_SIZE: usize = 200 * 1024;

/// Everything that happens, on its way to the hub.
pub type Events = Channel<CriticalSectionRawMutex, Event, 32>;
static EVENTS: Events = Channel::new();

#[esp_rtos::main]
async fn main(spawner: Spawner) {
    let chip = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    esp_alloc::heap_allocator!(size: HEAP_SIZE);
    esp_rtos::start(TimerGroup::new(chip.TIMG0).timer0);

    let row = |pin| Output::new(pin, Level::Low, OutputConfig::default());
    let rows = [row(chip.GPIO12.degrade()), row(chip.GPIO13.degrade()), row(chip.GPIO14.degrade())];
    let column = |pin| Input::new(pin, InputConfig::default().with_pull(Pull::Down));
    let columns = [
        column(chip.GPIO6.degrade()),
        column(chip.GPIO7.degrade()),
        column(chip.GPIO8.degrade()),
        column(chip.GPIO9.degrade()),
        column(chip.GPIO10.degrade()),
        column(chip.GPIO11.degrade()),
    ];
    let knobs = knobs::Pins(chip.GPIO1, chip.GPIO2, chip.GPIO4, chip.GPIO5);
    let (from_laptop, to_laptop) = laptop::open(chip.USB_DEVICE, chip.GPIO20, chip.GPIO19).split();
    let (from_daisy, to_daisy) = daisy::open(chip.UART1, chip.GPIO17, chip.GPIO18).split();
    let (memory, patch) = patch::open(chip.FLASH);

    spawner.spawn(lights::show(chip.RMT, chip.RMT_CH0, chip.GPIO21).expect("it starts once"));
    spawner.spawn(keys::read(rows, columns).expect("it starts once"));
    spawner.spawn(knobs::read(chip.ADC1, knobs).expect("it starts once"));
    spawner.spawn(round_midi::listen(chip.UART2, chip.GPIO16).expect("it starts once"));
    spawner.spawn(laptop::listen(from_laptop).expect("it starts once"));
    spawner.spawn(daisy::listen(from_daisy).expect("it starts once"));
    hub::run(Relay::new(patch), memory, to_daisy, to_laptop).await;
}
