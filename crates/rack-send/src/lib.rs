//! The computer's end of the line to the card, for `rack-send` and the rack window.

mod port;

use anyhow::{Result, bail};
use rack_graph::Patch;
use rack_link::{FromCard, ToCard};

pub use port::Port;

/// Plays a patch on the card. The ESP32 also stores it.
pub fn send_patch(port: &mut Port, patch: Patch) -> Result<()> {
    match port.ask(&ToCard::Patch(patch))? {
        FromCard::Accepted => Ok(()),
        FromCard::Refused(reason) => bail!("the card refused the patch: {reason}"),
        other => bail!("the card gave an odd answer: {other:?}"),
    }
}
