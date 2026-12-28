use cortex_m::Peripherals;
use daisy_embassy::sdram::{SDRAM_SIZE, SdRamBuilder};
use embassy_time::Delay;

/// Where the processor sees the memory chip.
pub const START: usize = 0xC000_0000;

/// Starts the 64 MB memory chip and tests it. Returns its size, or `None` if it does not work.
///
/// Call it before the caches are on, or the test would only test the cache. It also changes region 0
/// of the memory protection, for a wrong address (0xD0000000), so set that afterwards.
pub fn start(chip: SdRamBuilder<'_>, core: &mut Peripherals) -> Option<usize> {
    let mut chip = chip.build(&mut core.MPU, &mut core.SCB);
    let start = chip.init(&mut Delay);
    (start.addr() == START && works(start)).then_some(SDRAM_SIZE)
}

/// Writes a different number at every power of 2, so that each address line and each data line
/// shows its faults, and reads them all back.
fn works(start: *mut u32) -> bool {
    let words = SDRAM_SIZE / size_of::<u32>();
    let places = || (0..words.ilog2()).map(|bit| 1_usize << bit).chain([0]);
    let number = |place: usize| (place as u32).wrapping_mul(0x9E37_79B1) ^ 0x5555_AAAA;
    [0, u32::MAX].into_iter().all(|flip| {
        for place in places() {
            // SAFETY: inside the chip, and nothing uses it yet
            unsafe { start.add(place).write_volatile(number(place) ^ flip) }
        }
        // SAFETY: as above
        places().all(|place| unsafe { start.add(place).read_volatile() } == number(place) ^ flip)
    })
}
