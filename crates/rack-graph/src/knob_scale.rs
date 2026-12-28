use rackkit_core::prelude::Param;

/// The value of a knob at a position from 0 to 1. A frequency knob is logarithmic, and a choice
/// has steps.
pub fn position_to_value(param: &Param, position: f32) -> f32 {
    let position = position.clamp(0.0, 1.0);
    match param {
        Param::F32(knob) => knob.scale().position_to_value(position),
        _ => param.min() + (position * (param.max() - param.min()) + 0.5) as u32 as f32,
    }
}

/// The position from 0 to 1 of a knob with this value.
pub fn value_to_position(param: &Param, value: f32) -> f32 {
    match param {
        Param::F32(knob) => knob.scale().value_to_position(value),
        _ => ((value - param.min()) / (param.max() - param.min())).clamp(0.0, 1.0),
    }
}
