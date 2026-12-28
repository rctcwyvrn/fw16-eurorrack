use embassy_futures::select::{Either, select};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
use embassy_time::{Duration, Timer};
use rack_graph::Patch;
use rack_memory::Memory;

use crate::flash::PatchFlash;

/// A patch must play this long before it is stored. One that stops the program or takes all of the
/// processor's time never gets that far, so it cannot come back at every start.
const TRIAL: Duration = Duration::from_secs(5);

/// The newest patch that has arrived and is good.
pub static NEWEST: Signal<CriticalSectionRawMutex, Patch> = Signal::new();

/// Stores the patch for the next start.
#[embassy_executor::task]
pub async fn keep(mut memory: Memory<PatchFlash>) {
    loop {
        let mut patch = NEWEST.wait().await;
        while let Either::First(newer) = select(NEWEST.wait(), Timer::after(TRIAL)).await {
            patch = newer;
        }
        // if it is too big, the one before stays; messages end long before that size
        let _ = memory.save(&patch);
    }
}
