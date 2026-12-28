//! The Daisy's program: it plays patches that arrive over USB, and keeps the last one.
//!
//! The sound runs in an interrupt. Everything else runs below it and may take its time.
#![no_std]
#![no_main]

extern crate alloc;

mod audio;
mod catalog;
mod external;
mod flash;
mod heaps;
#[cfg(not(feature = "alone"))]
mod host_port;
mod installer;
mod keeper;
#[cfg(not(feature = "alone"))]
mod korg;
mod listener;
mod memory;
mod meter;
mod panic;
mod round_midi;
mod takeover;
mod usb;

use daisy_embassy::new_daisy_board;
use defmt_rtt as _;
use embassy_executor::{InterruptExecutor, Spawner};
use embassy_stm32::interrupt;
use embassy_stm32::interrupt::{InterruptExt, Priority};
use embassy_sync::mutex::Mutex;
use rack_link::{Decoder, FromCard, ToCard};
use rack_memory::Memory;
use rack_player::Card;
use static_cell::StaticCell;
#[cfg(feature = "alone")]
use {embassy_usb_synopsys_otg as _, rack_usb_midi as _}; // unused there

use catalog::CATALOG;
use flash::PatchFlash;
use listener::SharedCard;

const SAMPLE_RATE: f32 = 48_000.0;

/// Plays if no patch is stored (build.rs), so a new Daisy makes sound by itself.
const FIRST_PATCH: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/first.bin"));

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
    let midi = round_midi::listen(p.USART1, board.pins.d13, board.pins.d14, card);
    spawner.spawn(midi.expect("it starts once"));

    // the small program has no space for it
    #[cfg(not(feature = "alone"))]
    {
        let korg = korg::listen(p.USB_OTG_HS, board.pins.d29, board.pins.d30, card);
        spawner.spawn(korg.expect("it starts once"));
    }

    let (memory, stored) = Memory::open(PatchFlash::new(board.flash));
    spawner.spawn(keeper::keep(memory).expect("it starts once"));

    // on: the program runs
    board.user_led.on();
    // Without the memory chip an echo in the stored patch would stop the program, at every start.
    let stored = stored.filter(|_| external.is_some() || cfg!(feature = "alone"));
    for patch in stored.map(ToCard::Patch).into_iter().chain(first_patch()) {
        // refused if another program stored it, which knew more modules
        if card.lock().await.hear(patch, meter::take) == Some(FromCard::Accepted) {
            break;
        }
    }
    core::future::pending::<()>().await;
}

fn first_patch() -> Option<ToCard> {
    let mut decoder = Decoder::new();
    FIRST_PATCH.iter().find_map(|byte| decoder.push(*byte))?.ok()
}
