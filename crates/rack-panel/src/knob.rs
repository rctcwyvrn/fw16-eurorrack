/// The part of the converter's range that a knob can surely reach at both ends.
const LOWEST: f32 = 40.0;
const HIGHEST: f32 = 4000.0;

/// How much of the difference to a new reading is taken over. It smooths the noise.
const SPEED: f32 = 0.2;

/// A smaller movement than this is noise.
const STEP: f32 = 0.004;

/// One knob. It tells its position only when somebody turns it, and once at the start.
#[derive(Default)]
pub struct Knob {
    smooth: Option<f32>,
    told: Option<f32>,
}

impl Knob {
    /// Takes a reading of the 12-bit converter. Returns the new position, from 0 to 1, if the knob
    /// has moved.
    pub fn read(&mut self, reading: u16) -> Option<f32> {
        let position = (f32::from(reading) - LOWEST) / (HIGHEST - LOWEST);
        let position = position.clamp(0.0, 1.0);
        let smooth = self.smooth.map_or(position, |old| old + (position - old) * SPEED);
        self.smooth = Some(smooth);
        // both ends have to be reached exactly
        let position = match smooth {
            low if low < STEP / 2.0 => 0.0,
            high if high > 1.0 - STEP / 2.0 => 1.0,
            between => between,
        };
        let at_end = position == 0.0 || position == 1.0;
        let news = self.told.is_none_or(|told| {
            let moved = position - told;
            !(-STEP..=STEP).contains(&moved) || (at_end && moved != 0.0)
        });
        news.then(|| {
            self.told = Some(position);
            position
        })
    }
}
