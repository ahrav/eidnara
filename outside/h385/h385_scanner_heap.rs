// Outside seat h385: the live heap bytes that the secret scanner's embedded rules hold once built, and behind a first
// scan, counted by an allocator that counts. A measuring tool of the seat; it is no part of the tree.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is handed to the system allocator unchanged; the counters are atomic.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let now = LIVE.fetch_add(layout.size(), Relaxed) + layout.size();
        PEAK.fetch_max(now, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn main() {
    let line = |what: &str| {
        println!("{what}\tlive_bytes={}\tpeak_bytes={}", LIVE.load(Relaxed), PEAK.load(Relaxed));
    };
    line("start");
    let clock = std::time::Instant::now();
    let conservative = secret_scanner::Scanner::new(secret_scanner::ScanProfile::Conservative).expect("the scanner");
    println!("built in {} ms", clock.elapsed().as_millis());
    line("conservative scanner built");
    let comprehensive = secret_scanner::Scanner::new(secret_scanner::ScanProfile::Comprehensive).expect("the scanner");
    line("comprehensive scanner built");
    let text = "the harbor opens at six for org1 wmark1q; api_key = \"not-a-real-value\"; see README.md and src/lib.rs";
    let _ = conservative.scan(text);
    line("one conservative scan");
    let _ = comprehensive.scan(text);
    line("one comprehensive scan");
    let long = text.repeat(200);
    let _ = conservative.scan(&long);
    let _ = comprehensive.scan(&long);
    line("scans of 20 kB");
}
