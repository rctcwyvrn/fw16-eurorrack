use eframe::egui::{Color32, Context, Theme, Visuals};

pub const BACK: Color32 = Color32::from_rgb(24, 25, 29);
pub const RAIL: Color32 = Color32::from_rgb(52, 54, 61);
pub const PANEL: Color32 = Color32::from_rgb(222, 219, 210);
pub const PANEL_EDGE: Color32 = Color32::from_rgb(158, 154, 143);
pub const INK: Color32 = Color32::from_rgb(38, 38, 42);
pub const KNOB: Color32 = Color32::from_rgb(48, 49, 55);
pub const POINTER: Color32 = Color32::from_rgb(245, 243, 236);
pub const TRACK: Color32 = Color32::from_rgb(178, 174, 162);
pub const ACCENT: Color32 = Color32::from_rgb(214, 84, 38);
/// The plate behind outputs, so that the two sides differ in more than their place.
pub const OUTPUT: Color32 = Color32::from_rgb(70, 72, 81);
pub const STRIP: Color32 = Color32::from_rgb(33, 34, 39);
pub const SWITCH: Color32 = Color32::from_rgb(62, 64, 72);
pub const LIGHT: Color32 = Color32::from_rgb(230, 230, 233);
pub const DIM: Color32 = Color32::from_rgb(150, 152, 160);

/// Colors of cables.
const CABLES: [Color32; 6] = [
    Color32::from_rgb(221, 85, 70),
    Color32::from_rgb(64, 145, 214),
    Color32::from_rgb(236, 176, 52),
    Color32::from_rgb(78, 171, 107),
    Color32::from_rgb(164, 105, 201),
    Color32::from_rgb(232, 128, 164),
];

/// All cables from one output have one color, which makes a signal easy to follow.
pub fn cable(module: u16, output: usize) -> Color32 {
    CABLES[(usize::from(module) + output) % CABLES.len()]
}

pub fn apply(context: &Context) {
    context.set_theme(Theme::Dark);
    context.set_visuals_of(Theme::Dark, Visuals { panel_fill: STRIP, ..Visuals::dark() });
}
