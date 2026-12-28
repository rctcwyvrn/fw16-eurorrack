use rack_graph::Place;

/// A row fills with new modules up to this column.
const ROW: u16 = 19;

/// The part of a row that a module takes.
#[derive(Debug, Clone, Copy)]
pub struct Taken {
    pub place: Place,
    pub columns: u16,
}

fn is_free(taken: &[Taken], place: Place, columns: u16) -> bool {
    taken.iter().all(|other| {
        other.place.row != place.row
            || place.column + columns <= other.place.column
            || other.place.column + other.columns <= place.column
    })
}

/// The free place in the row of `wanted` that is closest to it.
pub fn nearest_free(taken: &[Taken], wanted: Place, columns: u16) -> Place {
    (0..)
        .flat_map(|distance| {
            [wanted.column.checked_sub(distance), wanted.column.checked_add(distance)]
        })
        .flatten()
        .map(|column| Place { row: wanted.row, column })
        .find(|place| is_free(taken, *place, columns))
        .expect("a row has no end")
}

/// The place for a new module: the first gap that is wide enough.
pub fn first_free(taken: &[Taken], columns: u16) -> Place {
    (0..)
        .flat_map(|row| (0..=ROW.saturating_sub(columns)).map(move |column| Place { row, column }))
        .find(|place| is_free(taken, *place, columns))
        .expect("there is always another row")
}
