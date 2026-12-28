use core::alloc::{GlobalAlloc, Layout};
use core::ptr::null_mut;

use embedded_alloc::LlffHeap;

/// Only the memory of echoes and reverbs is this large, in bytes.
const LARGE: usize = 64 * 1024;

/// Two places for memory: a small fast one, and a large slow one from the address `SLOW` up. Large
/// blocks go to the slow one. Small ones only go there when the fast one is full.
pub struct Heaps<const SLOW: usize> {
    fast: LlffHeap,
    slow: LlffHeap,
}

impl<const SLOW: usize> Heaps<SLOW> {
    /// Neither place has any memory yet.
    pub const fn new() -> Self {
        Self { fast: LlffHeap::empty(), slow: LlffHeap::empty() }
    }

    /// # Safety
    ///
    /// Call it once. The memory must belong to nobody else, and must be below `SLOW`.
    pub unsafe fn add_fast(&self, start: usize, size: usize) {
        unsafe { self.fast.init(start, size) }
    }

    /// # Safety
    ///
    /// Call it once. `size` bytes from `SLOW` up must work and belong to nobody else.
    #[cfg_attr(feature = "alone", allow(dead_code))]
    pub unsafe fn add_slow(&self, size: usize) {
        unsafe { self.slow.init(SLOW, size) }
    }
}

// SAFETY: each block goes back to the place that it came from, which its address tells
unsafe impl<const SLOW: usize> GlobalAlloc for Heaps<SLOW> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let block = match layout.size() < LARGE {
            true => unsafe { self.fast.alloc(layout) },
            false => null_mut(),
        };
        if block.is_null() { unsafe { self.slow.alloc(layout) } } else { block }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        let place = if block.addr() < SLOW { &self.fast } else { &self.slow };
        unsafe { place.dealloc(block, layout) }
    }
}
