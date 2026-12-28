//! The patches in `patches/` fit the Daisy's fast memory, also while one replaces another.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use rack_graph::Patch;
use rack_link::{FromCard, Load, ToCard};
use rack_modules::CATALOG;
use rack_player::Card;

/// HEAP in firmware/daisy/memory/bootloader.x. Pointers are larger here, so the Daisy needs less.
const ROOM: usize = 160 * 1024;
/// Larger blocks go to the Daisy's memory chip, see firmware/daisy/src/heaps.rs.
const LARGE: usize = 64 * 1024;
/// What the Daisy's allocator may add to each block.
const EXTRA: usize = 8;

thread_local! {
    static USED: Cell<usize> = const { Cell::new(0) };
    static HIGHEST: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

// SAFETY: passes every call to the system allocator unchanged
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.size() < LARGE {
            USED.set(USED.get().wrapping_add(layout.size() + EXTRA));
            HIGHEST.set(HIGHEST.get().max(USED.get()));
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if layout.size() < LARGE {
            USED.set(USED.get().wrapping_sub(layout.size() + EXTRA));
        }
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[test]
fn every_patch_fits_twice() {
    for name in ["poly", "sequence", "random", "space", "drums", "pads"] {
        let path = format!("{}/../../patches/{name}.json", env!("CARGO_MANIFEST_DIR"));
        let patch: Patch = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let before = USED.get();
        HIGHEST.set(before);
        let (mut card, mut blocks) = Card::new(CATALOG, 48_000.0);
        for _ in 0..4 {
            let answer = card.hear(ToCard::Patch(patch.clone()), || Load { average: 0, worst: 0 });
            assert_eq!(answer, Some(FromCard::Accepted));
            blocks.fill(&mut [0.0; 960]);
        }
        let needed = HIGHEST.get() - before;
        assert!(needed > 10_000, "the counter does not work");
        assert!(needed < ROOM, "{name} needs {needed} bytes");
    }
}
