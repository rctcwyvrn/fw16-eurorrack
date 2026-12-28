use rack_graph::{RackModule, UNIT_VOLTS};
use rackkit_core::prelude::*;

const PADS: usize = 16;
const PITCH: usize = PADS;
const GATE: usize = PADS + 1;
const VELOCITY: usize = PADS + 2;

#[derive(Params)]
pub struct MidiPadsParams {
    /// 0 plays all channels
    #[param(key = "channel", name = "Channel", default = 0, min = 0, max = 16)]
    pub channel: ParamI32,
    /// The MIDI note of pad 1. The other pads are the notes above it
    #[param(key = "first", name = "First note", default = 36, min = 0, max = 112)]
    pub first: ParamI32,
}

/// 16 MIDI notes with a gate each, for drum pads or a part of a keyboard.
///
/// `pitch`, `gate` and `velocity` follow the last pad. So the pads are also a small keyboard: pad 1
/// is C4, each next one is a semitone higher.
#[derive(Init)]
pub struct MidiPads {
    held: [bool; PADS],
    /// The pads hit since the last block. A pad that is already up again still counts.
    hit: [bool; PADS],
    /// Which gates were high at the end of the last block.
    before: [bool; PADS],
    playing: Option<usize>,
    gate_before: bool,
    /// The last note, which keeps its pitch while it fades out.
    volts: f32,
    velocity: f32,
}

impl Processor for MidiPads {
    type Params = MidiPadsParams;
    const NAME: &'static str = "MIDI Pads";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, VELOCITY as u8 + 1);
    const MIDI_PORTS: MidiPorts = MidiPorts::INPUT;

    fn process_event(&mut self, event: &Event, params: &MidiPadsParams) {
        let EventKind::Midi(message) = event.kind else { return };
        let pad = |note: Note| {
            let wanted = params.channel.get();
            let listens = wanted == 0 || wanted == i32::from(note.channel) + 1;
            let pad = usize::try_from(i32::from(note.key) - params.first.get()).ok()?;
            (listens && pad < PADS).then_some(pad)
        };
        match message {
            MidiMessage::NoteOn { note, velocity } => {
                let Some(pad) = pad(note) else { return };
                self.held[pad] = true;
                self.hit[pad] = true;
                self.playing = Some(pad);
                self.volts = pad as f32 / 12.0;
                self.velocity = velocity;
            }
            MidiMessage::NoteOff { note, .. } => {
                if let Some(pad) = pad(note) {
                    self.held[pad] = false;
                }
            }
            _ => {}
        }
    }

    fn process_audio(&mut self, block: &mut AudioBlock, _params: &MidiPadsParams) {
        for pad in 0..PADS {
            let high = self.held[pad] || self.hit[pad];
            gate(block, pad, high, self.hit[pad] && self.before[pad]);
            self.before[pad] = high;
        }
        let hit = self.hit.contains(&true);
        if !hit && !self.playing.is_some_and(|pad| self.held[pad]) {
            // the last pad went up: back to one that is still down
            self.playing = self.held.iter().rposition(|held| *held);
            if let Some(pad) = self.playing {
                self.volts = pad as f32 / 12.0;
            }
        }
        let high = self.playing.is_some();
        gate(block, GATE, high, hit && self.gate_before);
        self.gate_before = high;
        self.hit = [false; PADS];
        fill(block, PITCH, self.volts);
        fill(block, VELOCITY, self.velocity * UNIT_VOLTS);
    }
}

/// With `again`, the gate drops for one sample first, so that an envelope starts again.
fn gate(block: &mut AudioBlock, output: usize, high: bool, again: bool) {
    fill(block, output, if high { UNIT_VOLTS } else { 0.0 });
    if again && let Some(first) = block.output(output).and_then(|gate| gate.first_mut()) {
        *first = 0.0;
    }
}

fn fill(block: &mut AudioBlock, output: usize, volts: f32) {
    if let Some(output) = block.output(output) {
        output.fill(volts);
    }
}

impl RackModule for MidiPads {
    const KEY: &'static str = "midi-pads";
    const OUTPUTS: &'static [&'static str] = &[
        "pad1", "pad2", "pad3", "pad4", "pad5", "pad6", "pad7", "pad8", "pad9", "pad10", "pad11",
        "pad12", "pad13", "pad14", "pad15", "pad16", "pitch", "gate", "velocity",
    ];
}
