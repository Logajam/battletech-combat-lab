//! A memory counter (the owner, 2026-12-22: "Lets add the memory counter"): which part of the engine holds the memory at the moment the whole run
//! uses the most. Off unless the `btsim` program is built with `--features memtag`: only then is `Tagged` its global allocator; without it
//! `scope` is a one-instruction store that nothing reads.
//!
//! ```text
//!     cargo build --release -p btsim --features memtag
//!     BTSIM_MEMTAG=1 target/release/btsim SCENARIO --battles 1 --max-turns 3     (the table goes to stderr when the run ends)
//! ```
//!
//! A block remembers the tag that was current when it was allocated (a 16-byte header). `scope("name")` sets the current tag until its guard
//! drops. The table is the live bytes by tag at the highest total seen: who ALLOCATED what is still held, not who is using it.
use std::alloc::{GlobalAlloc, Layout};
use std::cell::Cell;
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::Mutex;

const MAX_TAGS: usize = 40;
const HEADER: usize = 16;

static LIVE: [AtomicI64; MAX_TAGS] = [const { AtomicI64::new(0) }; MAX_TAGS];
static TOTAL: AtomicI64 = AtomicI64::new(0);
static PEAK: AtomicI64 = AtomicI64::new(0);
static PEAK_AT: [AtomicI64; MAX_TAGS] = [const { AtomicI64::new(0) }; MAX_TAGS];
static NAMES: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
static COUNT: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static CURRENT: Cell<u8> = const { Cell::new(0) };
}

/// Sets the tag new allocations get until the returned guard drops (nesting restores the outer tag).
pub fn scope(name: &'static str) -> Scope {
    // without the feature this is nothing: the engine calls it on hot paths (a lock and a search there cost speed: found 2026-12-22)
    #[cfg(feature = "memtag")]
    {
        let id = id_of(name);
        return Scope(CURRENT.with(|c| c.replace(id)));
    }
    #[cfg(not(feature = "memtag"))]
    {
        let _ = name;
        Scope(0)
    }
}

/// Sets the tag for the rest of this thread's run (the turn's phases use it: no guard to hold).
pub fn set(name: &'static str) {
    #[cfg(feature = "memtag")]
    {
        let id = id_of(name);
        CURRENT.with(|c| c.set(id));
    }
    #[cfg(not(feature = "memtag"))]
    let _ = name;
}

pub struct Scope(u8);
impl Drop for Scope {
    fn drop(&mut self) {
        #[cfg(feature = "memtag")]
        CURRENT.with(|c| c.set(self.0));
    }
}

#[cfg(feature = "memtag")]
fn id_of(name: &'static str) -> u8 {
    // registering a name allocates: do it under the untagged tag 0 so the allocator never re-enters this function
    let prev = CURRENT.with(|c| c.replace(0));
    let mut names = NAMES.lock().unwrap();
    let id = match names.iter().position(|n| *n == name) {
        Some(i) => i + 1,
        None => {
            names.push(name);
            COUNT.store(names.len(), Ordering::Relaxed);
            names.len()
        }
    };
    drop(names);
    CURRENT.with(|c| c.set(prev));
    id.min(MAX_TAGS - 1) as u8
}

/// The counting allocator: wraps the program's real one.
pub struct Tagged<A: GlobalAlloc>(pub A);

unsafe impl<A: GlobalAlloc> GlobalAlloc for Tagged<A> {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let head = HEADER.max(l.align());
        let inner = Layout::from_size_align_unchecked(l.size() + head, l.align().max(HEADER));
        let p = self.0.alloc(inner);
        if p.is_null() {
            return p;
        }
        let tag = CURRENT.try_with(|c| c.get()).unwrap_or(0);
        *(p as *mut u8) = tag;
        self.note(tag, l.size() as i64);
        p.add(head)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let head = HEADER.max(l.align());
        let base = p.sub(head);
        let tag = *base;
        LIVE[tag as usize].fetch_sub(l.size() as i64, Ordering::Relaxed);
        TOTAL.fetch_sub(l.size() as i64, Ordering::Relaxed);
        self.0.dealloc(base, Layout::from_size_align_unchecked(l.size() + head, l.align().max(HEADER)));
    }
}

impl<A: GlobalAlloc> Tagged<A> {
    fn note(&self, tag: u8, n: i64) {
        LIVE[tag as usize].fetch_add(n, Ordering::Relaxed);
        let total = TOTAL.fetch_add(n, Ordering::Relaxed) + n;
        // a new high: keep the table as it stands (only when it beats the old high by 1 MB, so the copy is rare)
        if total > PEAK.load(Ordering::Relaxed) + (1 << 20) {
            PEAK.store(total, Ordering::Relaxed);
            for i in 0..MAX_TAGS {
                PEAK_AT[i].store(LIVE[i].load(Ordering::Relaxed), Ordering::Relaxed);
            }
        }
    }
}

/// The table at the highest total: tag, MB, share.
pub fn report() -> String {
    let names = NAMES.lock().unwrap().clone();
    let peak = PEAK.load(Ordering::Relaxed).max(1);
    let mut rows: Vec<(String, i64)> = (0..MAX_TAGS).map(|i| (if i == 0 { "(untagged)".to_string() } else { names.get(i - 1).map_or(format!("tag{i}"), |n| n.to_string()) }, PEAK_AT[i].load(Ordering::Relaxed))).filter(|r| r.1 > 0).collect();
    rows.sort_by_key(|r| -r.1);
    let mut s = format!("memory counter: highest total {:.1} MB (heap blocks the engine asked for; the program's own size is more)\n", peak as f64 / 1048576.0);
    for (n, b) in rows {
        s += &format!("  {:<22} {:>8.1} MB  {:>4.0} %\n", n, b as f64 / 1048576.0, 100.0 * b as f64 / peak as f64);
    }
    s
}
