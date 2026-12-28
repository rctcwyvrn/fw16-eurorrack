use crate::SWITCHES;

/// The key grid on the desk: the top three rows of Adafruit 5157, seen from above. Its last two
/// keys are spare.
pub const ROWS: usize = 3;
pub const COLUMNS: usize = 6;

/// The switch at a place in the grid, counted from 0 in reading order. `None` for a spare key.
pub fn switch(row: usize, column: usize) -> Option<usize> {
    let number = row * COLUMNS + column;
    (number < SWITCHES).then_some(number)
}

/// The row and column of a light, counted along the chain. It starts at the right end of the top
/// row and runs back and forth, according to Adafruit's board file.
pub fn light(number: usize) -> (usize, usize) {
    let (row, along) = (number / COLUMNS, number % COLUMNS);
    (row, if row % 2 == 0 { COLUMNS - 1 - along } else { along })
}
