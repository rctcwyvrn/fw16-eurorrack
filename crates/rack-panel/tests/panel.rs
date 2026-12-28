//! The switches, knobs and lights.

use rack_panel::{COLUMNS, Knob, LIGHTS, ROWS, SWITCHES, Switch, light, lights, switch};

#[test]
fn a_switch_tells_each_change_once_and_at_once() {
    let mut switch = Switch::default();
    assert_eq!(switch.read(false), None);
    // it bounces for 4 ms
    let bouncing = [true, false, true, false, true, true, true, true];
    let told: Vec<_> = bouncing.map(|closed| switch.read(closed)).into();
    assert_eq!(told[0], Some(true));
    assert!(told[1..].iter().all(Option::is_none));
    assert_eq!(switch.read(false), Some(false));
}

#[test]
fn a_very_short_press_ends_too() {
    let mut switch = Switch::default();
    assert_eq!(switch.read(true), Some(true));
    let told: Vec<_> = (0..10).filter_map(|_| switch.read(false)).collect();
    assert_eq!(told, [false]);
}

/// Turns a knob to a reading with some noise and returns what it told.
fn turn(knob: &mut Knob, reading: u16) -> Vec<f32> {
    let noise = [0, 6, 2, 8, 1, 5, 7, 3];
    (0..200).filter_map(|n| knob.read((reading + noise[n % 8]).min(4095))).collect()
}

#[test]
fn a_knob_reaches_both_ends_and_is_quiet_at_rest() {
    let mut knob = Knob::default();
    assert_eq!(turn(&mut knob, 0), [0.0]);
    assert_eq!(turn(&mut knob, 4095).last(), Some(&1.0));
    let half = *turn(&mut knob, 2020).last().unwrap();
    assert!((half - 0.5).abs() < 0.01, "{half}");
    assert!(turn(&mut knob, 2020).is_empty());
    assert_eq!(turn(&mut knob, 0).last(), Some(&0.0));
}

#[test]
fn a_knob_tells_its_position_at_the_start() {
    let told = Knob::default().read(2020).unwrap();
    assert!((told - 0.5).abs() < 0.01);
}

#[test]
fn each_switch_has_its_own_light() {
    let dark = lights(&[false; SWITCHES]);
    let mut lit = Vec::new();
    for number in 0..SWITCHES {
        let mut pressed = [false; SWITCHES];
        pressed[number] = true;
        let changed = lights(&pressed);
        let places: Vec<_> = (0..LIGHTS).filter(|place| changed[*place] != dark[*place]).collect();
        assert_eq!(places.len(), 1);
        let (row, column) = light(places[0]);
        assert_eq!(switch(row, column), Some(number));
        lit.push(places[0]);
    }
    // the chain starts at the right end of the top row and comes back in the second
    assert_eq!(lit[..COLUMNS], [5, 4, 3, 2, 1, 0]);
    assert_eq!(lit[COLUMNS..2 * COLUMNS], [6, 7, 8, 9, 10, 11]);
    assert_eq!(switch(ROWS - 1, COLUMNS - 1), None);
}
