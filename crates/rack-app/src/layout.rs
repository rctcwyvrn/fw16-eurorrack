use eframe::egui::{Pos2, Vec2, pos2, vec2};
use rack_graph::ModuleSpec;
use rackkit_core::prelude::{CvInfo, Param};

/// The space of one knob or socket. Its width is one column of the rack.
pub const CELL: Vec2 = vec2(64.0, 60.0);
pub const TITLE: f32 = 26.0;
const ROWS: usize = 5;
/// The height of every panel.
pub const HEIGHT: f32 = TITLE + ROWS as f32 * CELL.y + 6.0;

/// This many controls with the same name and a number, such as the steps of a sequencer, start on
/// a line of their own.
const SERIES: usize = 8;

/// The kind whose knobs and switches are in the strip below the rack and not on its panel.
pub const BALCONY: &str = "balcony";

/// The centers of the controls on a front panel, from its top left corner. Knobs start at the top
/// and sockets end at the bottom, inputs above outputs.
pub struct Layout {
    pub columns: u16,
    pub params: Vec<Pos2>,
    pub inputs: Vec<Pos2>,
    pub outputs: Vec<Pos2>,
}

impl Layout {
    pub fn new(spec: &ModuleSpec, params: &[Param]) -> Self {
        let params: Vec<&str> = match spec.key {
            BALCONY => Vec::new(),
            _ => params.iter().map(Param::key).collect(),
        };
        let cv = spec.cv_inputs.iter().map(CvInfo::key);
        let inputs: Vec<&str> = spec.audio_inputs.iter().copied().chain(cv).collect();
        let groups = [params.as_slice(), &inputs, spec.outputs];

        let has_series = groups.iter().any(|keys| keys.iter().any(|key| series(keys, key)));
        let least = match spec.name.len() {
            _ if has_series => SERIES,
            0..=8 => 1,
            _ => 2,
        };
        let columns = (least..=16)
            .find(|columns| {
                groups.iter().map(|keys| lines(keys, *columns).len()).sum::<usize>() <= ROWS
            })
            .unwrap_or_else(|| panic!("{} has too many controls for a panel", spec.name));

        let [params, inputs, outputs] = groups.map(|keys| lines(keys, columns));
        let outputs_top = ROWS - outputs.len();
        let inputs_top = outputs_top - inputs.len();
        Self {
            columns: columns as u16,
            params: centers(&params, columns, 0),
            inputs: centers(&inputs, columns, inputs_top),
            outputs: centers(&outputs, columns, outputs_top),
        }
    }

    pub fn size(&self) -> Vec2 {
        vec2(f32::from(self.columns) * CELL.x, HEIGHT)
    }
}

fn stem(key: &str) -> &str {
    key.trim_end_matches(|letter: char| letter.is_ascii_digit())
}

fn series(keys: &[&str], key: &str) -> bool {
    keys.iter().filter(|other| stem(other) == stem(key)).count() >= SERIES
}

/// How many controls are on each line.
fn lines(keys: &[&str], columns: usize) -> Vec<usize> {
    let mut lines: Vec<usize> = Vec::new();
    for (i, key) in keys.iter().enumerate() {
        let starts_series = i > 0 && series(keys, key) && stem(keys[i - 1]) != stem(key);
        match lines.last_mut() {
            Some(line) if *line < columns && !starts_series => *line += 1,
            _ => lines.push(1),
        }
    }
    lines
}

fn centers(lines: &[usize], columns: usize, top: usize) -> Vec<Pos2> {
    let mut centers = Vec::new();
    for (line, count) in lines.iter().enumerate() {
        let left = (columns - count) as f32 / 2.0;
        for i in 0..*count {
            let x = (left + i as f32 + 0.5) * CELL.x;
            centers.push(pos2(x, TITLE + ((top + line) as f32 + 0.5) * CELL.y));
        }
    }
    centers
}
