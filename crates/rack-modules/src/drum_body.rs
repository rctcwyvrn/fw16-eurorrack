use rackkit_dsp::envelope::Decay;
use rackkit_dsp::oscillator::Phase;
use rackkit_dsp::oscillator::wave::sine;

/// The pitch falls to its end in this time, in seconds.
const SWEEP: f32 = 0.12;

/// What is left of an old hit after each sample: it is gone in about 3 ms.
const REST: f32 = 0.97;

/// The skin of a drum: a sine that starts high and loud, and falls.
pub struct DrumBody {
    sample_rate: f32,
    phase: Phase,
    level: Decay,
    sweep: Decay,
    last: f32,
    /// The jump that a new hit would make in the sound of the old one. It fades out instead.
    rest: f32,
}

impl DrumBody {
    pub fn new(sample_rate: f32) -> Self {
        let mut sweep = Decay::new(sample_rate);
        sweep.set_decay(SWEEP);
        let level = Decay::new(sample_rate);
        Self { sample_rate, phase: Phase::ZERO, level, sweep, last: 0.0, rest: 0.0 }
    }

    /// Sets the time to fall by 60 dB, in seconds.
    pub fn set_decay(&mut self, seconds: f32) {
        self.level.set_decay(seconds);
    }

    /// `level` is from 0 to 1.
    pub fn hit(&mut self, level: f32) {
        // each hit starts in the same way
        self.phase = Phase::ZERO;
        self.rest = self.last;
        self.level.trigger(level);
        self.sweep.trigger(1.0);
    }

    /// The next sample, from -1 to 1. The pitch falls to `hz`, and starts higher by `punch` times
    /// `hz`.
    pub fn next(&mut self, hz: f32, punch: f32) -> f32 {
        self.last = (sine(self.phase) * self.level.next() + self.rest).clamp(-1.0, 1.0);
        self.rest *= REST;
        if self.rest.abs() < 1e-6 {
            self.rest = 0.0;
        }
        let hz = hz * (1.0 + punch * self.sweep.next());
        self.phase.advance(Phase::step(hz, self.sample_rate));
        self.last
    }
}
