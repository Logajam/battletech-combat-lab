//! THE BROWSER'S MEMORY MANAGER. The engine asks for millions of small, short-lived pieces of memory a battle. The desktop programs use mimalloc
//! for that; the browser build had only the plain default one (2026-12-22). This is the usual answer for a module with ONE thread: a list of
//! free blocks for each size up to `SMALL_MAX`, sixteen bytes apart, so asking and giving back are a few steps each. Bigger pieces go to `BIG`
//! (the default one). A small block is never given back to `BIG`: it waits on its list for the next request of its size.
//!
//! NOT FOR A PROGRAM WITH THREADS: nothing here is locked. Each web worker has its own instance of the module, with its own memory.
use std::alloc::{GlobalAlloc, Layout};
use std::cell::{Cell, UnsafeCell};
use std::ptr::null_mut;

const STEP: usize = 16;
/// The largest size kept on lists.
pub const SMALL_MAX: usize = 1024;
const SIZES: usize = SMALL_MAX / STEP;
/// How much is taken from `BIG` at a time to cut small blocks from.
const CHUNK: usize = 64 * 1024;

pub struct SmallBlocks<Big> {
    big: Big,
    /// the first free block of each size; a free block's first word is the address of the next
    free: UnsafeCell<[*mut u8; SIZES]>,
    /// the part of the newest chunk not cut yet
    next: Cell<*mut u8>,
    left: Cell<usize>,
}

impl<Big> SmallBlocks<Big> {
    /// # Safety
    /// The caller must use it from one thread only.
    pub const unsafe fn new(big: Big) -> Self {
        SmallBlocks { big, free: UnsafeCell::new([null_mut(); SIZES]), next: Cell::new(null_mut()), left: Cell::new(0) }
    }
}

// SAFETY: `new` is unsafe and asks for one thread only.
unsafe impl<Big> Sync for SmallBlocks<Big> {}

/// The list a request belongs to, None for one that goes to `BIG`.
#[inline(always)]
fn list_of(size: usize, align: usize) -> Option<usize> {
    (size <= SMALL_MAX && size > 0 && align <= STEP).then(|| (size - 1) / STEP)
}

impl<Big: GlobalAlloc> SmallBlocks<Big> {
    /// A new block for list `i`, cut from the chunk.
    #[cold]
    unsafe fn cut(&self, i: usize) -> *mut u8 {
        let size = (i + 1) * STEP;
        if self.left.get() < size {
            let chunk = self.big.alloc(Layout::from_size_align_unchecked(CHUNK, STEP));
            if chunk.is_null() {
                return chunk;
            }
            self.next.set(chunk);
            self.left.set(CHUNK);
        }
        let block = self.next.get();
        self.next.set(block.add(size));
        self.left.set(self.left.get() - size);
        block
    }
}

unsafe impl<Big: GlobalAlloc> GlobalAlloc for SmallBlocks<Big> {
    #[inline]
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let Some(i) = list_of(l.size(), l.align()) else { return self.big.alloc(l) };
        let list = (self.free.get() as *mut *mut u8).add(i);
        let block = *list;
        if block.is_null() {
            return self.cut(i);
        }
        *list = *(block as *mut *mut u8);
        block
    }

    #[inline]
    unsafe fn dealloc(&self, block: *mut u8, l: Layout) {
        let Some(i) = list_of(l.size(), l.align()) else { return self.big.dealloc(block, l) };
        let list = (self.free.get() as *mut *mut u8).add(i);
        *(block as *mut *mut u8) = *list;
        *list = block;
    }

    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        if list_of(l.size(), l.align()).is_none() {
            return self.big.alloc_zeroed(l);
        }
        let block = self.alloc(l);
        if !block.is_null() {
            block.write_bytes(0, l.size());
        }
        block
    }

    unsafe fn realloc(&self, block: *mut u8, l: Layout, size: usize) -> *mut u8 {
        let (was, now) = (list_of(l.size(), l.align()), list_of(size, l.align()));
        if was.is_none() && now.is_none() {
            return self.big.realloc(block, l, size);
        }
        if was == now {
            return block; // it still fits its block
        }
        let new = self.alloc(Layout::from_size_align_unchecked(size, l.align()));
        if !new.is_null() {
            new.copy_from_nonoverlapping(block, l.size().min(size));
            self.dealloc(block, l);
        }
        new
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Many requests of every size and alignment, grown, shrunk and given back in a mixed order: each block keeps its own bytes (so no two
    /// overlap), is aligned, and a block given back is used again.
    #[test]
    fn blocks_keep_their_bytes() {
        let a = unsafe { SmallBlocks::new(std::alloc::System) };
        let mut held: Vec<(*mut u8, Layout, u8)> = Vec::new();
        let mut roll = 12345u64;
        let mut next = |n: usize| {
            roll = roll.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (roll >> 33) as usize % n
        };
        let good = |p: *mut u8, l: Layout, v: u8, n: usize| unsafe { p as usize % l.align() == 0 && (0..n).all(|i| *p.add(i) == v) };
        for step in 0..60_000usize {
            let v = (step % 251) as u8;
            match next(5) {
                0 | 1 => {
                    let l = Layout::from_size_align(1 + next(if step % 9 == 0 { 5000 } else { 300 }), 1 << next(7)).unwrap();
                    let zeroed = step % 3 == 0;
                    let p = unsafe { if zeroed { a.alloc_zeroed(l) } else { a.alloc(l) } };
                    assert!(!p.is_null() && (!zeroed || good(p, l, 0, l.size())), "a zeroed block is not zero");
                    unsafe { p.write_bytes(v, l.size()) };
                    held.push((p, l, v));
                }
                2 if !held.is_empty() => {
                    let k = next(held.len());
                    let (p, l, old) = held[k];
                    let size = 1 + next(2500);
                    let q = unsafe { a.realloc(p, l, size) };
                    let new = Layout::from_size_align(size, l.align()).unwrap();
                    assert!(good(q, new, old, size.min(l.size())), "a block lost its bytes when its size changed");
                    unsafe { q.write_bytes(v, size) };
                    held[k] = (q, new, v);
                }
                _ if !held.is_empty() => {
                    let (p, l, old) = held.swap_remove(next(held.len()));
                    assert!(good(p, l, old, l.size()), "two blocks overlap");
                    unsafe { a.dealloc(p, l) };
                }
                _ => {}
            }
        }
        for (p, l, v) in held {
            assert!(good(p, l, v, l.size()), "two blocks overlap");
            unsafe { a.dealloc(p, l) };
        }
        let l = Layout::from_size_align(40, 8).unwrap();
        unsafe {
            let p = a.alloc(l);
            a.dealloc(p, l);
            assert_eq!(p, a.alloc(l), "a block given back is not used again");
        }
    }
}
