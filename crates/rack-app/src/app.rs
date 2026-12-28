use eframe::egui::{CentralPanel, Frame, Panel, Ui, ViewportCommand};

use crate::action::Action;
use crate::cables::Loose;
use crate::files::Files;
use crate::link::Link;
use crate::midi_menu::Keyboard;
use crate::play_keys::PlayKeys;
use crate::rack::Rack;
use crate::rack_view;
use crate::sending::Sending;

/// Everything in the window. The patch in `rack` is the truth, and the engine follows it.
pub struct App {
    pub rack: Rack,
    pub link: Link,
    pub files: Files,
    pub sending: Sending,
    pub keyboard: Keyboard,
    pub keys: PlayKeys,
    /// The cable in the hand.
    pub loose: Option<Loose>,
    /// The knob that waits for a MIDI knob to follow.
    pub learning: Option<(u16, &'static str)>,
    pub status: String,
    title: String,
}

impl App {
    pub fn new(link: Link) -> Self {
        Self {
            rack: Rack::default(),
            link,
            files: Files::default(),
            sending: Sending::default(),
            keyboard: Keyboard::default(),
            keys: PlayKeys::default(),
            loose: None,
            learning: None,
            status: String::new(),
            title: String::new(),
        }
    }

    /// Shows a message in the toolbar.
    pub fn say(&mut self, status: String) {
        self.status = status;
    }

    /// Plays the patch after modules, cables or MIDI knobs changed.
    pub fn rebuild(&mut self) {
        if let Err(problem) = self.link.play(self.rack.patch()) {
            self.say(format!("Cannot play this patch: {problem}"));
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        self.link.tidy();
        self.follow_keyboard();
        self.update_sending();
        if self.files.asking.is_none() {
            let link = &mut self.link;
            self.keys.read(ui, |message| link.midi(message));
        }
        Panel::top("toolbar").show(ui, |ui| self.toolbar(ui));
        let (actions, cables_changed) = CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| rack_view::show(ui, &mut self.rack, &mut self.loose))
            .inner;
        let mut rebuild = cables_changed;
        for action in actions {
            rebuild |= self.act(action);
        }
        if rebuild {
            self.rebuild();
        }
        self.update_files(ui.ctx());
        let title = self.title();
        if title != self.title {
            ui.ctx().send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }

    /// Carries out an action. Returns whether the engine has to be built again.
    fn act(&mut self, action: Action) -> bool {
        match action {
            Action::Turn { module, key, value } => {
                self.rack.turn(module, key, value);
                self.link.turn(module, key, value);
                false
            }
            Action::Move { module, place } => {
                self.rack.move_to(module, place);
                false
            }
            Action::Remove { module } => {
                self.rack.remove(module);
                self.learning = self.learning.filter(|(learning, _)| *learning != module);
                true
            }
            // the view has the cable in its hand already
            Action::Pull(_) => false,
            Action::Learn { module, key } => {
                self.learning = Some((module, key));
                false
            }
            Action::Forget { module, key } => {
                self.rack.follow(module, key, None);
                true
            }
        }
    }

    /// Follows the knobs of the MIDI keyboard. The engine hears them by itself.
    fn follow_keyboard(&mut self) {
        let moved: Vec<(u8, f32)> = self.keyboard.moved().collect();
        for (controller, position) in moved {
            self.hear_controller(controller, position);
        }
    }

    pub fn hear_controller(&mut self, controller: u8, position: f32) {
        if let Some((module, key)) = self.learning.take() {
            self.rack.follow(module, key, Some(controller));
            self.rack.turn_mapped(controller, position);
            self.rebuild();
        } else {
            self.rack.turn_mapped(controller, position);
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}
