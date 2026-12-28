//! Seat h207's probe, never committed to a tree a ticket lands: the time of one checkout snapshot (HEAD and the full
//! status scan) of a repository, as `kernel::applicability::snapshot_checkout` takes it.
//! To run it: copy this file to crates/kernel/examples/, then
//!   cargo build --release -p kernel --example h207_snapshot --locked
//!   target/release/examples/h207_snapshot <repository> [runs]
use std::path::Path;
use std::time::Instant;

use kernel::applicability::{EvalBudget, snapshot_checkout};

fn main() {
    let path = std::env::args().nth(1).expect("a repository's path");
    let runs: usize = std::env::args().nth(2).and_then(|n| n.parse().ok()).unwrap_or(5);
    for run in 0..runs {
        let started = Instant::now();
        match snapshot_checkout(Path::new(&path), &EvalBudget::unbounded()) {
            Ok(snapshot) => println!(
                "run {run}: {:.1} ms, {} dirty entries, head {}",
                started.elapsed().as_secs_f64() * 1000.0,
                snapshot.dirty_entries().len(),
                snapshot.head()
            ),
            Err(error) => println!("run {run}: {:.1} ms, error {error:?}", started.elapsed().as_secs_f64() * 1000.0),
        }
    }
}
