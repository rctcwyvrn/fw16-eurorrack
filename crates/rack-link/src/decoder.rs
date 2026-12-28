use alloc::vec::Vec;
use core::marker::PhantomData;
use serde::de::DeserializeOwned;

use crate::checksum::checksum;

/// The longest message in bytes. A patch with 100 modules needs about a third of it.
pub const LONGEST: usize = 32 * 1024;

/// A message arrived damaged, or the other end has a different [`LINK_VERSION`](crate::LINK_VERSION).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Broken;

/// Finds the messages in the bytes from a serial line.
pub struct Decoder<T> {
    line: Vec<u8>,
    /// The message is too long; its rest is thrown away.
    overflow: bool,
    message: PhantomData<T>,
}

impl<T: DeserializeOwned> Decoder<T> {
    pub const fn new() -> Self {
        Self { line: Vec::new(), overflow: false, message: PhantomData }
    }

    /// Takes one byte. Returns the message that the byte completes.
    pub fn push(&mut self, byte: u8) -> Option<Result<T, Broken>> {
        if byte != 0 {
            if self.line.len() == LONGEST {
                self.overflow = true;
            } else {
                self.line.push(byte);
            }
            return None;
        }
        let overflow = core::mem::take(&mut self.overflow);
        // also frees the memory of a long patch
        let mut line = core::mem::take(&mut self.line);
        if line.is_empty() {
            return None;
        }
        Some(if overflow { Err(Broken) } else { read(&mut line) })
    }
}

impl<T: DeserializeOwned> Default for Decoder<T> {
    fn default() -> Self {
        Self::new()
    }
}

fn read<T: DeserializeOwned>(line: &mut [u8]) -> Result<T, Broken> {
    let length = cobs::decode_in_place(line).map_err(|_| Broken)?;
    let (plain, sum) = line[..length].split_last_chunk().ok_or(Broken)?;
    if checksum(plain) != u16::from_le_bytes(*sum) {
        return Err(Broken);
    }
    match postcard::take_from_bytes(plain) {
        Ok((message, [])) => Ok(message),
        _ => Err(Broken),
    }
}
