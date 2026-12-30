// SPDX-License-Identifier: Apache-2.0

//! Opt-in heap allocation using Linux anonymous mappings.

use crate::linux_syscall;
use crate::syscall::os::linux::nr::{MMAP, MUNMAP};
use core::alloc::{GlobalAlloc, Layout};
use core::ptr;

const PAGE_SIZE: usize = 4096; // x86-64 Linux base page size
const PROT_READ: usize = 1;
const PROT_WRITE: usize = 2;
const MAP_PRIVATE: usize = 2;
const MAP_ANONYMOUS: usize = 0x20;

/// A stateless allocator that requests a private mapping for each allocation.
///
/// Register this in the final binary to use collections from `alloc`.
///
/// ```ignore
/// use x86_64_linux_nolibc::allocator::MmapAllocator;
///
/// #[global_allocator]
/// static HEAP: MmapAllocator = MmapAllocator;
/// ```
///
/// Even small allocations occupy at least one page. This favors simplicity
/// over throughput or space efficiency for many small objects.
pub struct MmapAllocator;

// SAFETY: Linux supplies disjoint, page-aligned, zero-filled mappings.
// Larger alignments reserve space to store the mapping base immediately
// before the aligned allocation. No mutable state is shared between calls.
unsafe impl GlobalAlloc for MmapAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let align = layout.align();
        let extra = if align > PAGE_SIZE { align } else { 0 };
        // Both operands are at most isize::MAX.
        let len = layout.size() + extra;
        // The kernel rounds the mapping up to a whole number of pages.
        // Keep that rounded size within Rust's pointer offset limit.
        if len > isize::MAX as usize - (PAGE_SIZE - 1) {
            return ptr::null_mut();
        }

        let prot = PROT_READ | PROT_WRITE;
        let flags = MAP_PRIVATE | MAP_ANONYMOUS;
        let addr = unsafe { linux_syscall!(MMAP, 0, len, prot, flags, -1isize, 0) };
        if addr < 0 {
            return ptr::null_mut();
        }
        let base = addr as *mut u8;
        if base.is_null() {
            unsafe { linux_syscall!(MUNMAP, base, len) };
            return ptr::null_mut();
        }
        if extra == 0 {
            return base;
        }

        // Advance to the next alignment boundary, even if base is already
        // aligned. The gap is between one page and one alignment unit.
        let offset = align - (base.addr() & (align - 1));
        unsafe {
            let aligned = base.add(offset);
            aligned.cast::<*mut u8>().sub(1).write(base);
            aligned
        }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // Any alignment padding adds a whole number of pages and stays
        // constant, so equal page counts also keep dealloc's range valid.
        if layout.size().div_ceil(PAGE_SIZE) == new_size.div_ceil(PAGE_SIZE) {
            return ptr;
        }

        // GlobalAlloc requires the new size to be valid for this alignment.
        unsafe {
            let new_layout = Layout::from_size_align_unchecked(new_size, layout.align());
            let new_ptr = self.alloc(new_layout);
            if !new_ptr.is_null() {
                ptr::copy_nonoverlapping(ptr, new_ptr, layout.size().min(new_size));
                self.dealloc(ptr, layout);
            }
            new_ptr
        }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // MAP_ANONYMOUS already zeroes the entire user-visible region.
        unsafe { self.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // GlobalAlloc requires the original pointer and matching layout.
        let (base, len) = if layout.align() > PAGE_SIZE {
            let base = unsafe { ptr.cast::<*mut u8>().sub(1).read() };
            (base, layout.size() + layout.align())
        } else {
            (ptr, layout.size())
        };
        unsafe { linux_syscall!(MUNMAP, base, len) };
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn zeroed_aligned_allocations_survive_growth_and_shrinkage() {
        for align in [1, 8, PAGE_SIZE, 2 * PAGE_SIZE, 1 << 20] {
            let layout = Layout::from_size_align(PAGE_SIZE + 1, align).unwrap();
            let larger = Layout::from_size_align(3 * PAGE_SIZE, align).unwrap();
            unsafe {
                let p = MmapAllocator.alloc_zeroed(layout);
                assert!(!p.is_null());
                assert_eq!(p.addr() % align, 0);
                let bytes = core::slice::from_raw_parts_mut(p, layout.size());
                assert!(bytes.iter().all(|&b| b == 0));
                bytes.fill(0x5a);

                let p = MmapAllocator.realloc(p, layout, larger.size());
                assert!(!p.is_null());
                assert_eq!(p.addr() % align, 0);
                p.add(larger.size() - 1).write(1);

                let p = MmapAllocator.realloc(p, larger, layout.size());
                assert!(!p.is_null());
                assert_eq!(p.addr() % align, 0);
                let bytes = core::slice::from_raw_parts(p, layout.size());
                assert!(bytes.iter().all(|&b| b == 0x5a));
                MmapAllocator.dealloc(p, layout);
            }
        }
    }

    #[test]
    fn reuses_mapping_within_the_same_page_count() {
        for align in [8, 2 * PAGE_SIZE] {
            let small = Layout::from_size_align(1, align).unwrap();
            let full = Layout::from_size_align(PAGE_SIZE, align).unwrap();
            unsafe {
                let p = MmapAllocator.alloc(small);
                assert!(!p.is_null());
                p.write(42);
                let grown = MmapAllocator.realloc(p, small, full.size());
                assert_eq!(grown, p);
                grown.add(full.size() - 1).write(1);
                let shrunk = MmapAllocator.realloc(grown, full, small.size());
                assert_eq!(shrunk, grown);
                assert_eq!(shrunk.read(), 42);
                MmapAllocator.dealloc(shrunk, small);
            }
        }
    }

    #[test]
    fn rejects_mappings_that_exceed_isize_max_after_padding() {
        for align in [1, 2 * PAGE_SIZE] {
            let layout = Layout::from_size_align(isize::MAX as usize - align + 1, align).unwrap();
            assert!(unsafe { MmapAllocator.alloc(layout) }.is_null());
        }
    }
}
