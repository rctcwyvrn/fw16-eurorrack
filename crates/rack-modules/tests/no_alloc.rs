//! The audio thread must never wait for the allocator.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use rack_graph::{BLOCK, Engine, Patch};
use rack_modules::CATALOG;
use rackkit_core::prelude::{MidiMessage, Note};

thread_local! {
    /// Calls of the allocator by this thread. The test harness has threads of its own.
    static CALLS: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

// SAFETY: passes every call to the system allocator unchanged
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.set(CALLS.get() + 1);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        CALLS.set(CALLS.get() + 1);
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[test]
fn playing_does_not_allocate() {
    for name in ["poly", "sequence", "random", "space", "drums"] {
        let path = format!("{}/../../patches/{name}.json", env!("CARGO_MANIFEST_DIR"));
        let patch: Patch = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let output = patch.modules.last().unwrap().id;
        let loading = CALLS.get();
        let mut engine = Engine::new(&patch, CATALOG, 48_000.0).unwrap();
        assert!(CALLS.get() > loading, "the counter does not work");

        let (mut left, mut right) = ([0.0; BLOCK], [0.0; BLOCK]);
        let playing = CALLS.get();
        for key in 40..60 {
            engine.midi(MidiMessage::NoteOn { note: Note::new(0, key), velocity: 1.0 });
            // the poly patch maps this controller to its filter
            engine.midi(MidiMessage::ControlChange { channel: 0, controller: 74, value: 0.5 });
            assert!(engine.set_param(output, "volume", 20.0));
            for _ in 0..20 {
                engine.process(&mut left, &mut right);
            }
        }
        assert_eq!(CALLS.get(), playing, "{name}");
    }
}
