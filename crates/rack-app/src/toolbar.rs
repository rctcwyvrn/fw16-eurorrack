use eframe::egui::{Key, Ui};

use crate::app::App;
use crate::files::{Next, shortcut};
use crate::kinds;
use crate::play_keys::Mode;

impl App {
    pub fn toolbar(&mut self, ui: &mut Ui) {
        let context = ui.ctx().clone();
        // while a question is open, its answer comes first
        let mut chosen = None;
        let mut save = false;
        if self.files.asking.is_none() {
            for (key, next) in [(Key::N, Next::New), (Key::O, Next::Open), (Key::Q, Next::Quit)] {
                if shortcut(&context, key) {
                    chosen = Some(next);
                }
            }
            save = shortcut(&context, Key::S);
        }
        ui.horizontal(|ui| {
            ui.menu_button("Patch", |ui| {
                for (name, next) in [("New", Next::New), ("Open…", Next::Open)] {
                    if ui.button(name).clicked() {
                        chosen = Some(next);
                    }
                }
                save |= ui.button("Save").clicked();
                if ui.button("Save as…").clicked() {
                    self.save_as(&context, None);
                }
                if ui.button("Quit").clicked() {
                    chosen = Some(Next::Quit);
                }
            });
            ui.menu_button("Add module", |ui| {
                for kind in kinds::all() {
                    if ui.button(kind.spec.name).clicked() {
                        self.rack.add(kind);
                        self.rebuild();
                    }
                }
            });
            self.midi_menu(ui);
            self.send_button(ui);
            ui.separator();
            ui.label("Computer keys play");
            let mut mode = self.keys.mode();
            ui.selectable_value(&mut mode, Mode::Switches, "Switches")
                .on_hover_text("1 to 8 and Q to I press the switches of the balcony");
            ui.selectable_value(&mut mode, Mode::Piano, "Piano").on_hover_text(
                "A W S E D F ... play notes like a MIDI keyboard; Z and X change the octave",
            );
            if mode != self.keys.mode() {
                let link = &mut self.link;
                self.keys.set_mode(mode, |message| link.midi(message));
            }
            ui.separator();
            if let Some((module, key)) = self.learning {
                let kind = self.rack.kind_of(module);
                let name = kind.and_then(|kind| kind.param(key)).map_or(key, |param| param.name());
                ui.label(format!("Move a knob on your MIDI keyboard to control {name}"));
                if ui.button("Cancel").clicked() {
                    self.learning = None;
                }
            } else {
                ui.label(&self.status);
            }
        });
        if save {
            self.save(&context, None);
        }
        if let Some(next) = chosen {
            self.request(&context, next);
        }
    }
}
