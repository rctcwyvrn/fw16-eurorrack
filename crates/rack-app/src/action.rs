use rack_graph::Place;

/// Which side of a module a socket is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    Input,
    Output,
}

/// A socket on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Jack {
    pub module: u16,
    pub side: Side,
    pub key: &'static str,
}

/// What the person did to the rack in this frame. The views only collect these, and the app
/// carries them out afterwards, so that no view changes the patch while it is drawn.
pub enum Action {
    Turn {
        module: u16,
        key: &'static str,
        value: f32,
    },
    Move {
        module: u16,
        place: Place,
    },
    Remove {
        module: u16,
    },
    /// Pull a cable out of a socket.
    Pull(Jack),
    /// Turn this knob with the next MIDI knob that moves.
    Learn {
        module: u16,
        key: &'static str,
    },
    Forget {
        module: u16,
        key: &'static str,
    },
}
