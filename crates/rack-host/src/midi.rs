use anyhow::{Result, anyhow};
use midir::{MidiInput, MidiInputConnection};
use rackkit_core::prelude::MidiMessage;

const CLIENT: &str = "rack-sim";

/// The names of the MIDI inputs.
pub fn ports() -> Result<Vec<String>> {
    let input = MidiInput::new(CLIENT)?;
    Ok(input.ports().iter().filter_map(|port| input.port_name(port).ok()).collect())
}

/// An open keyboard. It closes when this is dropped.
pub struct Keyboard {
    pub name: String,
    _connection: MidiInputConnection<()>,
}

/// Calls `send` for each message of a keyboard, on a thread of its own.
///
/// Without `wanted`, no keyboard is fine: the computer's keys still work.
pub fn connect(
    wanted: Option<&str>,
    mut send: impl FnMut(MidiMessage) + Send + 'static,
) -> Result<Option<Keyboard>> {
    let input = MidiInput::new(CLIENT)?;
    let names = ports()?;
    let Some(name) = choose(&names, wanted) else {
        return match wanted {
            Some(wanted) => Err(anyhow!("no MIDI input is called \"{wanted}\"")),
            None => Ok(None),
        };
    };
    let ports = input.ports();
    let port = ports
        .iter()
        .find(|port| input.port_name(port).is_ok_and(|port| port == *name))
        .ok_or_else(|| anyhow!("{name} was unplugged"))?;
    let forward = move |_time: u64, bytes: &[u8], _: &mut ()| {
        if let Some(message) = MidiMessage::from_bytes(bytes) {
            send(message);
        }
    };
    let connection = input
        .connect(port, "notes", forward, ())
        .map_err(|problem| anyhow!("cannot open {name}: {problem}"))?;
    Ok(Some(Keyboard { name: name.clone(), _connection: connection }))
}

/// Linux always has a "Midi Through" port, which is not a keyboard.
fn choose<'a>(names: &'a [String], wanted: Option<&str>) -> Option<&'a String> {
    names.iter().find(|name| match wanted {
        Some(wanted) => name.to_lowercase().contains(&wanted.to_lowercase()),
        None => !name.contains("Midi Through"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs the MIDI sequencer of the kernel"]
    fn a_note_travels_from_a_port_to_the_queue() {
        use midir::MidiOutput;
        use midir::os::unix::VirtualOutput;
        use rackkit_core::prelude::Note;

        let keyboard = MidiOutput::new("rack-sim test").unwrap();
        let mut keyboard = keyboard.create_virtual("fake keyboard").unwrap();
        let (sender, received) = std::sync::mpsc::channel();
        let send = move |message| sender.send(message).unwrap();
        let _keyboard = connect(Some("fake keyboard"), send).unwrap().unwrap();
        keyboard.send(&[0x90, 60, 127]).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(100));
        let note = Note::new(0, 60);
        assert_eq!(received.try_recv(), Ok(MidiMessage::NoteOn { note, velocity: 1.0 }));
    }

    #[test]
    fn chooses_a_real_keyboard() {
        let names = ["Midi Through Port-0", "KeyStep 37", "Launchpad"].map(String::from);
        assert_eq!(choose(&names, None), Some(&names[1]));
        assert_eq!(choose(&names, Some("launch")), Some(&names[2]));
        assert_eq!(choose(&names, Some("piano")), None);
        assert_eq!(choose(&names[..1], None), None);
    }
}
