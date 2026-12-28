//! The stored patch, also when the power fails.

use embedded_storage::nor_flash::{
    ErrorType, NorFlash, NorFlashError, NorFlashErrorKind, ReadNorFlash,
};
use rack_graph::Patch;
use rack_link::encode;
use rack_panel::{Memory, MemoryError};

/// Behaves like the real one: erasing sets whole sectors to 0xff, and writing only clears bits.
struct Flash {
    bytes: Vec<u8>,
    /// After this many changed bytes the power fails.
    power: usize,
}

#[derive(Debug)]
struct PowerFailure;

impl NorFlashError for PowerFailure {
    fn kind(&self) -> NorFlashErrorKind {
        NorFlashErrorKind::Other
    }
}

impl Flash {
    fn new(size: usize) -> Self {
        Self { bytes: vec![0xff; size], power: usize::MAX }
    }

    fn change(&mut self, place: usize, change: impl Fn(u8) -> u8) -> Result<(), PowerFailure> {
        self.power = self.power.checked_sub(1).ok_or(PowerFailure)?;
        self.bytes[place] = change(self.bytes[place]);
        Ok(())
    }
}

impl ErrorType for Flash {
    type Error = PowerFailure;
}

impl ReadNorFlash for Flash {
    const READ_SIZE: usize = 1;
    fn read(&mut self, offset: u32, bytes: &mut [u8]) -> Result<(), PowerFailure> {
        let start = offset as usize;
        bytes.copy_from_slice(&self.bytes[start..start + bytes.len()]);
        Ok(())
    }
    fn capacity(&self) -> usize {
        self.bytes.len()
    }
}

impl NorFlash for Flash {
    const WRITE_SIZE: usize = 4;
    const ERASE_SIZE: usize = 4096;
    fn erase(&mut self, from: u32, to: u32) -> Result<(), PowerFailure> {
        assert!(
            from.is_multiple_of(4096) && to.is_multiple_of(4096) && to as usize <= self.bytes.len()
        );
        (from as usize..to as usize).try_for_each(|place| self.change(place, |_| 0xff))
    }
    fn write(&mut self, offset: u32, bytes: &[u8]) -> Result<(), PowerFailure> {
        assert!(offset.is_multiple_of(4) && bytes.len().is_multiple_of(4));
        let start = offset as usize;
        bytes.iter().enumerate().try_for_each(|(n, byte)| self.change(start + n, |old| old & byte))
    }
}

/// The same size as the partition of the ESP32.
const SIZE: usize = 80 * 1024;

fn patch(modules: usize) -> Patch {
    let mut patch = Patch::default();
    for _ in 0..modules {
        patch.add("vco");
    }
    patch
}

fn stored(flash: &mut Flash) -> Option<Patch> {
    Memory::open(&mut *flash).1
}

#[test]
fn a_new_card_has_no_patch() {
    assert_eq!(stored(&mut Flash::new(SIZE)), None);
}

#[test]
fn the_last_patch_comes_back() {
    let mut flash = Flash::new(SIZE);
    for modules in [3, 1, 40, 2, 5] {
        // once in a new program and once more in the same
        let (mut memory, _) = Memory::open(&mut flash);
        memory.save(&patch(modules)).unwrap();
        memory.save(&patch(modules + 1)).unwrap();
        assert_eq!(stored(&mut flash), Some(patch(modules + 1)));
    }
}

#[test]
fn a_power_failure_at_any_moment_leaves_the_old_or_the_new_patch() {
    let mut before = Flash::new(SIZE);
    let (mut memory, _) = Memory::open(&mut before);
    memory.save(&patch(1)).unwrap();
    memory.save(&patch(2)).unwrap();
    let length = encode(&patch(3)).len() + 16;
    let moments = (0..4096).step_by(97).chain(4090..4096 + length);
    for power in moments {
        let mut flash = Flash { bytes: before.bytes.clone(), power };
        let (mut memory, _) = Memory::open(&mut flash);
        let saved = memory.save(&patch(3)).is_ok();
        let found = stored(&mut flash);
        let expected =
            if saved { vec![Some(patch(3))] } else { vec![Some(patch(2)), Some(patch(3))] };
        assert!(expected.contains(&found), "power fails after {power}: {found:?}");
    }
}

#[test]
fn a_patch_that_is_too_big_leaves_the_old_one() {
    let mut flash = Flash::new(8192);
    let (mut memory, _) = Memory::open(&mut flash);
    memory.save(&patch(1)).unwrap();
    assert_eq!(memory.save(&patch(2000)), Err(MemoryError::TooBig));
    assert_eq!(stored(&mut flash), Some(patch(1)));
}
