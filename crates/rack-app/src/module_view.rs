use std::collections::HashMap;

use eframe::egui::{
    Align2, CursorIcon, FontId, Id, Pos2, Rect, Role, Sense, Stroke, StrokeKind, Ui, Vec2,
    WidgetInfo, pos2, vec2,
};
use rack_graph::{ModuleEntry, Place};

use crate::action::{Action, Jack, Side};
use crate::kinds::Kind;
use crate::knob::{self, Look};
use crate::layout::{CELL, HEIGHT, TITLE};
use crate::rack::Rack;
use crate::{text, theme};

/// The space between two rows of modules.
pub const GAP: f32 = 12.0;
const SOCKET: f32 = 9.5;

/// The top left corner of a place in the rack.
pub fn corner(origin: Pos2, place: Place) -> Pos2 {
    origin + vec2(f32::from(place.column) * CELL.x, f32::from(place.row) * (HEIGHT + GAP))
}

/// Draws one module. It collects what the person does in `actions` and where its sockets are in
/// `jacks`.
pub fn show(
    ui: &Ui,
    origin: Pos2,
    rack: &Rack,
    (module, kind, place): (&ModuleEntry, &'static Kind, Place),
    actions: &mut Vec<Action>,
    jacks: &mut HashMap<Jack, Pos2>,
) {
    let rect =
        Rect::from_min_size(corner(origin, place), kind.layout.size()).shrink2(vec2(1.0, 0.0));
    let painter = ui.painter();
    let edge = Stroke::new(1.0, theme::PANEL_EDGE);
    painter.rect(rect, 3.0, theme::PANEL, edge, StrokeKind::Inside);
    title(ui, origin, rect, module, kind, actions);

    let corner = corner(origin, place).to_vec2();
    let id = |key: &str| Id::unique(("control", module.id, key));
    for (param, center) in kind.params.iter().zip(&kind.layout.params) {
        let name = format!("{} {} {}", kind.spec.name, module.id, param.name());
        let look = Look { ink: theme::INK, label: param.name() };
        let value = rack.value(module, param);
        let center = *center + corner;
        let (response, new) = knob::show(ui, id(param.key()), center, param, value, &name, look);
        let (module, key) = (module.id, param.key());
        if let Some(value) = new {
            actions.push(Action::Turn { module, key, value });
        }
        let controller = rack.controller_of(module, key);
        if controller.is_some() {
            ui.painter().circle_filled(center + vec2(24.0, -22.0), 2.5, theme::ACCENT);
        }
        response.context_menu(|ui| {
            if ui.button("Follow a MIDI knob").clicked() {
                actions.push(Action::Learn { module, key });
            }
            if let Some(controller) = controller
                && ui.button(format!("Stop following MIDI knob {controller}")).clicked()
            {
                actions.push(Action::Forget { module, key });
            }
        });
    }

    let cv = kind.spec.cv_inputs.iter().map(|cv| cv.key());
    let inputs = kind.spec.audio_inputs.iter().copied().chain(cv).zip(&kind.layout.inputs);
    let outputs = kind.spec.outputs.iter().copied().zip(&kind.layout.outputs);
    let inputs = inputs.map(|(key, center)| (Side::Input, key, center));
    let outputs = outputs.map(|(key, center)| (Side::Output, key, center));
    for (side, key, center) in inputs.chain(outputs) {
        let jack = Jack { module: module.id, side, key };
        socket(ui, kind, jack, *center + corner, actions);
        jacks.insert(jack, socket_center(*center + corner));
    }
}

fn socket_center(cell: Pos2) -> Pos2 {
    cell + vec2(0.0, 8.0)
}

fn title(
    ui: &Ui,
    origin: Pos2,
    rect: Rect,
    module: &ModuleEntry,
    kind: &Kind,
    actions: &mut Vec<Action>,
) {
    let bar = Rect::from_min_size(rect.min, vec2(rect.width(), TITLE));
    let id = Id::unique(("title", module.id));
    let response = ui.interact(bar, id, Sense::click_and_drag()).on_hover_cursor(CursorIcon::Grab);
    let name = format!("{} {} title", kind.spec.name, module.id);
    response.widget_info(|| WidgetInfo::labeled(Role::TitleBar, true, &name));
    let font = FontId::proportional(13.0);
    ui.painter().text(bar.center(), Align2::CENTER_CENTER, kind.spec.name, font, theme::INK);

    if response.drag_started()
        && let Some(pointer) = ui.input(|input| input.pointer.press_origin())
    {
        ui.data_mut(|data| data.insert_temp(id, pointer - rect.min));
    }
    if response.dragged()
        && let Some(pointer) = response.interact_pointer_pos()
        && let Some(grip) = ui.data(|data| data.get_temp::<Vec2>(id))
    {
        let target = pointer - grip - origin;
        let whole = |distance: f32| distance.round().clamp(0.0, 1000.0) as u16;
        let place =
            Place { row: whole(target.y / (HEIGHT + GAP)), column: whole(target.x / CELL.x) };
        actions.push(Action::Move { module: module.id, place });
    }
    response.context_menu(|ui| {
        if ui.button("Remove").clicked() {
            actions.push(Action::Remove { module: module.id });
        }
    });
}

fn socket(ui: &Ui, kind: &Kind, jack: Jack, cell: Pos2, actions: &mut Vec<Action>) {
    let id = Id::unique(("jack", jack));
    let area = Rect::from_center_size(cell, vec2(56.0, 50.0));
    let response = ui.interact(area, id, Sense::drag()).on_hover_cursor(CursorIcon::Grab);
    let side = if jack.side == Side::Input { "input" } else { "output" };
    let label = text::socket(jack.key);
    let name = format!("{} {} {label} {side}", kind.spec.name, jack.module);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
    if response.drag_started() {
        actions.push(Action::Pull(jack));
    }

    let painter = ui.painter();
    let ink = match jack.side {
        Side::Input => theme::INK,
        Side::Output => {
            painter.rect_filled(Rect::from_center_size(cell, vec2(58.0, 48.0)), 4.0, theme::OUTPUT);
            theme::LIGHT
        }
    };
    let center = socket_center(cell);
    painter.circle(center, SOCKET, theme::BACK, Stroke::new(2.5, theme::TRACK));
    // above, because cables hang down
    let above = pos2(cell.x, cell.y - 14.0);
    painter.text(above, Align2::CENTER_CENTER, label, FontId::proportional(10.5), ink);
}
