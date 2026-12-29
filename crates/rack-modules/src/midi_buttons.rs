use rack_graph::RackModule;
use rackkit_core::prelude::*;

use crate::gate_out::gate;

const BUTTONS: usize = 8;

#[derive(Params)]
pub struct MidiButtonsParams {
    /// 0 listens to all channels
    #[param(key = "channel", name = "Channel", default = 0, min = 0, max = 16)]
    pub channel: ParamI32,
    /// The MIDI controller of button 1. The other buttons are the controllers above it
    #[param(key = "first", name = "First CC", default = 32, min = 0, max = 120)]
    pub first: ParamI32,
}

/// Eight buttons that send MIDI controllers instead of notes, with a gate each. A Korg nanoKONTROL
/// has rows of such buttons; one module plays one row.
///
/// The gate is high while the controller is in the upper half of its range, as for a pedal. So a
/// knob works too, and a button that the device itself turns into a switch.
#[derive(Init)]
pub struct MidiButtons {
    held: [bool; BUTTONS],
    /// The buttons pressed since the last block. One that is already up again still counts.
    hit: [bool; BUTTONS],
    /// Which gates were high at the end of the last block.
    before: [bool; BUTTONS],
}

impl Processor for MidiButtons {
    type Params = MidiButtonsParams;
    const NAME: &'static str = "MIDI Buttons";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, BUTTONS as u8);
    const MIDI_PORTS: MidiPorts = MidiPorts::INPUT;

    fn process_event(&mut self, event: &Event, params: &MidiButtonsParams) {
        let EventKind::Midi(message) = event.kind else { return };
        let MidiMessage::ControlChange { channel, controller, value } = message else { return };
        let wanted = params.channel.get();
        if wanted != 0 && wanted != i32::from(channel) + 1 {
            return;
        }
        let button = usize::try_from(i32::from(controller) - params.first.get());
        let Some(button) = button.ok().filter(|button| *button < BUTTONS) else { return };
        let down = value >= 0.5;
        // a knob sends many values in a row, and only the first high one is a press
        self.hit[button] |= down && !self.held[button];
        self.held[button] = down;
    }

    fn process_audio(&mut self, block: &mut AudioBlock, _params: &MidiButtonsParams) {
        for button in 0..BUTTONS {
            let high = self.held[button] || self.hit[button];
            gate(block, button, high, self.hit[button] && self.before[button]);
            self.before[button] = high;
        }
        self.hit = [false; BUTTONS];
    }
}

impl RackModule for MidiButtons {
    const KEY: &'static str = "midi-buttons";
    const OUTPUTS: &'static [&'static str] =
        &["button1", "button2", "button3", "button4", "button5", "button6", "button7", "button8"];
}
