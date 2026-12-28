use daisy_embassy::pins::{SeedPin29, SeedPin30};
use embassy_stm32::gpio::{AfType, Flex, OutputType, Speed};
use embassy_stm32::interrupt;
use embassy_stm32::interrupt::{InterruptExt, Priority};
use embassy_stm32::peripherals::USB_OTG_HS;
use embassy_stm32::{Peri, pac, rcc};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_usb_synopsys_otg::PhyType;
use embassy_usb_synopsys_otg::host::{
    HostStateStorage, OtgHost, OtgHostInstance, on_host_interrupt,
};
use embassy_usb_synopsys_otg::otg_v1::Otg;

/// How many transfers this port can handle at once.
const CHANNELS: usize = 16;
/// The port's own memory, in words of 4 bytes.
const BUFFER: u16 = 1024;
/// The function of the pins PB14 and PB15 that connects them to this port.
const USB: u8 = 12;

static STATE: HostStateStorage<CHANNELS> = HostStateStorage::new(CriticalSectionRawMutex::new());

fn registers() -> Otg {
    // SAFETY: the address belongs to a port of this kind
    unsafe { Otg::from_ptr(pac::USB_OTG_HS.as_ptr()) }
}

#[interrupt]
unsafe fn OTG_HS() {
    // SAFETY: `start` makes the port a host before it allows the interrupt
    unsafe { on_host_interrupt(registers(), &STATE.as_host_state()) }
}

/// Starts the second USB port, on pins 36 and 37, as the computer's side of the cable.
///
/// It does what `HostDriver::new_fs_host` does in the unreleased `embassy-stm32`, and can go when
/// that is released.
pub fn start(
    _port: Peri<'static, USB_OTG_HS>,
    minus: SeedPin29<'static>,
    plus: SeedPin30<'static>,
) -> OtgHost<'static> {
    for mut pin in [Flex::new(minus), Flex::new(plus)] {
        pin.set_as_af_unchecked(USB, AfType::output(OutputType::PushPull, Speed::VeryHigh));
        // dropping it would disconnect the pin
        core::mem::forget(pin);
    }

    critical_section::with(|_| pac::PWR.cr3().modify(|w| w.set_usb33den(true)));
    while !pac::PWR.cr3().read().usb33rdy() {}
    rcc::enable_and_reset::<USB_OTG_HS>();
    // With this clock on, the port waits for an external chip that the Daisy does not have.
    critical_section::with(|_| {
        pac::RCC.ahb1enr().modify(|w| w.set_usb_otg_hs_ulpien(false));
        pac::RCC.ahb1lpenr().modify(|w| w.set_usb_otg_hs_ulpilpen(false));
    });

    interrupt::OTG_HS.unpend();
    // Below the sound (P6). An idle device answers all the time, and that must not delay the sound.
    interrupt::OTG_HS.set_priority(Priority::P7);
    // SAFETY: the handler only uses the port and STATE, which are ready
    unsafe { interrupt::OTG_HS.enable() };

    OtgHost::new(OtgHostInstance {
        regs: registers(),
        state: STATE.as_host_state(),
        fifo_depth_words: BUFFER,
        phy_type: PhyType::InternalFullSpeed,
    })
}
