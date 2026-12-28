use embassy_time::{Duration, Ticker};
use esp_hal::delay::Delay;
use esp_hal::gpio::{Input, Output};
use rack_panel::{COLUMNS, Event, ROWS, SWITCHES, Switch, switch};

use crate::EVENTS;

/// Until a column has followed its row, in microseconds.
const SETTLE: u32 = 5;

/// Reads the key grid once per millisecond. The current flows from a row through the key and its
/// diode into a column.
#[embassy_executor::task]
pub async fn read(mut rows: [Output<'static>; ROWS], columns: [Input<'static>; COLUMNS]) {
    let mut switches: [Switch; SWITCHES] = Default::default();
    let delay = Delay::new();
    let mut ticker = Ticker::every(Duration::from_millis(1));
    loop {
        ticker.next().await;
        for (row, pin) in rows.iter_mut().enumerate() {
            pin.set_high();
            delay.delay_micros(SETTLE);
            let closed = columns.each_ref().map(|column| column.is_high());
            pin.set_low();
            // or the next row would see this one
            delay.delay_micros(SETTLE);
            for (column, closed) in closed.into_iter().enumerate() {
                let Some(number) = switch(row, column) else { continue };
                if let Some(on) = switches[number].read(closed) {
                    EVENTS.send(Event::Switch { number: number as u8, on }).await;
                }
            }
        }
    }
}
