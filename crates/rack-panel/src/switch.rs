/// How long the contacts may bounce, in readings. The switch is read once per millisecond.
const BOUNCE: u8 = 5;

/// One switch. It tells a change at once and then ignores the bouncing, so nothing delays a note.
#[derive(Default)]
pub struct Switch {
    on: bool,
    wait: u8,
}

impl Switch {
    /// Takes a reading. Returns the new state if it has changed.
    pub fn read(&mut self, closed: bool) -> Option<bool> {
        if self.wait > 0 {
            self.wait -= 1;
            return None;
        }
        if closed == self.on {
            return None;
        }
        self.on = closed;
        self.wait = BOUNCE;
        Some(closed)
    }
}
