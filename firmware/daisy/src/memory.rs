use cortex_m::Peripherals;

use crate::heaps::Heaps;

#[global_allocator]
static HEAPS: Heaps<{ crate::external::START }> = Heaps::new();

unsafe extern "C" {
    static mut _heap_start: u8;
    static _heap_size: u8;
}

/// The start of the memory that the audio hardware uses, see `memory.x`.
const DMA_START: u32 = 0x3000_0000;

/// Sets up the memory and the caches. `external` is the size of the memory chip if it works. Call it
/// once, before anything allocates and before the sound starts.
pub fn init(core: &mut Peripherals, external: Option<usize>) {
    // SAFETY: memory.x gives this region to the heap alone, and this runs once
    unsafe { HEAPS.add_fast(&raw mut _heap_start as usize, &raw const _heap_size as usize) }
    if let Some(size) = external {
        // SAFETY: the chip works, and nothing else uses it
        unsafe { HEAPS.add_slow(size) }
    }

    cortex_m::asm::dmb();
    // SAFETY: the regions only change how memory is cached, and nothing uses it yet
    unsafe {
        core.MPU.ctrl.write(0);
        // Cached like libDaisy does it: without the cache, a reverb alone would be too slow. Never if
        // the chip is off, because the processor reads ahead from cached memory by itself.
        if external.is_some() {
            region(core, 0, crate::external::START as u32, CACHED | SIZE_64M);
        }
        // the audio hardware does not see the processor's cache, so its memory must stay out of it
        region(core, 1, DMA_START, NOT_CACHED | SHARED | SIZE_512K);
        region(core, 2, crate::installer::WISHES, NOT_CACHED | SHARED | SIZE_4K);
        core.MPU.ctrl.write(ENABLE | DEFAULT_ELSEWHERE);
    }
    cortex_m::asm::dsb();
    cortex_m::asm::isb();
    core.SCB.enable_icache();
    core.SCB.enable_dcache(&mut core.CPUID);
}

const NOT_CACHED: u32 = 0b001 << 19;
/// Also collects what is written.
const CACHED: u32 = 0b11 << 16;
const SHARED: u32 = 1 << 18;
/// A size of 2^n bytes is the number n - 1.
const SIZE_4K: u32 = 11 << 1;
const SIZE_512K: u32 = 18 << 1;
const SIZE_64M: u32 = 25 << 1;
const ENABLE: u32 = 1;
const DEFAULT_ELSEWHERE: u32 = 1 << 2;

/// Describes a part of the memory to the processor. No program can run from there.
unsafe fn region(core: &mut Peripherals, number: u32, start: u32, kind: u32) {
    const NO_EXECUTE: u32 = 1 << 28;
    const READ_WRITE: u32 = 0b011 << 24;
    unsafe {
        core.MPU.rnr.write(number);
        core.MPU.rbar.write(start);
        core.MPU.rasr.write(NO_EXECUTE | READ_WRITE | kind | ENABLE);
    }
}
