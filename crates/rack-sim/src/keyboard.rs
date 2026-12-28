use std::io::{IsTerminal, stdin, stdout};
use std::time::{Duration, Instant};

use anyhow::Result;
use crossterm::event::{
    Event, KeyCode, KeyEventKind, KeyModifiers, KeyboardEnhancementFlags,
    PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags, poll, read,
};
use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, supports_keyboard_enhancement};
use rackkit_core::prelude::{MidiMessage, Note};
use rtrb::Producer;

use rack_host::{Command, Keys};

/// Many terminals do not tell when a key goes up. A note then ends this long after the last sign
/// of its key, which is longer than the pause before a held key repeats.
const HOLD: Duration = Duration::from_millis(600);

/// Plays the computer's keys until Esc or Ctrl+C.
pub fn run(mut queue: Producer<Command>) -> Result<()> {
    if !stdin().is_terminal() {
        println!("no terminal: playing until the program is stopped");
        loop {
            std::thread::park();
        }
    }
    println!("play: a w s e d f t g y h u j k   octave: z x   quit: Esc");
    let terminal = Terminal::open()?;
    if !terminal.sees_release {
        println!("this terminal hides key releases, so notes end by themselves\r");
    }

    let mut keys = Keys::default();
    let mut held: Vec<(char, Instant)> = Vec::new();
    let mut send = |message| {
        // full only if the sound has stopped
        let _ = queue.push(Command::Midi(message));
    };
    let on = |key| MidiMessage::NoteOn { note: Note::new(0, key), velocity: 0.8 };
    let off = |key| MidiMessage::NoteOff { note: Note::new(0, key), velocity: 0.5 };
    loop {
        if poll(Duration::from_millis(10))?
            && let Event::Key(event) = read()?
        {
            let control = event.modifiers.contains(KeyModifiers::CONTROL);
            match (event.code, event.kind) {
                (KeyCode::Esc, _) => return Ok(()),
                (KeyCode::Char('c'), _) if control => return Ok(()),
                (KeyCode::Char('z'), KeyEventKind::Press) => keys.shift(-1),
                (KeyCode::Char('x'), KeyEventKind::Press) => keys.shift(1),
                (KeyCode::Char(key), KeyEventKind::Release) => {
                    keys.release(key).map(off).into_iter().for_each(&mut send);
                }
                (KeyCode::Char(key), _) => {
                    keys.press(key).map(on).into_iter().for_each(&mut send);
                    held.retain(|(other, _)| *other != key);
                    held.push((key, Instant::now()));
                }
                _ => {}
            }
        }
        if !terminal.sees_release {
            for (key, _) in held.extract_if(.., |(_, since)| since.elapsed() > HOLD) {
                keys.release(key).map(off).into_iter().for_each(&mut send);
            }
        }
    }
}

/// The terminal in raw mode. It goes back to normal when this is dropped, also after an error.
struct Terminal {
    sees_release: bool,
}

impl Terminal {
    fn open() -> Result<Self> {
        enable_raw_mode()?;
        let mut terminal = Self { sees_release: false };
        if supports_keyboard_enhancement().unwrap_or(false) {
            execute!(
                stdout(),
                PushKeyboardEnhancementFlags(
                    KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
                        | KeyboardEnhancementFlags::REPORT_EVENT_TYPES
                        | KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES
                )
            )?;
            terminal.sees_release = true;
        }
        Ok(terminal)
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        if self.sees_release {
            let _ = execute!(stdout(), PopKeyboardEnhancementFlags);
        }
        let _ = disable_raw_mode();
    }
}
