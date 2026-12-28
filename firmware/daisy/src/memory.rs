use cortex_m::Peripherals;
use embedded_alloc::LlffHeap;

#[global_allocator]
static HEAP: LlffHeap = LlffHeap::empty();

unsafe extern "C" {
    static mut _heap_start: u8;
    static _heap_size: u8;
}

/// The start of the memory that the audio hardware uses, see `memory.x`.
const DMA_START: u32 = 0x3000_0000;

/// Sets up the heap and the caches. Call it once, before anything allocates.
pub fn init(core: &mut Peripherals) {
    // SAFETY: memory.x gives this region to the heap alone, and this runs once
    unsafe { HEAP.init(&raw mut _heap_start as usize, &raw const _heap_size as usize) }

    // The audio hardware does not see the processor's cache, so its memory must stay out of it:
    // region 0 is normal memory without a cache, 512 KB (2^19) long.
    const NO_EXECUTE: u32 = 1 << 28;
    const READ_WRITE: u32 = 0b011 << 24;
    const NOT_CACHED: u32 = 0b001 << 19;
    const SHARED: u32 = 1 << 18;
    const SIZE_512K: u32 = 18 << 1;
    const ENABLE: u32 = 1;
    const DEFAULT_ELSEWHERE: u32 = 1 << 2;
    cortex_m::asm::dmb();
    // SAFETY: the region only changes how this memory is cached, and nothing uses it yet
    unsafe {
        core.MPU.rnr.write(0);
        core.MPU.rbar.write(DMA_START);
        core.MPU.rasr.write(NO_EXECUTE | READ_WRITE | NOT_CACHED | SHARED | SIZE_512K | ENABLE);
        core.MPU.ctrl.write(ENABLE | DEFAULT_ELSEWHERE);
    }
    cortex_m::asm::dsb();
    cortex_m::asm::isb();
    core.SCB.enable_icache();
    core.SCB.enable_dcache(&mut core.CPUID);
}
