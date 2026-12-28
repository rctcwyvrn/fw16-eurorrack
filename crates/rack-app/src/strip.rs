use eframe::egui::{
    Align2, FontId, Id, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2,
};

use crate::kinds;
use crate::knob::{self, Look};
use crate::layout::BALCONY;
use crate::play_keys::{KEYS, Mode, PlayKeys};
use crate::rack::Rack;
use crate::theme;

pub const SWITCHES: usize = 16;
const KNOBS: [(&str, &str); 4] =
    [("knob1", "Knob 1"), ("knob2", "Knob 2"), ("knob3", "Knob 3"), ("knob4", "Knob 4")];
pub const HEIGHT: f32 = 116.0;
const SWITCH: f32 = 46.0;
const SPACE: f32 = 6.0;

/// The keys of the balcony's switches in a patch.
pub const KEYS_IN_PATCH: [&str; SWITCHES] = [
    "switch1", "switch2", "switch3", "switch4", "switch5", "switch6", "switch7", "switch8",
    "switch9", "switch10", "switch11", "switch12", "switch13", "switch14", "switch15", "switch16",
];

/// What the balcony's controls did in this frame.
pub struct Touched {
    /// The switches that are down, with the mouse or a key.
    pub switches: [bool; SWITCHES],
    pub knobs: Vec<(&'static str, f32)>,
}

/// Draws the balcony of the card. Without a Balcony module it has nothing to control.
pub fn show(ui: &mut Ui, rack: &Rack, keys: &PlayKeys) -> Touched {
    let module = rack.modules().find(|(_, kind, _)| kind.spec.key == BALCONY);
    let mut touched = Touched { switches: keys.switches, knobs: Vec::new() };
    let width = 8.0 * (SWITCH + SPACE) + 24.0 + KNOBS.len() as f32 * 64.0;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT), Sense::hover());
    let left = rect.min + vec2(((rect.width() - width) / 2.0).max(0.0), 7.0);
    let Some((module, kind, _)) = module else {
        let text = "Add a Balcony module to use the switches and knobs of the card.";
        let font = FontId::proportional(14.0);
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, font, theme::DIM);
        return touched;
    };

    for (switch, down) in touched.switches.iter_mut().enumerate() {
        let offset = vec2((switch % 8) as f32, (switch / 8) as f32) * (SWITCH + SPACE);
        let area = Rect::from_min_size(left + offset, vec2(SWITCH, SWITCH));
        let response = ui.interact(area, Id::unique(("switch", switch)), Sense::click_and_drag());
        *down |= response.is_pointer_button_down_on();
        let name = format!("Switch {}", switch + 1);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
        let fill = if *down { theme::ACCENT } else { theme::SWITCH };
        let edge = Stroke::new(1.0, theme::BACK);
        let painter = ui.painter();
        painter.rect(area, 5.0, fill, edge, StrokeKind::Inside);
        let number =
            area.center() - vec2(0.0, if keys.mode() == Mode::Switches { 6.0 } else { 0.0 });
        let font = FontId::proportional(15.0);
        painter.text(number, Align2::CENTER_CENTER, switch + 1, font, theme::LIGHT);
        if keys.mode() == Mode::Switches {
            let key = format!("key {}", KEYS[switch].name());
            let below = area.center() + vec2(0.0, 12.0);
            let ink = if *down { theme::LIGHT } else { theme::DIM };
            painter.text(below, Align2::CENTER_CENTER, key, FontId::proportional(10.0), ink);
        }
    }

    for (i, (key, label)) in KNOBS.into_iter().enumerate() {
        let Some(param) = kinds::kind(BALCONY).param(key) else { continue };
        let x = 8.0 * (SWITCH + SPACE) + 24.0 + (i as f32 + 0.5) * 64.0;
        let center = left + vec2(x, SWITCH + SPACE / 2.0);
        let name = format!("{} {label}", kind.spec.name);
        let look = Look { ink: theme::LIGHT, label };
        let value = rack.value(module, param);
        let (_, new) =
            knob::show(ui, Id::unique(("strip", key)), center, param, value, &name, look);
        touched.knobs.extend(new.map(|value| (key, value)));
    }
    touched
}
