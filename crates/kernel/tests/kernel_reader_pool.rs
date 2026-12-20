//! The kernel store's pool of two readers under a read that holds one of them: whether a second read is served
//! by the reader that is free.
//!
//! A read with a budget polls every reader and takes the one that is free (`acquire_within`). A read with no
//! budget, which is what `kernel.read` and `tip` are, locks the reader the round-robin counter names and waits
//! for it, also while the other reader stands free. The portable gateway's Find holds a reader for each page of
//! its scan, so while one gateway scans, a plugin's read of one row waits for that page with a free reader beside
//! it. Found by the outside seat `outside-attack-load` (h10) of the portable memory interface campaign, whose
//! figures stand in its finding.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use kernel::KernelStore;

/// While one reader of the two is held, two reads in a row are both served.
///
/// The round-robin counter sends the two reads to different readers, so a pool that waits for the reader the
/// counter names blocks one of them until the holder lets go; here the holder lets go only after the reads are
/// done or five seconds have passed, so that pool fails with the reads unserved.
#[test]
fn a_read_is_served_by_the_free_reader_while_the_other_is_held() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let (held, is_held) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let (served, are_served) = mpsc::channel();
    let store = &store;
    let both_served = std::thread::scope(|threads| {
        threads.spawn(move || {
            store
                .preview(Instant::now() + Duration::from_secs(30), |_| {
                    held.send(()).unwrap();
                    let _ = released.recv_timeout(Duration::from_secs(30));
                    Ok(())
                })
                .unwrap();
        });
        is_held.recv().unwrap();
        threads.spawn(move || {
            for _ in 0..2 {
                store.tip().unwrap();
            }
            served.send(()).unwrap();
        });
        let both_served = are_served.recv_timeout(Duration::from_secs(5)).is_ok();
        release.send(()).unwrap();
        both_served
    });
    assert!(
        both_served,
        "a read waited for the held reader for five seconds while the other reader was free"
    );
}
