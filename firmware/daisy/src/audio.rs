use daisy_embassy::audio::{AudioPeripherals, HALF_DMA_BUFFER_LENGTH};
use rack_player::Blocks;

use crate::meter;

/// Plays forever. It runs above everything else, so a new patch can load at the same time.
#[embassy_executor::task]
pub async fn play(peripherals: AudioPeripherals<'static>, mut blocks: Blocks) {
    let mut sound = [0.0; HALF_DMA_BUFFER_LENGTH];
    let interface = peripherals.prepare_interface(Default::default()).await;
    let mut interface = interface.start_interface().await.expect("the audio chip starts");
    loop {
        // it only returns when a block came too late; the next one starts again
        let _late = interface
            .start_callback(|_input, output| {
                meter::measure(|| {
                    blocks.fill(&mut sound);
                    for (output, sample) in output.iter_mut().zip(&sound) {
                        *output = to_codec(*sample);
                    }
                });
            })
            .await;
    }
}

/// From -1..1 to the format of the audio chip. Too loud a sample stays at the limit.
#[cfg(feature = "seed3")]
fn to_codec(sample: f32) -> u32 {
    // 32 bits; the cast stops at the limits by itself
    (sample * 2_147_483_648.0) as i32 as u32
}

#[cfg(feature = "seed_1_2")]
fn to_codec(sample: f32) -> u32 {
    // 24 bits
    (sample.clamp(-1.0, 1.0) * 8_388_607.0) as i32 as u32
}
