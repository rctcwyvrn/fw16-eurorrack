use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

use cortex_m::Peripherals;
use cortex_m::peripheral::DWT;
use daisy_embassy::audio::BLOCK_LENGTH;
use rack_link::Load;

/// The processor's cycles until the next block must be ready: 480 MHz at 48 kHz.
const BUDGET: u32 = 480_000_000 / 48_000 * BLOCK_LENGTH as u32;

/// Written by the audio, read and cleared by the answer to a question.
static CYCLES: AtomicU32 = AtomicU32::new(0);
static BLOCKS: AtomicU32 = AtomicU32::new(0);
static WORST: AtomicU32 = AtomicU32::new(0);

/// Starts the processor's cycle counter.
pub fn init(core: &mut Peripherals) {
    core.DCB.enable_trace();
    DWT::unlock();
    core.DWT.enable_cycle_counter();
}

/// Runs `work` and adds its time to the load.
pub fn measure(work: impl FnOnce()) {
    let start = DWT::cycle_count();
    work();
    let cycles = DWT::cycle_count().wrapping_sub(start);
    // Whole thousandths of the budget, so that the sum lasts for weeks without a question.
    CYCLES.fetch_add(cycles / (BUDGET / 1000), Relaxed);
    BLOCKS.fetch_add(1, Relaxed);
    WORST.fetch_max(cycles / (BUDGET / 1000), Relaxed);
}

/// The load since the last call.
pub fn take() -> Load {
    let (sum, blocks) = (CYCLES.swap(0, Relaxed), BLOCKS.swap(0, Relaxed));
    let short = |load: u32| load.min(u16::MAX.into()) as u16;
    Load { average: short(sum / blocks.max(1)), worst: short(WORST.swap(0, Relaxed)) }
}
