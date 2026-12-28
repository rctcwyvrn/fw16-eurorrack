use std::f32::consts::PI;

use eframe::egui::{
    Align2, CursorIcon, FontId, Id, Pos2, Rect, Response, Role, Sense, Shape, Stroke, StrokeKind,
    Ui, Vec2, WidgetInfo, vec2,
};
use rack_graph::{position_to_value, value_to_position};
use rackkit_core::prelude::Param;

use crate::{text, theme};

/// Drag this far for the whole range. With Shift, it is ten times as far.
const TRAVEL: f32 = 180.0;
const RADIUS: f32 = 15.0;
/// From straight up to each end.
const SWEEP: f32 = 0.75 * PI;

/// The colors around a knob, which sits on a light panel or on the dark strip.
#[derive(Clone, Copy)]
pub struct Look {
    pub ink: eframe::egui::Color32,
    pub label: &'static str,
}

/// Draws a knob, or a button for a switch, and returns its new value when it changes.
///
/// `name` is for screen readers. The label shows the value while the mouse is on the knob.
pub fn show(
    ui: &Ui,
    id: Id,
    center: Pos2,
    param: &Param,
    value: f32,
    name: &str,
    look: Look,
) -> (Response, Option<f32>) {
    let area = Rect::from_center_size(center, vec2(60.0, 56.0));
    let is_switch = matches!(param, Param::Bool(_));
    let sense = if is_switch { Sense::click() } else { Sense::click_and_drag() };
    let response = ui.interact(area, id, sense).on_hover_cursor(match is_switch {
        true => CursorIcon::PointingHand,
        false => CursorIcon::ResizeVertical,
    });

    let new = if is_switch {
        response.clicked().then_some(1.0 - value)
    } else if response.double_clicked() {
        Some(param.display())
    } else {
        drag(ui, &response, param, value)
    };
    let new = new.filter(|new| *new != value);
    let value = new.unwrap_or(value);
    let kind = if is_switch { Role::CheckBox } else { Role::Slider };
    response.widget_info(|| match is_switch {
        true => WidgetInfo::selected(kind, true, value >= 0.5, name),
        false => WidgetInfo::slider(true, f64::from(value), name),
    });

    let middle = center - vec2(0.0, 8.0);
    if is_switch {
        draw_switch(ui, middle, value >= 0.5);
    } else {
        draw_knob(ui, middle, value_to_position(param, value), param);
    }
    let active = response.hovered() || response.dragged();
    // a choice always shows what is chosen
    let shows_value = active || matches!(param, Param::Enum(_));
    let label = if shows_value { text::value(param, value) } else { look.label.into() };
    let below = center + vec2(0.0, 21.0);
    ui.painter().text(below, Align2::CENTER_CENTER, label, FontId::proportional(10.5), look.ink);
    (response, new)
}

/// The position moves without steps and lives here during the drag, so that a slow drag also gets
/// a choice to its next step.
fn drag(ui: &Ui, response: &Response, param: &Param, value: f32) -> Option<f32> {
    if response.drag_started() {
        let start = value_to_position(param, value);
        ui.data_mut(|data| data.insert_temp(response.id, start));
    }
    if !response.dragged() {
        return None;
    }
    let fine = if ui.input(|input| input.modifiers.shift) { 0.1 } else { 1.0 };
    let before: f32 = ui.data(|data| data.get_temp(response.id))?;
    let position = (before - response.drag_delta().y / TRAVEL * fine).clamp(0.0, 1.0);
    ui.data_mut(|data| data.insert_temp(response.id, position));
    Some(position_to_value(param, position))
}

fn direction(position: f32) -> Vec2 {
    Vec2::angled(-PI / 2.0 + (position * 2.0 - 1.0) * SWEEP)
}

fn draw_knob(ui: &Ui, center: Pos2, position: f32, param: &Param) {
    let arc = |from: f32, to: f32, color| {
        let points = (0..=32)
            .map(|i| center + direction(from + (to - from) * i as f32 / 32.0) * (RADIUS + 3.5));
        Shape::line(points.collect(), Stroke::new(2.5, color))
    };
    // a knob with two directions fills from its middle
    let middle = if param.min() < 0.0 { value_to_position(param, 0.0) } else { 0.0 };
    let painter = ui.painter();
    painter.add(arc(0.0, 1.0, theme::TRACK));
    painter.add(arc(middle, position, theme::ACCENT));
    painter.circle_filled(center, RADIUS, theme::KNOB);
    let tip = direction(position);
    painter.line_segment(
        [center + tip * 5.0, center + tip * (RADIUS - 2.0)],
        Stroke::new(2.5, theme::POINTER),
    );
}

fn draw_switch(ui: &Ui, center: Pos2, on: bool) {
    let rect = Rect::from_center_size(center, vec2(26.0, 20.0));
    let fill = if on { theme::ACCENT } else { theme::KNOB };
    let edge = Stroke::new(1.0, theme::PANEL_EDGE);
    ui.painter().rect(rect, 4.0, fill, edge, StrokeKind::Outside);
}
