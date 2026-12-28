use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use anyhow::{Context as _, Result};
use eframe::egui::{self, Context, Id, Modal, ViewportCommand};
use rack_graph::Patch;

use crate::app::App;
use crate::rack::Rack;

/// Something that replaces the patch in the window. It may have to ask about unsaved changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    New,
    Open,
    Quit,
}

enum Purpose {
    Open,
    /// And afterwards go on with this.
    Save(Option<Next>),
}

/// The file of the patch and the questions around it.
#[derive(Default)]
pub struct Files {
    pub path: Option<PathBuf>,
    /// The patch as it is on the disk.
    saved: Patch,
    /// "Save the changes?", before this.
    pub asking: Option<Next>,
    dialog: Option<(Purpose, Receiver<PathBuf>)>,
    quitting: bool,
}

fn read(path: &Path) -> Result<Patch> {
    let text = std::fs::read_to_string(path)?;
    serde_json::from_str(&text).context("this is not a patch")
}

/// Writes a new file and then swaps the names, so that a crash never leaves half a patch.
fn write(path: &Path, patch: &Patch) -> Result<()> {
    let mut text = serde_json::to_string_pretty(patch)?;
    text.push('\n');
    let part = path.with_extension("json.part");
    std::fs::write(&part, text)?;
    std::fs::rename(&part, path)?;
    Ok(())
}

impl App {
    pub fn is_changed(&self) -> bool {
        *self.rack.patch() != self.files.saved
    }

    /// Opens a patch file. If it is broken, the old patch stays.
    pub fn open(&mut self, path: PathBuf) {
        let result = read(&path).and_then(|patch| Ok(self.replace(patch)?));
        match result {
            Ok(()) => {
                self.say(String::new());
                self.files.path = Some(path);
            }
            Err(problem) => self.say(format!("Cannot open {}: {problem:#}", path.display())),
        }
    }

    fn replace(&mut self, patch: Patch) -> Result<(), rack_graph::PatchError> {
        self.link.play(&patch, &self.held_switches())?;
        self.rack = Rack::new(patch);
        // new places alone are not a change worth asking about
        self.files.saved = self.rack.patch().clone();
        self.loose = None;
        self.learning = None;
        Ok(())
    }

    /// Does `next`, after a question if something is not saved.
    pub fn request(&mut self, context: &Context, next: Next) {
        if self.is_changed() {
            self.files.asking = Some(next);
        } else {
            self.go(context, next);
        }
    }

    fn go(&mut self, context: &Context, next: Next) {
        match next {
            Next::New => {
                if self.replace(Patch::default()).is_ok() {
                    self.files.path = None;
                }
            }
            Next::Open => self.ask_path(context, Purpose::Open),
            Next::Quit => {
                self.files.quitting = true;
                context.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    /// Saves to the known file, or asks for one. Then does `next`.
    pub fn save(&mut self, context: &Context, next: Option<Next>) {
        match self.files.path.clone() {
            Some(path) => self.save_to(context, path, next),
            None => self.save_as(context, next),
        }
    }

    pub fn save_as(&mut self, context: &Context, next: Option<Next>) {
        self.ask_path(context, Purpose::Save(next));
    }

    fn save_to(&mut self, context: &Context, path: PathBuf, next: Option<Next>) {
        if let Err(problem) = write(&path, self.rack.patch()) {
            // `next` would lose the patch
            self.say(format!("Cannot save {}: {problem:#}", path.display()));
            return;
        }
        self.say(format!("Saved {}", path.display()));
        self.files.saved = self.rack.patch().clone();
        self.files.path = Some(path);
        if let Some(next) = next {
            self.go(context, next);
        }
    }

    /// The dialog has a thread of its own, so that the window keeps working.
    fn ask_path(&mut self, context: &Context, purpose: Purpose) {
        if self.files.dialog.is_some() {
            return;
        }
        let mut dialog = rfd::FileDialog::new().add_filter("Patch", &["json"]);
        if let Some(folder) = self.files.path.as_deref().and_then(Path::parent)
            && let Ok(folder) = std::path::absolute(folder)
        {
            dialog = dialog.set_directory(folder);
        }
        let saves = matches!(purpose, Purpose::Save(_));
        let (sender, answer) = channel();
        let context = context.clone();
        std::thread::spawn(move || {
            let path = match saves {
                true => dialog.set_file_name("patch.json").save_file(),
                false => dialog.pick_file(),
            };
            if let Some(path) = path {
                // the window may be gone
                let _ = sender.send(path);
            }
            // the window sees the end of the thread as "cancelled"
            drop(sender);
            context.request_repaint();
        });
        self.files.dialog = Some((purpose, answer));
    }

    /// Everything about files that happens in each frame.
    pub fn update_files(&mut self, context: &Context) {
        if let Some((_, answer)) = &self.files.dialog {
            let answer = answer.try_recv();
            if answer != Err(TryRecvError::Empty)
                && let Some((purpose, _)) = self.files.dialog.take()
                && let Ok(path) = answer
            {
                match purpose {
                    Purpose::Open => self.open(path),
                    Purpose::Save(next) => {
                        let path = if path.extension().is_some() {
                            path
                        } else {
                            path.with_extension("json")
                        };
                        self.save_to(context, path, next);
                    }
                }
            }
        }
        let closing = context.input(|input| input.viewport().close_requested());
        if closing && !self.files.quitting && self.is_changed() {
            context.send_viewport_cmd(ViewportCommand::CancelClose);
            self.files.asking = Some(Next::Quit);
        }
        if let Some(next) = self.files.asking {
            self.ask_to_save(context, next);
        }
    }

    fn ask_to_save(&mut self, context: &Context, next: Next) {
        let modal = Modal::new(Id::unique("save the changes")).show(context, |ui| {
            ui.set_width(300.0);
            ui.heading("Save the changes to this patch?");
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let save = ui.button("Save").clicked();
                let discard = ui.button("Discard").clicked();
                let cancel = ui.button("Cancel").clicked();
                if save || discard || cancel {
                    self.files.asking = None;
                }
                if save {
                    self.save(context, Some(next));
                } else if discard {
                    self.go(context, next);
                }
            });
        });
        if modal.should_close() {
            self.files.asking = None;
        }
    }

    /// The name of the window: the file, with a dot while there are unsaved changes.
    pub fn title(&self) -> String {
        let name = self.files.path.as_deref().and_then(Path::file_stem);
        let name = name.map_or("Untitled".into(), |name| name.to_string_lossy());
        let mark = if self.is_changed() { "• " } else { "" };
        format!("{mark}{name} – Rack")
    }
}

/// The shortcuts for files.
pub fn shortcut(context: &Context, key: egui::Key) -> bool {
    context.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, key))
}
