use crate::tally::tick;
use std::alloc::{GlobalAlloc, Layout, System};

struct Scales;

unsafe impl GlobalAlloc for Scales {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        tick();
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, address: *mut u8, layout: Layout) {
        unsafe { System.dealloc(address, layout) }
    }

    unsafe fn realloc(&self, address: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        tick();
        unsafe { System.realloc(address, layout, size) }
    }
}

#[global_allocator]
static SCALES: Scales = Scales;
