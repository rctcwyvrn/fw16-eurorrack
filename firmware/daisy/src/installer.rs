use cortex_m::peripheral::SCB;
use embassy_stm32::pac::gpio::vals::Moder;
use embassy_stm32::pac::{GPIOG, PWR, RCC};

/// Memory that survives a restart. The Daisy bootloader looks here for a wish.
pub const WISHES: u32 = 0x3880_0000;
/// "Wait for a new program, without a time limit": `INF_TIMEOUT` in libDaisy's system.h.
const WAIT: u32 = 0xB007_4EFA;

/// Restarts the Daisy into its installer, as its buttons do. Both ways are libDaisy's
/// `System::ResetToBootloader`.
pub fn start() -> ! {
    cortex_m::interrupt::disable();
    if cfg!(feature = "alone") {
        press_boot();
    } else {
        ask_bootloader();
    }
    SCB::sys_reset()
}

/// The chip's built-in installer starts if the BOOT line is high during a restart. The line has a
/// capacitor, which holds it for long enough.
fn press_boot() {
    const BOOT: usize = 3;
    GPIOG.bsrr().write(|pins| pins.set_bs(BOOT, true));
    GPIOG.moder().modify(|pins| pins.set_moder(BOOT, Moder::OUTPUT));
    // 10 ms
    cortex_m::asm::delay(4_800_000);
}

fn ask_bootloader() {
    PWR.cr1().modify(|power| power.set_dbp(true));
    while !PWR.cr1().read().dbp() {}
    RCC.ahb4enr().modify(|clocks| clocks.set_bkpsramen(true));
    cortex_m::asm::dsb();
    // SAFETY: this memory exists, has its clock, and only the bootloader uses it. memory.rs keeps
    // it out of the cache, which a restart would lose.
    unsafe { (WISHES as *mut u32).write_volatile(WAIT) }
    cortex_m::asm::dsb();
}
