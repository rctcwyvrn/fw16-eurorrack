use std::sync::mpsc::{Receiver, TryRecvError, channel};

use anyhow::Result;
use eframe::egui::{Context, Ui};
use rack_graph::Patch;
use rack_send::{Port, send_patch};

use crate::app::App;

/// The way to the card in the expansion bay or on the desk.
#[derive(Default)]
pub struct Sending {
    /// The card's serial port. `None` looks for it.
    pub port: Option<String>,
    answer: Option<Receiver<Result<()>>>,
}

fn send(port: Option<&str>, patch: Patch) -> Result<()> {
    send_patch(&mut Port::open(port)?, patch)
}

impl App {
    pub fn send_button(&mut self, ui: &mut Ui) {
        let busy = self.sending.answer.is_some();
        ui.add_enabled_ui(!busy, |ui| {
            let button = ui.button("Send to card").on_hover_text(
                "Plays this patch on the card, which keeps it for the next start. \
                 Send it again after a change.",
            );
            if button.clicked() {
                self.send_to_card(ui.ctx());
            }
        });
    }

    /// The card may take seconds to answer, so a thread waits for it and the window keeps working.
    fn send_to_card(&mut self, context: &Context) {
        let (sender, answer) = channel();
        let (port, patch) = (self.sending.port.clone(), self.rack.patch().clone());
        let context = context.clone();
        std::thread::spawn(move || {
            // the window may be gone
            let _ = sender.send(send(port.as_deref(), patch));
            context.request_repaint();
        });
        self.sending.answer = Some(answer);
        self.say("Sending the patch to the card…".into());
    }

    /// Tells how it went, once the card has answered.
    pub fn update_sending(&mut self) {
        let Some(answer) = &self.sending.answer else { return };
        let status = match answer.try_recv() {
            Err(TryRecvError::Empty) => return,
            Ok(Ok(())) => "The card plays this patch".into(),
            Ok(Err(problem)) => format!("Cannot send to the card: {problem:#}"),
            Err(TryRecvError::Disconnected) => "Cannot send to the card".into(),
        };
        self.sending.answer = None;
        self.say(status);
    }
}
