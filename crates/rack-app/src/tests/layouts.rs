//! Every module has a panel that can be used.

use crate::kinds;
use crate::layout::{BALCONY, CELL, HEIGHT, TITLE};

#[test]
fn the_controls_fit_and_do_not_overlap() {
    for kind in kinds::all() {
        let (name, layout) = (kind.spec.name, &kind.layout);
        if kind.spec.key != BALCONY {
            assert_eq!(layout.params.len(), kind.params.len(), "{name}");
        }
        let inputs = kind.spec.audio_inputs.len() + kind.spec.cv_inputs.len();
        assert_eq!(layout.inputs.len(), inputs, "{name}");
        assert_eq!(layout.outputs.len(), kind.spec.outputs.len(), "{name}");
        let all: Vec<_> =
            [&layout.params, &layout.inputs, &layout.outputs].into_iter().flatten().collect();
        for (i, control) in all.iter().enumerate() {
            let half = CELL / 2.0;
            assert!(control.x >= half.x && control.x + half.x <= layout.size().x, "{name}");
            assert!(control.y - half.y >= TITLE && control.y + half.y <= HEIGHT, "{name}");
            for other in &all[..i] {
                let distance = **control - **other;
                assert!(distance.x.abs() >= CELL.x || distance.y.abs() >= CELL.y, "{name}");
            }
        }
    }
}

#[test]
fn a_sequencer_shows_its_steps_above_each_other() {
    let kind = kinds::kind("sequencer");
    let at = |key: &str| {
        let index = kind.params.iter().position(|param| param.key() == key).unwrap();
        kind.layout.params[index]
    };
    for step in 1..=8 {
        assert_eq!(at(&format!("step{step}")).x, at(&format!("on{step}")).x);
        assert_eq!(at(&format!("step{step}")).y, at("step1").y);
    }
}
