use core::panic::PanicInfo;

use embassy_stm32::pac::GPIOC;

/// Something is wrong that the program cannot repair: the light on the board blinks fast.
#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    cortex_m::interrupt::disable();
    loop {
        // the light is on pin PC7, which main has set up
        GPIOC.odr().modify(|pins| pins.0 ^= 1 << 7);
        cortex_m::asm::delay(480_000_000 / 10);
    }
}
