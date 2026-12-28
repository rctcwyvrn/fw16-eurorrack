use alloc::vec::Vec;
use embassy_sync::blocking_mutex::raw::NoopRawMutex;
use embassy_sync::mutex::Mutex;
use rack_link::{Decoder, FromCard, ToCard, encode};
use rack_player::Card;

use crate::{installer, keeper, meter};

/// The card, shared by the lines that lead to it. They all run at the same priority.
pub type SharedCard = Mutex<NoopRawMutex, Card>;

/// One line to the card. Each has its own place in its own stream of bytes.
pub struct Listener {
    card: &'static SharedCard,
    decoder: Decoder<ToCard>,
}

impl Listener {
    pub fn new(card: &'static SharedCard) -> Self {
        Self { card, decoder: Decoder::new() }
    }

    /// Obeys the messages in `bytes` and returns the answers, ready to send.
    pub async fn hear(&mut self, bytes: &[u8]) -> Vec<u8> {
        let mut answers = Vec::new();
        for byte in bytes {
            // a damaged message gets no answer, so the sender knows to repeat it
            if let Some(Ok(message)) = self.decoder.push(*byte) {
                let patch = match &message {
                    ToCard::Install => installer::start(),
                    ToCard::Patch(patch) => Some(patch.clone()),
                    _ => None,
                };
                let answer = self.card.lock().await.hear(message, meter::take);
                if let (Some(patch), Some(FromCard::Accepted)) = (patch, &answer) {
                    keeper::NEWEST.signal(patch);
                }
                answers.extend(answer.iter().flat_map(encode));
            }
        }
        answers
    }
}
