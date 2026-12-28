use std::collections::HashMap;

use eframe::egui::epaint::CubicBezierShape;
use eframe::egui::{Color32, Painter, Pos2, Stroke, vec2};
use rack_graph::Cable;

use crate::action::{Jack, Side};
use crate::rack::Rack;
use crate::theme;

/// A cable in the hand: one end is plugged in and the other follows the mouse.
#[derive(Debug, Clone, Copy)]
pub struct Loose {
    pub plugged: Jack,
    /// The input that this cable came out of. It keeps sounding until the mouse lets go.
    pub came_from: Option<Jack>,
}

/// How close to a socket the mouse must let go.
const REACH: f32 = 26.0;

impl Loose {
    /// Takes the cable out of an input that has one, and else starts a new cable.
    pub fn pull(rack: &Rack, jack: Jack) -> Self {
        let new = Self { plugged: jack, came_from: None };
        if jack.side == Side::Output {
            return new;
        }
        let Some(cable) = rack.cable_into(jack.module, jack.key) else { return new };
        match output_of(rack, cable) {
            Some(output) => Self { plugged: output, came_from: Some(jack) },
            None => new,
        }
    }

    /// The socket near the mouse that this cable fits into.
    pub fn target(&self, jacks: &HashMap<Jack, Pos2>, pointer: Pos2) -> Option<Jack> {
        let fitting = jacks.iter().filter(|(jack, _)| jack.side != self.plugged.side);
        let (jack, center) =
            fitting.min_by(|(_, a), (_, b)| a.distance(pointer).total_cmp(&b.distance(pointer)))?;
        (center.distance(pointer) < REACH).then_some(*jack)
    }

    /// Changes the patch when the mouse lets go. Returns whether anything changed.
    pub fn drop_on(&self, rack: &mut Rack, target: Option<Jack>) -> bool {
        if target.is_some() && target == self.came_from {
            return false;
        }
        if let Some(input) = self.came_from {
            rack.disconnect((input.module, input.key));
        }
        if let Some(target) = target {
            let (from, to) = match target.side {
                Side::Input => (self.plugged, target),
                Side::Output => (target, self.plugged),
            };
            rack.connect((from.module, from.key), (to.module, to.key));
        }
        self.came_from.is_some() || target.is_some()
    }
}

fn output_of(rack: &Rack, cable: &Cable) -> Option<Jack> {
    let spec = rack.kind_of(cable.from.module)?.spec;
    let key = spec.outputs[spec.output(&cable.from.key)?];
    Some(Jack { module: cable.from.module, side: Side::Output, key })
}

fn input_of(rack: &Rack, cable: &Cable) -> Option<Jack> {
    let spec = rack.kind_of(cable.to.module)?.spec;
    let cv = spec.cv_inputs.iter().map(|cv| cv.key());
    let key = spec.audio_inputs.iter().copied().chain(cv).find(|key| *key == cable.to.key)?;
    Some(Jack { module: cable.to.module, side: Side::Input, key })
}

/// Draws the cables of the patch, and the one in the hand.
pub fn show(
    painter: &Painter,
    rack: &Rack,
    jacks: &HashMap<Jack, Pos2>,
    loose: Option<(Loose, Pos2)>,
) {
    let in_hand = loose.and_then(|(loose, _)| loose.came_from);
    for cable in &rack.patch().cables {
        let (Some(from), Some(to)) = (output_of(rack, cable), input_of(rack, cable)) else {
            continue;
        };
        if let (Some(start), Some(end)) = (jacks.get(&from), jacks.get(&to))
            && in_hand != Some(to)
        {
            draw(painter, *start, *end, color(rack, from));
        }
    }
    let Some((loose, pointer)) = loose else { return };
    let color = color(rack, loose.plugged);
    for (_, center) in jacks.iter().filter(|(jack, _)| jack.side != loose.plugged.side) {
        painter.circle_stroke(*center, 13.0, Stroke::new(1.5, color));
    }
    let target = loose.target(jacks, pointer).and_then(|jack| jacks.get(&jack));
    if let Some(start) = jacks.get(&loose.plugged) {
        draw(painter, *start, target.copied().unwrap_or(pointer), color);
    }
}

fn color(rack: &Rack, jack: Jack) -> Color32 {
    let output = rack.kind_of(jack.module).and_then(|kind| kind.spec.output(jack.key));
    theme::cable(jack.module, output.unwrap_or(0))
}

/// A cable hangs down between its ends, and a longer one hangs lower.
fn draw(painter: &Painter, start: Pos2, end: Pos2, color: Color32) {
    let sag = vec2(0.0, 24.0 + start.distance(end) * 0.22);
    let curve = |offset, stroke| {
        let points = [start, start + sag, end + sag, end].map(|point| point + offset);
        let stroke: Stroke = stroke;
        CubicBezierShape::from_points_stroke(points, false, Color32::TRANSPARENT, stroke)
    };
    painter.add(curve(vec2(0.0, 2.0), Stroke::new(5.0, Color32::from_black_alpha(70))));
    // slightly transparent, so that labels stay readable
    painter.add(curve(vec2(0.0, 0.0), Stroke::new(4.0, color.gamma_multiply(0.88))));
    for end in [start, end] {
        painter.circle(end, 6.5, color, Stroke::new(1.5, theme::BACK));
    }
}
