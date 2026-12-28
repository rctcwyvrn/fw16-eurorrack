/// The keys of one octave and a half, from C: the middle row is white and the row above is black.
const PIANO: &str = "awsedftgyhujkolp";

/// The computer's keys as a piano.
pub struct Keys {
    /// The MIDI key of `a`.
    base: u8,
    /// The keys that are down, each with the note it started. A change of the octave must not
    /// leave a note without its end.
    down: Vec<(char, u8)>,
}

impl Default for Keys {
    fn default() -> Self {
        Self { base: 60, down: Vec::new() }
    }
}

impl Keys {
    /// A key goes down. Returns the note that starts, or `None` for another key or a repeat.
    pub fn press(&mut self, key: char) -> Option<u8> {
        let key = key.to_ascii_lowercase();
        if self.down.iter().any(|(down, _)| *down == key) {
            return None;
        }
        let note = self.base + PIANO.find(key)? as u8;
        self.down.push((key, note));
        Some(note)
    }

    /// A key goes up. Returns the note that ends.
    pub fn release(&mut self, key: char) -> Option<u8> {
        let key = key.to_ascii_lowercase();
        let index = self.down.iter().position(|(down, _)| *down == key)?;
        Some(self.down.swap_remove(index).1)
    }

    /// All keys go up, for example because another window gets them now. Returns their notes.
    pub fn release_all(&mut self) -> impl Iterator<Item = u8> + '_ {
        self.down.drain(..).map(|(_, note)| note)
    }

    /// Moves the piano by octaves, as far as MIDI has notes.
    pub fn shift(&mut self, octaves: i8) {
        self.base = self.base.saturating_add_signed(octaves * 12).clamp(12, 108);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plays_a_piano() {
        let mut keys = Keys::default();
        assert_eq!(keys.press('a'), Some(60));
        assert_eq!(keys.press('a'), None);
        assert_eq!(keys.press('W'), Some(61));
        assert_eq!(keys.press('1'), None);
        // the note that started also ends, whatever happens in between
        keys.shift(1);
        assert_eq!(keys.release('a'), Some(60));
        assert_eq!(keys.release('a'), None);
        assert_eq!(keys.press('a'), Some(72));
    }

    #[test]
    fn stays_in_the_range_of_midi() {
        for octaves in [-1, 1] {
            let mut keys = Keys::default();
            (0..20).for_each(|_| keys.shift(octaves));
            assert!(keys.press('p').unwrap() < 128);
        }
    }
}
