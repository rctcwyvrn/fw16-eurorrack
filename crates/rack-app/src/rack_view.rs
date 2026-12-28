use std::collections::HashMap;

use eframe::egui::{Align2, FontId, Rect, ScrollArea, Sense, Ui, vec2};

use crate::action::Action;
use crate::cables;
use crate::layout::{CELL, HEIGHT};
use crate::module_view::{self, GAP};
use crate::rack::Rack;
use crate::theme;

/// Draws the rack and returns what the person did. `loose` changes while a cable is in the hand.
/// Also returns whether a cable was plugged in or pulled out.
pub fn show(
    ui: &mut Ui,
    rack: &mut Rack,
    loose: &mut Option<cables::Loose>,
) -> (Vec<Action>, bool) {
    let mut actions = Vec::new();
    let mut changed = false;
    ScrollArea::both().auto_shrink(false).show(ui, |ui| {
        let ends = rack
            .modules()
            .map(|(_, kind, place)| (place.row + 1, place.column + kind.layout.columns));
        let (rows, columns) = ends.fold((0, 0), |(a, b), (c, d)| (a.max(c), b.max(d)));
        // always one free row and a few free columns to move modules to
        let size = vec2(f32::from(columns + 4) * CELL.x, f32::from(rows + 1) * (HEIGHT + GAP));
        let (rect, _) = ui.allocate_exact_size(size.max(ui.available_size()), Sense::hover());
        let origin = rect.min + vec2(8.0, 8.0);
        rails(ui, rect, origin.y);
        if rows == 0 {
            let text = "Add a module to start, or open a patch.";
            let font = FontId::proportional(18.0);
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, font, theme::DIM);
        }

        let mut jacks = HashMap::new();
        for module in rack.modules() {
            module_view::show(ui, origin, rack, module, &mut actions, &mut jacks);
        }
        for action in &actions {
            if let Action::Pull(jack) = action {
                *loose = Some(cables::Loose::pull(rack, *jack));
            }
        }
        let pointer = ui.input(|input| input.pointer.latest_pos());
        cables::show(ui.painter(), rack, &jacks, loose.zip(pointer));
        if !ui.input(|input| input.pointer.any_down())
            && let Some(cable) = loose.take()
        {
            let target = pointer.and_then(|pointer| cable.target(&jacks, pointer));
            changed = cable.drop_on(rack, target);
        }
    });
    (actions, changed)
}

fn rails(ui: &Ui, rect: Rect, top: f32) {
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, theme::BACK);
    let mut y = top;
    while y < rect.bottom() {
        for rail in [y + 4.0, y + HEIGHT - 12.0] {
            let rail = Rect::from_x_y_ranges(rect.x_range(), rail..=rail + 8.0);
            painter.rect_filled(rail, 0.0, theme::RAIL);
        }
        y += HEIGHT + GAP;
    }
}
