//! Playing and changing a patch at the same time.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use rack_graph::{Engine, Patch};
use rack_modules::CATALOG;
use rack_player::{Blocks, Command};
use rackkit_core::prelude::{MidiMessage, Note};
use rtrb::RingBuffer;

thread_local! {
    /// Calls of the allocator by this thread, also to free memory.
    static CALLS: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.set(CALLS.get() + 1);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        CALLS.set(CALLS.get() + 1);
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// A keyboard whose gate is the sound, so that the sound is 0.25 of full scale for each held key.
fn gate() -> Box<Engine> {
    let mut patch = Patch::default();
    let (midi, output) = (patch.add("midi-in"), patch.add("output"));
    patch.connect((midi, "gate"), (output, "left"));
    Box::new(Engine::new(&patch, CATALOG, 48_000.0).unwrap())
}

fn silence() -> Box<Engine> {
    Box::new(Engine::new(&Patch::default(), CATALOG, 48_000.0).unwrap())
}

fn note(on: bool) -> Command {
    let note = Note::new(0, 60);
    Command::Midi(match on {
        true => MidiMessage::NoteOn { note, velocity: 1.0 },
        false => MidiMessage::NoteOff { note, velocity: 0.0 },
    })
}

#[test]
fn the_size_of_the_buffer_does_not_change_the_sound() {
    let play = |sizes: &[usize]| {
        let mut patch = Patch::default();
        let (vco, output) = (patch.add("vco"), patch.add("output"));
        patch.connect((vco, "out"), (output, "left"));
        let engine = Engine::new(&patch, CATALOG, 48_000.0).unwrap();
        let (mut blocks, _retired) = Blocks::new(Box::new(engine), Vec::new());
        let mut sound = Vec::new();
        for frames in sizes {
            let mut out = vec![0.0; frames * 2];
            blocks.fill(&mut out);
            sound.extend(out);
        }
        sound
    };
    let whole = play(&[480]);
    assert!(whole.iter().any(|sample| *sample != 0.0));
    assert_eq!(whole, play(&[1, 31, 32, 33, 100, 283]));
}

#[test]
fn a_held_note_survives_a_new_patch_without_a_click() {
    let (mut send, queue) = RingBuffer::new(8);
    let (mut blocks, mut retired) = Blocks::new(gate(), vec![queue]);
    let mut out = [0.0; 4800];
    send.push(note(true)).ok().unwrap();
    blocks.fill(&mut out);
    let level = out[4798];
    assert!(level > 0.05);

    let next = gate();
    send.push(Command::Swap(next)).ok().unwrap();
    let before = CALLS.get();
    blocks.fill(&mut out);
    assert_eq!(CALLS.get(), before, "the audio thread used the allocator");
    let left: Vec<f32> = out.iter().copied().step_by(2).collect();
    assert_eq!(left.iter().copied().fold(1.0, f32::min), 0.0);
    assert!(left.windows(2).all(|pair| (pair[1] - pair[0]).abs() < level / 100.0));
    assert_eq!(*left.last().unwrap(), level);
    assert!(retired.pop().is_ok());

    // and it ends when the key goes up
    send.push(note(false)).ok().unwrap();
    blocks.fill(&mut out);
    assert_eq!(out[4798], 0.0);
}

#[test]
fn a_command_behind_a_swap_reaches_the_new_patch() {
    let (mut send, queue) = RingBuffer::new(8);
    let (mut blocks, _retired) = Blocks::new(silence(), vec![queue]);
    send.push(Command::Swap(gate())).ok().unwrap();
    send.push(note(true)).ok().unwrap();
    // the output module of the new patch
    send.push(Command::Param { module: 1, key: "volume", value: 0.0 }).ok().unwrap();
    let mut out = [0.0; 19200];
    blocks.fill(&mut out);
    assert!(out.iter().any(|sample| *sample > 0.0));
    assert!(out[19198].abs() < 1e-4);
}
