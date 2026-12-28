use std::fs;
use std::io::Write;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use rack_link::{Decoder, FromCard, LINK_VERSION, ToCard, encode};
use serialport::SerialPort;

/// Linux lists USB serial ports here, with the name that the card gives itself.
const PORTS: &str = "/dev/serial/by-id";
const NAME: &str = "Framework_16_rack";

/// Loading a big patch takes the card a moment.
const PATIENCE: Duration = Duration::from_secs(3);

/// The connection to the card.
pub struct Port {
    serial: Box<dyn SerialPort>,
    decoder: Decoder<FromCard>,
}

impl Port {
    /// Opens `path`, or looks for the card, and checks that both speak the same version.
    pub fn open(path: Option<&str>) -> Result<Self> {
        let path = match path {
            Some(path) => path.to_string(),
            None => find()?,
        };
        // a USB serial port ignores the speed; the line to the ESP32 has this one
        let serial = serialport::new(&path, 1_000_000)
            .timeout(Duration::from_millis(50))
            .open()
            .with_context(|| format!("cannot open {path}"))?;
        let mut port = Self { serial, decoder: Decoder::new() };
        match port.ask(&ToCard::Hello)? {
            FromCard::Hello { link_version: LINK_VERSION } => Ok(port),
            FromCard::Hello { link_version } => bail!(
                "the card speaks version {link_version} and this program version {LINK_VERSION}; \
                 install the firmware again"
            ),
            other => bail!("the card gave an odd answer: {other:?}"),
        }
    }

    pub fn send(&mut self, message: &ToCard) -> Result<()> {
        self.serial.write_all(&encode(message)).context("the card is gone")
    }

    /// Sends a message and waits for its answer.
    pub fn ask(&mut self, message: &ToCard) -> Result<FromCard> {
        self.send(message)?;
        let start = Instant::now();
        let mut bytes = [0; 256];
        while start.elapsed() < PATIENCE {
            let count = match self.serial.read(&mut bytes) {
                Ok(count) => count,
                Err(problem) if problem.kind() == std::io::ErrorKind::TimedOut => continue,
                Err(problem) => return Err(problem).context("the card is gone"),
            };
            for byte in &bytes[..count] {
                // a damaged answer counts as none
                if let Some(Ok(answer)) = self.decoder.push(*byte) {
                    return Ok(answer);
                }
            }
        }
        bail!("the card does not answer")
    }
}

fn find() -> Result<String> {
    let ports = fs::read_dir(PORTS).into_iter().flatten().flatten();
    let mut paths = ports.map(|port| port.path().to_string_lossy().into_owned());
    paths.find(|path| path.contains(NAME)).context(
        "the card is not connected. If it is, name its port with --port, for example /dev/ttyACM0",
    )
}
