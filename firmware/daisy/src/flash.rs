use core::convert::Infallible;

use daisy_embassy::flash::{Flash, FlashBuilder};
use embassy_stm32::mode::Blocking;
use embedded_storage::nor_flash::{ErrorType, NorFlash, ReadNorFlash};

/// The place for the patch in the 8 MB flash chip. The bootloader keeps the program in the same
/// chip, between 0x40000 and 0xC0000, and erases 64 KB at once, so this is far away from it.
const START: u32 = 0x7C_0000;
const SIZE: usize = 128 * 1024;

/// The part of the flash chip that belongs to the patch. The sound does not wait for it, because
/// neither the program nor any data is read from this chip while it plays.
pub struct PatchFlash(Flash<'static, Blocking>);

impl PatchFlash {
    pub fn new(chip: FlashBuilder<'static>) -> Self {
        Self(chip.build())
    }
}

impl ErrorType for PatchFlash {
    type Error = Infallible;
}

impl ReadNorFlash for PatchFlash {
    const READ_SIZE: usize = 1;

    fn read(&mut self, offset: u32, bytes: &mut [u8]) -> Result<(), Infallible> {
        assert!(offset as usize + bytes.len() <= SIZE);
        self.0.read(START + offset, bytes);
        Ok(())
    }

    fn capacity(&self) -> usize {
        SIZE
    }
}

impl NorFlash for PatchFlash {
    const WRITE_SIZE: usize = 1;
    const ERASE_SIZE: usize = 4096;

    /// Does nothing: `write` of daisy-embassy erases by itself, and twice would take twice as long.
    fn erase(&mut self, _from: u32, _to: u32) -> Result<(), Infallible> {
        Ok(())
    }

    /// Erases all sectors that it touches, so it has to start with a new one.
    fn write(&mut self, offset: u32, bytes: &[u8]) -> Result<(), Infallible> {
        assert!(offset.is_multiple_of(Self::ERASE_SIZE as u32));
        assert!(offset as usize + bytes.len() <= SIZE);
        self.0.write(START + offset, bytes);
        Ok(())
    }
}
