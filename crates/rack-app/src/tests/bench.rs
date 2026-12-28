use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use rack_host::Blocks;

use crate::app::App;
use crate::link::Link;

/// A window without a screen and a sound card without a speaker.
pub struct Bench {
    pub window: Harness<'static, App>,
    pub blocks: Blocks,
}

impl Bench {
    pub fn new() -> Self {
        let (link, blocks) = Link::new();
        let window = Harness::builder()
            .with_size(vec2(1280.0, 860.0))
            // two clicks are a double click only if they are fast
            .with_step_dt(1.0 / 60.0)
            .build_ui_state(|ui, app: &mut App| app.show(ui), App::new(link));
        let mut bench = Self { window, blocks };
        bench.window.run();
        bench
    }

    pub fn app(&mut self) -> &mut App {
        self.window.state_mut()
    }

    /// Adds modules from the menu.
    pub fn add(&mut self, names: &[&str]) {
        for name in names {
            self.click("Add module");
            self.click(name);
        }
    }

    pub fn click(&mut self, label: &str) {
        self.window.get_by_label(label).click();
        self.window.run();
    }

    pub fn at(&self, label: &str) -> Pos2 {
        self.window.get_by_label(label).rect().center()
    }

    /// Drags with the mouse in a few steps, as a hand does.
    pub fn drag(&mut self, from: Pos2, to: Pos2) {
        self.window.hover_at(from);
        self.window.run();
        self.window.drag_at(from);
        self.window.run();
        for step in 1..=4 {
            self.window.hover_at(from.lerp(to, step as f32 / 4.0));
            self.window.run();
        }
        self.window.drop_at(to);
        self.window.run();
    }

    pub fn plug(&mut self, from: &str, to: &str) {
        self.drag(self.at(from), self.at(to));
    }

    pub fn hold_mouse(&mut self, label: &str, pressed: bool) {
        let pos = self.at(label);
        let modifiers = Modifiers::NONE;
        self.window.event(Event::PointerMoved(pos));
        let button = PointerButton::Primary;
        self.window.event(Event::PointerButton { pos, button, pressed, modifiers });
        self.window.run();
    }

    pub fn key(&mut self, key: Key, pressed: bool) {
        match pressed {
            true => self.window.key_down(key),
            false => self.window.key_up(key),
        }
        self.window.run();
    }

    /// The cables as text, for example `4 out > 5 in`.
    pub fn cables(&mut self) -> Vec<String> {
        let cables = &self.app().rack.patch().cables;
        let text = cables.iter().map(|cable| {
            let (from, to) = (&cable.from, &cable.to);
            format!("{} {} > {} {}", from.module, from.key, to.module, to.key)
        });
        text.collect()
    }

    /// Plays 200 ms and returns the peak of the second half, after fades and envelopes.
    pub fn listen(&mut self) -> f32 {
        let mut out = vec![0.0; 2 * 9600];
        self.blocks.fill(&mut out);
        out[9600..].iter().fold(0.0, |peak, sample| sample.abs().max(peak))
    }
}
