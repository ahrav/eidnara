//! Prints the evaluator's stale-fact world as one JSON object: `fact_world(seed, subjects)` of `src/stale.rs`, the
//! world in which "only order says which value is current". The outside seat h505 seeds its statements through the
//! portable contract and asks its questions of a Find.
//!
//! `cargo run --release --locked -p eval-core --example fact_world_json -- <seed> <subjects>`

fn main() {
    let mut args = std::env::args().skip(1);
    let seed = args
        .next()
        .and_then(|seed| seed.parse().ok())
        .unwrap_or(0x5EED_B000_0000_0002_u64);
    let subjects = args
        .next()
        .and_then(|subjects| subjects.parse().ok())
        .unwrap_or(eval_core::MAX_SUBJECTS);
    let world = eval_core::fact_world(seed, subjects);
    println!(
        "{}",
        serde_json::to_string(&world).expect("a fact world is plain data")
    );
}
