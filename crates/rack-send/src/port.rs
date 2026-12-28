use std::fs;
use std::io::Write;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use rack_link::{Decoder, FromCard, LINK_VERSION, ToCard, encode};
use serialport::SerialPort;

/// Linux lists USB serial ports here, with the name that the device gives itself.
const PORTS: &str = "/dev/serial/by-id";
/// First the ESP32, which stores the patch. Its name is built into the chip, so another ESP32 may
/// have it too. Then a Daisy on its own.
const NAMES: [&str; 2] = ["Espressif_USB_JTAG_serial_debug_unit", "Framework_16_rack"];

/// Loading a big patch takes the card a moment.
const PATIENCE: Duration = Duration::from_secs(3);
/// Opening the port may restart the ESP32, and then the first question gets lost.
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
        Err(problem.unwrap_or_else(|| {
            anyhow!(
                "the card is not connected. If it is, name its port with --port, for example \
                 /dev/ttyACM0"
            )
        }))
    }

    fn greet(path: &str) -> Result<Self> {
        // a USB serial port ignores the speed; the line to the ESP32 has this one
        let serial = serialport::new(path, 1_000_000)
            .timeout(Duration::from_millis(50))
            .open()
            .with_context(|| format!("cannot open {path}"))?;
        let mut port = Self { serial, decoder: Decoder::new() };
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
            FromCard::Hello { link_version: 0 } => {
                bail!("the ESP32 and the Daisy have different versions; install both again")
            }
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

/// The ports that may lead to the card, the best first.
fn find() -> Vec<String> {
    let ports = fs::read_dir(PORTS).into_iter().flatten().flatten();
    let paths: Vec<_> = ports.map(|port| port.path().to_string_lossy().into_owned()).collect();
    NAMES
        .iter()
        .flat_map(|name| paths.iter().filter(move |path| path.contains(name)).cloned())
        .collect()
}
