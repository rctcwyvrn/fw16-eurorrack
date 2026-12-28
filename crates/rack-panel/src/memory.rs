use alloc::vec::Vec;
use embedded_storage::nor_flash::NorFlash;
use rack_graph::Patch;
use rack_link::{Decoder, LINK_VERSION, encode};

/// What lies in the flash: the version of the patch format, a number that counts up, the patch.
type Entry = (u16, u32, Patch);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryError {
    TooBig,
    /// The flash itself reported an error.
    Flash,
}

/// Keeps one patch in the flash while the power is off.
///
/// The flash has two halves, and each patch goes into the half with the older one. So if the power
/// fails in the middle, the patch before it is still there.
pub struct Memory<F> {
    flash: F,
    /// The half and the number of the newest patch.
    newest: Option<(u32, u32)>,
}

impl<F: NorFlash> Memory<F> {
    /// Also returns the stored patch, if there is a good one.
    pub fn open(flash: F) -> (Self, Option<Patch>) {
        let mut memory = Self { flash, newest: None };
        let mut newest: Option<(u32, Entry)> = None;
        for half in [0, 1] {
            if let Some(entry) = memory.read(half)
                && newest.as_ref().is_none_or(|(_, other)| entry.1 > other.1)
            {
                newest = Some((half, entry));
            }
        }
        memory.newest = newest.as_ref().map(|(half, entry)| (*half, entry.1));
        (memory, newest.map(|(_, entry)| entry.2))
    }

    pub fn save(&mut self, patch: &Patch) -> Result<(), MemoryError> {
        let (half, number) = self.newest.map_or((0, 0), |(half, number)| (1 - half, number + 1));
        // the same bytes as on the line, so a checksum protects them
        let mut bytes: Vec<u8> = encode(&(LINK_VERSION, number, patch));
        // the end mark is a 0 too, so more of them do no harm
        bytes.resize(bytes.len().next_multiple_of(F::WRITE_SIZE), 0);
        if bytes.len() > self.half() as usize {
            return Err(MemoryError::TooBig);
        }
        let start = half * self.half();
        let end = start + (bytes.len() as u32).next_multiple_of(F::ERASE_SIZE as u32);
        self.flash.erase(start, end).map_err(|_| MemoryError::Flash)?;
        self.flash.write(start, &bytes).map_err(|_| MemoryError::Flash)?;
        self.newest = Some((half, number));
        Ok(())
    }

    fn read(&mut self, half: u32) -> Option<Entry> {
        let mut decoder = Decoder::<Entry>::new();
        let mut bytes = [0; 256];
        let start = half * self.half();
        for offset in (0..self.half()).step_by(bytes.len()) {
            self.flash.read(start + offset, &mut bytes).ok()?;
            for byte in bytes {
                if let Some(entry) = decoder.push(byte) {
                    return entry.ok().filter(|entry| entry.0 == LINK_VERSION);
                }
            }
        }
        None
    }

    /// The size of a half in bytes: whole erasable sectors.
    fn half(&self) -> u32 {
        let half = self.flash.capacity() / 2;
        (half - half % F::ERASE_SIZE) as u32
    }
}
