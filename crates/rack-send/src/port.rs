use std::fs;
use std::io::Write;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use rack_link::{Decoder, FromCard, LINK_VERSION, ToCard, encode};
use serialport::SerialPort;

/// Linux lists USB serial ports here, with the name that the device gives itself.
const PORTS: &str = "/dev/serial/by-id";
/// The name that the Daisy's program gives itself.
const NAME: &str = "Framework_16_rack";

const NO_CARD: &str = "no card found; is its USB cable connected?";

/// Loading a big patch takes the card a moment.
const PATIENCE: Duration = Duration::from_secs(3);
/// The card may still be starting, and then the first question gets lost.
const GREETINGS: usize = 3;
const GREETING_PATIENCE: Duration = Duration::from_secs(1);

/// The connection to the card.
pub struct Port {
    serial: Box<dyn SerialPort>,
    decoder: Decoder<FromCard>,
}

impl Port {
    /// Opens `path`, or looks for the card, and checks that both speak the same version.
    pub fn open(path: Option<&str>) -> Result<Self> {
        if let Some(path) = path {
            return Self::greet(path);
        }
        let mut problem = None;
        for path in find() {
            match Self::greet(&path) {
                Ok(port) => return Ok(port),
                Err(reason) => problem = problem.or(Some(reason.context(path))),
            }
        }
        Err(problem.unwrap_or_else(|| anyhow!(NO_CARD)))
    }

    fn greet(path: &str) -> Result<Self> {
        let mut port = Self::connect(path)?;
        let mut answer = None;
        for _ in 0..GREETINGS {
            port.send(&ToCard::Hello)?;
            answer = port.hear(GREETING_PATIENCE)?;
            if answer.is_some() {
                break;
            }
        }
        match answer.context("the card does not answer")? {
            FromCard::Hello { link_version: LINK_VERSION } => Ok(port),
            FromCard::Hello { link_version } => bail!(
                "the card speaks version {link_version} and this program version {LINK_VERSION}; \
                 install the firmware again"
            ),
            other => bail!("the card gave an odd answer: {other:?}"),
        }
    }

    fn connect(path: &str) -> Result<Self> {
        // a USB serial port ignores the speed
        let serial = serialport::new(path, 1_000_000)
            .timeout(Duration::from_millis(50))
            .open()
            .with_context(|| format!("cannot open {path}"))?;
        Ok(Self { serial, decoder: Decoder::new() })
    }

    pub fn send(&mut self, message: &ToCard) -> Result<()> {
        self.serial.write_all(&encode(message)).context("the card is gone")
    }

    /// Sends a message and waits for its answer.
    pub fn ask(&mut self, message: &ToCard) -> Result<FromCard> {
        self.send(message)?;
        self.hear(PATIENCE)?.context("the card does not answer")
    }

    /// The next answer, or `None` if there is none in time.
    fn hear(&mut self, patience: Duration) -> Result<Option<FromCard>> {
        let start = Instant::now();
        let mut bytes = [0; 256];
        while start.elapsed() < patience {
            let count = match self.serial.read(&mut bytes) {
                Ok(count) => count,
                Err(problem) if problem.kind() == std::io::ErrorKind::TimedOut => continue,
                Err(problem) => return Err(problem).context("the card is gone"),
            };
            for byte in &bytes[..count] {
                // a damaged answer counts as none
                if let Some(Ok(answer)) = self.decoder.push(*byte) {
                    return Ok(Some(answer));
                }
            }
        }
        Ok(None)
    }
}

/// Restarts the card into its installer. Its program may be older than this one, so the versions do
/// not matter.
pub fn start_installer(path: Option<&str>) -> Result<()> {
    let path = path.map(str::to_owned).or_else(|| find().into_iter().next()).context(NO_CARD)?;
    let mut port = Port::connect(&path)?;
    port.send(&ToCard::Install)?;
    // the restart cuts the connection
    match port.hear(PATIENCE) {
        Err(_) => Ok(()),
        Ok(_) => bail!("the card did not restart"),
    }
}

/// The ports that may lead to the card.
fn find() -> Vec<String> {
    let ports = fs::read_dir(PORTS).into_iter().flatten().flatten();
    let paths = ports.map(|port| port.path().to_string_lossy().into_owned());
    paths.filter(|path| path.contains(NAME)).collect()
}
