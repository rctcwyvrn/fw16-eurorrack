use rack_link::Midi;

const CHANNELS: usize = 16;
const PEDAL: u8 = 64;

/// What a device holds right now. Nobody else would end it when the cable is pulled out.
pub struct Sounding {
    /// One bit for each key.
    keys: [u128; CHANNELS],
    pedal: [bool; CHANNELS],
    bend: [bool; CHANNELS],
}

impl Sounding {
    pub fn new() -> Self {
        Self { keys: [0; CHANNELS], pedal: [false; CHANNELS], bend: [false; CHANNELS] }
    }

    pub fn hear(&mut self, message: Midi) {
        let &[status, first, second] = message.as_bytes() else { return };
        let channel = usize::from(status & 0x0f);
        let key = 1 << (first & 0x7f);
        match status & 0xf0 {
            0x90 if second > 0 => self.keys[channel] |= key,
            0x80 | 0x90 => self.keys[channel] &= !key,
            0xb0 if first == PEDAL => self.pedal[channel] = second > 0,
            0xe0 => self.bend[channel] = (first, second) != (0, 64),
            _ => {}
        }
    }

    /// The messages that end everything.
    pub fn ends(&self) -> impl Iterator<Item = Midi> {
        (0..CHANNELS).flat_map(move |channel| {
            let message = move |kind: u8, first, second| Midi {
                length: 3,
                bytes: [kind | channel as u8, first, second],
            };
            let pedal = self.pedal[channel].then(|| message(0xb0, PEDAL, 0));
            let bend = self.bend[channel].then(|| message(0xe0, 0, 64));
            let keys = (0..128).filter(move |key| self.keys[channel] >> key & 1 == 1);
            pedal.into_iter().chain(bend).chain(keys.map(move |key| message(0x80, key, 0)))
        })
    }
}
