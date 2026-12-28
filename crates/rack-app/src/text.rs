use rackkit_core::prelude::{Param, ScaleType};

/// The text of a value, for example `1.2 kHz` or `Saw`.
pub fn value(param: &Param, value: f32) -> String {
    match param {
        Param::Bool(_) => if value >= 0.5 { "On" } else { "Off" }.into(),
        Param::Enum(choice) => choice.variants().get(value as usize).copied().unwrap_or("?").into(),
        Param::I32(_) => format!("{value:.0}"),
        Param::F32(knob) => match knob.scale() {
            ScaleType::Lin(scale) => number(value, scale.decimals, scale.unit),
            ScaleType::Log(scale) => number(value, scale.decimals, scale.unit),
            ScaleType::None => number(value, 2, ""),
        },
    }
}

fn number(value: f32, decimals: usize, unit: &str) -> String {
    // the panel is narrow: three digits are enough
    let decimals = match value.abs() {
        100.0.. => 0,
        10.0.. => decimals.min(1),
        _ => decimals,
    };
    match unit {
        "Hz" if value >= 1000.0 => format!("{:.1} kHz", value / 1000.0),
        "" => format!("{value:.decimals$}"),
        _ => format!("{value:.decimals$} {unit}"),
    }
}

/// The name of a socket on the panel: `rate_cv` is `rate cv`.
pub fn socket(key: &str) -> String {
    key.replace('_', " ")
}
