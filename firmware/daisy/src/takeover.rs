use cortex_m::Peripherals;

/// Interrupts come in groups of 32, and the chip has 150.
const GROUPS: usize = 5;

/// Brings the processor back to its state after a reset. The bootloader has run before this
/// program and may have left interrupts and caches on.
pub fn clean(core: &mut Peripherals) {
    cortex_m::interrupt::disable();
    core.SYST.disable_interrupt();
    core.SYST.disable_counter();
    // SAFETY: nothing of this program uses an interrupt yet
    unsafe {
        for group in 0..GROUPS {
            core.NVIC.icer[group].write(u32::MAX);
            core.NVIC.icpr[group].write(u32::MAX);
        }
        // also writes everything back that is only in the cache
        core.SCB.disable_dcache(&mut core.CPUID);
        cortex_m::interrupt::enable();
    }
}
