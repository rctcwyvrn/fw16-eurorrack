use std::sync::mpsc::Receiver;

use eframe::egui::{Context, Ui};
use rack_host::{Command, midi};
use rackkit_core::prelude::MidiMessage;

use crate::app::App;
use crate::link::MidiQueue;

/// The MIDI keyboard that the window listens to.
#[derive(Default)]
pub struct Keyboard {
    open: Option<midi::Keyboard>,
    /// The messages for the window: it shows the knobs that move. The sound has its own queue.
    messages: Option<Receiver<MidiMessage>>,
    ports: Vec<String>,
}

impl Keyboard {
    fn connect(
        &mut self,
        context: &Context,
        wanted: Option<&str>,
        queue: MidiQueue,
    ) -> anyhow::Result<()> {
        // the old one closes first: some devices open only once
        self.open = None;
        self.ports = midi::ports()?;
        let (sender, messages) = std::sync::mpsc::channel();
        self.messages = Some(messages);
        let context = context.clone();
        self.open = midi::connect(wanted, move |message| {
            if let Ok(mut queue) = queue.lock() {
                // full only if the sound has stopped
                let _ = queue.push(Command::Midi(message));
            }
            if matches!(message, MidiMessage::ControlChange { .. }) {
                // the window may be closing
                let _ = sender.send(message);
                context.request_repaint();
            }
        })?;
        Ok(())
    }

    /// The knobs that moved on the keyboard since the last frame.
    pub fn moved(&self) -> impl Iterator<Item = (u8, f32)> + '_ {
        let messages = self.messages.iter().flat_map(Receiver::try_iter);
        messages.filter_map(|message| match message {
            MidiMessage::ControlChange { controller, value, .. } => Some((controller, value)),
            _ => None,
        })
    }
}

impl App {
    /// Opens a MIDI keyboard, or the first one that is there.
    pub fn connect_keyboard(&mut self, context: &Context, wanted: Option<&str>) {
        let queue = self.link.midi.clone();
        if let Err(problem) = self.keyboard.connect(context, wanted, queue) {
            self.say(format!("MIDI: {problem:#}"));
        }
    }

    pub fn midi_menu(&mut self, ui: &mut Ui) {
        let name = self.keyboard.open.as_ref().map(|keyboard| keyboard.name.clone());
        let title = format!("MIDI: {}", name.as_deref().unwrap_or("no keyboard"));
        let mut wanted = None;
        ui.menu_button(title, |ui| {
            for port in &self.keyboard.ports {
                if ui.selectable_label(Some(port) == name.as_ref(), port).clicked() {
                    wanted = Some(Some(port.clone()));
                    ui.close();
                }
            }
            if ui.button("Search again").clicked() {
                wanted = Some(None);
            }
        });
        if let Some(wanted) = wanted {
            self.connect_keyboard(ui.ctx(), wanted.as_deref());
        }
    }
}
