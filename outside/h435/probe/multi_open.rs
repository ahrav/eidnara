//! multi_open: K Kernel stores open in ONE process, and what each open store costs that process.
//!
//! This is a probe of an outside seat (h435), not part of the product. It sizes the form of the idea that the seat did
//! not build, one daemon over a store for each workspace, at the layer of the Kernel store alone: for each store it
//! opens the store with the crate's own `KernelStore::open`, reads its commit log's tip and every registry row once,
//! and prints the process's resident memory, threads and descriptors.
//!
//! build: cp outside/h435/probe/multi_open.rs crates/kernel/examples/ &&
//!        cargo build --locked --release -p kernel --example multi_open     (and take the file out of the tree again)
//! usage: multi_open <kernel-directory>...     each the `eidnara/context/kernel` directory of a stopped data root
//! prints one JSON line before the first open, one behind each open, and one behind each of eight more rounds of reads.
use std::time::{Duration, Instant};

use kernel::KernelStore;

/// A number of `/proc/self/status`, as `VmRSS` (kB) or `Threads`.
fn status(key: &str) -> u64 {
    let text = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    text.lines()
        .find_map(|line| line.strip_prefix(key).and_then(|rest| rest.strip_prefix(':')))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|number| number.parse().ok())
        .unwrap_or(0)
}

fn descriptors() -> usize {
    std::fs::read_dir("/proc/self/fd").map(|entries| entries.count()).unwrap_or(0)
}

/// The registry rows that the store knows at `tip`, or at the commit before it where the tip is the next commit's place.
fn objects(store: &KernelStore, tip: i64) -> usize {
    let known = store.known_as_of(tip).or_else(|_| store.known_as_of(tip - 1));
    known.map(|known| known.objects.len()).unwrap_or_else(|error| panic!("read: {error}"))
}

fn line(stores: usize, open_ms: f64, read_ms: f64, tip: i64, objects: usize) {
    println!(
        "{{\"stores\":{stores},\"open_ms\":{open_ms:.2},\"read_ms\":{read_ms:.2},\"tip\":{tip},\"objects\":{objects},\
         \"rss_kb\":{},\"anon_kb\":{},\"file_kb\":{},\"shmem_kb\":{},\"threads\":{},\"descriptors\":{}}}",
        status("VmRSS"),
        status("RssAnon"),
        status("RssFile"),
        status("RssShmem"),
        status("Threads"),
        descriptors()
    );
}

fn main() {
    let roots: Vec<String> = std::env::args().skip(1).collect();
    let mut stores = Vec::with_capacity(roots.len());
    line(0, 0.0, 0.0, 0, 0);
    for root in &roots {
        let begun = Instant::now();
        let store = KernelStore::open(root).unwrap_or_else(|error| panic!("open {root}: {error}"));
        let open_ms = begun.elapsed().as_secs_f64() * 1000.0;
        let begun = Instant::now();
        let deadline = Instant::now() + Duration::from_secs(30);
        let (tip, _) = store
            .preview(deadline, |preview| preview.commits_of("eidnara-daemon/kernel-archive", ""))
            .unwrap_or_else(|error| panic!("read {root}: {error}"));
        let known = objects(&store, tip);
        let read_ms = begun.elapsed().as_secs_f64() * 1000.0;
        stores.push((store, tip));
        line(stores.len(), open_ms, read_ms, tip, known);
    }
    // Eight more reads of every store, all of them open: the warm read beside its neighbours, and the resident
    // memory once each store's readers have read.  One line a round.
    for round in 2..=9 {
        let begun = Instant::now();
        for (store, tip) in &stores {
            assert!(objects(store, *tip) > 0, "a later read found no row");
        }
        let per_store_ms = begun.elapsed().as_secs_f64() * 1000.0 / stores.len().max(1) as f64;
        println!(
            "{{\"stores\":{},\"read_round\":{round},\"read_ms_a_store\":{per_store_ms:.3},\"rss_kb\":{},\"anon_kb\":{},\"file_kb\":{},\"shmem_kb\":{},\"threads\":{},\"descriptors\":{}}}",
            stores.len(),
            status("VmRSS"),
            status("RssAnon"),
            status("RssFile"),
            status("RssShmem"),
            status("Threads"),
            descriptors()
        );
    }
}
