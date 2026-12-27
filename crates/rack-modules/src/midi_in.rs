use rack_graph::{RackModule, UNIT_VOLTS, VOICES, Voicing};
use rackkit_core::prelude::*;
use rackkit_dsp::voice::{self, Voices};

use crate::midi_voice::MidiVoice;

const OUTPUTS: usize = 6;

#[derive(Params)]
pub struct MidiInParams {
    /// 0 plays all channels
    #[param(key = "channel", name = "Channel", default = 0, min = 0, max = 16)]
    pub channel: ParamI32,
    /// How far the wheel bends `pitch`. With 0, only the output `bend` moves.
    #[param(
        key = "bend_range",
        name = "Bend range",
        default = 2.0,
        min = 0.0,
        max = 24.0,
        unit = "st"
    )]
    pub bend_range: ParamF32,
}

/// A MIDI keyboard as control voltages, with four voices.
///
/// `pitch`, `gate` and `velocity` are different for each voice. `bend`, `mod` and `sustain` are the
/// same for all. A fifth note takes the voice of the oldest one. The sustain pedal already holds
/// the gates; its output is for other uses.
#[derive(Init)]
pub struct MidiIn {
    #[init(in_place)]
    voices: Voices<MidiVoice, VOICES>,
}

impl Processor for MidiIn {
    type Params = MidiInParams;
    const NAME: &'static str = "MIDI In";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, (OUTPUTS * VOICES) as u8);
    const MIDI_PORTS: MidiPorts = MidiPorts::INPUT;

    fn process_event(&mut self, event: &Event, params: &MidiInParams) {
        let EventKind::Midi(message) = event.kind else { return };
        let listens = |channel: u8| {
            let wanted = params.channel.get();
            wanted == 0 || wanted == i32::from(channel) + 1
        };
        match message {
            MidiMessage::NoteOn { note, velocity } if listens(note.channel) => {
                self.voices.note_on(to_voice(note), velocity);
            }
            MidiMessage::NoteOff { note, .. } if listens(note.channel) => {
                self.voices.note_off(to_voice(note));
            }
            MidiMessage::PitchBend { channel, value } if listens(channel) => {
                self.voices.pitch_bend(value);
            }
            MidiMessage::ControlChange { channel, controller, value } if listens(channel) => {
                self.voices.control_change(controller, value);
            }
            _ => {}
        }
    }

    fn process_audio(&mut self, block: &mut AudioBlock, params: &MidiInParams) {
        self.voices.start_sub_block(block.len());
        let (bend, wheel) = (*self.voices.controls().bend(), *self.voices.controls().wheel());
        let sustain = if self.voices.sustain() { UNIT_VOLTS } else { 0.0 };
        let range = params.bend_range.unsmoothed() / 12.0;
        for (number, voice) in self.voices.iter_mut().enumerate() {
            for i in 0..block.len() {
                let gate = if voice.next_gate() { UNIT_VOLTS } else { 0.0 };
                let values = [
                    voice.pitch + bend.at(i) * range,
                    gate,
                    voice.velocity * UNIT_VOLTS,
                    bend.at(i) * UNIT_VOLTS,
                    wheel.at(i) * UNIT_VOLTS,
                    sustain,
                ];
                for (output, value) in values.into_iter().enumerate() {
                    if let Some(channel) = block.output(output * VOICES + number) {
                        channel[i] = value;
                    }
                }
            }
        }
    }
}

/// RackKit's core and its DSP crate have a note type each.
fn to_voice(note: Note) -> voice::Note {
    voice::Note { key: note.key, channel: note.channel, id: note.id }
}

impl RackModule for MidiIn {
    const KEY: &'static str = "midi-in";
    const OUTPUTS: &'static [&'static str] =
        &["pitch", "gate", "velocity", "bend", "mod", "sustain"];
    const VOICING: Voicing = Voicing::Spread(VOICES);
}
