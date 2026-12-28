//! The Daisy's program: it plays patches that arrive over USB or from the ESP32.
//!
//! The sound runs in an interrupt. Everything else runs below it and may take its time.
#![no_std]
#![no_main]

extern crate alloc;

mod audio;
mod catalog;
mod esp32;
mod external;
mod heaps;
mod listener;
mod memory;
mod meter;
mod panic;
mod takeover;
mod usb;

use daisy_embassy::new_daisy_board;
use defmt_rtt as _;
use embassy_executor::{InterruptExecutor, Spawner};
use embassy_stm32::interrupt;
use embassy_stm32::interrupt::{InterruptExt, Priority};
use embassy_sync::mutex::Mutex;
use embassy_time::{Duration, Timer};
use rack_player::Card;
use static_cell::StaticCell;

use catalog::CATALOG;
use listener::{Listener, SharedCard};

const SAMPLE_RATE: f32 = 48_000.0;

/// Plays if no patch arrives soon (build.rs), so a Daisy on its own makes sound.
const FIRST_PATCH: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/first.bin"));

/// The ESP32 needs this long to start and to send the stored patch.
const PATIENCE: Duration = Duration::from_secs(1);

static SOUND: InterruptExecutor = InterruptExecutor::new();
static CARD: StaticCell<SharedCard> = StaticCell::new();

/// The program does not use this serial port, so its interrupt is free to run the sound.
#[interrupt]
unsafe fn UART4() {
    // SAFETY: only the interrupt that `start` was given calls this
    unsafe { SOUND.on_interrupt() }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let mut core = cortex_m::Peripherals::take().expect("nothing took them before");
    takeover::clean(&mut core);
    meter::init(&mut core);
    let p = embassy_stm32::init(daisy_embassy::default_rcc());
    let mut board = new_daisy_board!(p);
    // the small program has no module that needs the memory chip, and one thing less that can fail
    let external = match cfg!(feature = "alone") {
        true => None,
        false => external::start(board.sdram, &mut core),
    };
    memory::init(&mut core, external);

    let (card, blocks) = Card::new(CATALOG, SAMPLE_RATE);
    let card = CARD.init(Mutex::new(card));

    interrupt::UART4.set_priority(Priority::P6);
    let sound = SOUND.start(interrupt::UART4);
    sound.spawn(audio::play(board.audio_peripherals, blocks).expect("it starts once"));

    spawner.spawn(usb::listen(board.usb_peripherals, card).expect("it starts once"));
    let (send, receive) = (board.pins.d13, board.pins.d14);
    spawner.spawn(esp32::listen(p.USART1, send, receive, card).expect("it starts once"));

    // on: the program runs
    board.user_led.on();
    Timer::after(PATIENCE).await;
    if card.lock().await.is_empty() {
        Listener::new(card).hear(FIRST_PATCH).await;
    }
    core::future::pending::<()>().await;
}
