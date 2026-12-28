use crate::SWITCHES;
use crate::grid::{COLUMNS, ROWS, light, switch};

pub const LIGHTS: usize = ROWS * COLUMNS;

/// Green, red and blue, in the order in which the lights take them. Far below their full 255:
/// they are bright, and 18 of them would need an ampere.
const PRESSED: [u8; 3] = [24, 60, 0];
/// Shows where the switches are in the dark, and that the card has power.
const IDLE: [u8; 3] = [0, 1, 2];
const SPARE: [u8; 3] = [0; 3];

/// The colours of all lights, in the order of their chain.
pub fn lights(pressed: &[bool; SWITCHES]) -> [[u8; 3]; LIGHTS] {
    core::array::from_fn(|number| {
        let (row, column) = light(number);
        match switch(row, column) {
            Some(switch) if pressed[switch] => PRESSED,
            Some(_) => IDLE,
            None => SPARE,
        }
    })
}
