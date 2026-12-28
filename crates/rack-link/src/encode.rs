use alloc::vec;
use alloc::vec::Vec;
use serde::Serialize;

use crate::checksum::checksum;

/// Turns a message into bytes for the line: the message and its checksum, rewritten so that they
/// contain no 0 (COBS), and then a 0. A receiver that lost its place waits for the next 0.
pub fn encode<T: Serialize>(message: &T) -> Vec<u8> {
    let mut plain = postcard::to_allocvec(message).expect("messages have no part that can fail");
    plain.extend(checksum(&plain).to_le_bytes());
    let mut line = vec![0; cobs::max_encoding_length(plain.len()) + 1];
    let length = cobs::encode(&plain, &mut line);
    line.truncate(length + 1);
    line
}
