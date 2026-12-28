//! Seat h191's reading of a metered session through the comparison's scores: the calls of each
//! task as the seat's meter logged them, with their owner, go in; the scores that read a row's
//! `model_calls` come out. The other members of a row are placeholders that these scores do not
//! read, so what is built here is no record of a run.
//!
//!     cargo run --offline --locked -p eval-core --example h191_scores -- <calls-by-task.json>

use eval_core::{
    ComparedModelCall, ComparedStages, ComparisonRow, StageText, StoreBytes, Upkeep, calls_cost,
    tokens_cost, upkeep_cost, upkeep_tokens_cost,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Task {
    task: String,
    elapsed_ms: u64,
    model_calls: Vec<ComparedModelCall>,
}

fn main() {
    let path = std::env::args().nth(1).expect("the calls file");
    let text = std::fs::read_to_string(&path).expect("read the calls file");
    let tasks: Vec<Task> = serde_json::from_str(&text).expect("parse the calls file");
    let unseen = || StageText::Unseen("seat h191 read no stage".to_string());
    let rows: Vec<ComparisonRow> = tasks
        .into_iter()
        .map(|task| {
            let product_calls = task
                .model_calls
                .iter()
                .filter(|call| call.owner == eval_core::CallOwner::Product)
                .count() as u64;
            ComparisonRow {
                task: task.task,
                prompt_digest: "0".repeat(64),
                answer: None,
                censored: None,
                elapsed_ms: task.elapsed_ms,
                model_calls: task.model_calls,
                tool_calls: Vec::new(),
                stages: ComparedStages {
                    capture: unseen(),
                    retrieval: unseen(),
                    selection: unseen(),
                    model_input: unseen(),
                    final_action: unseen(),
                },
                upkeep: Upkeep::Index {
                    store: StoreBytes {
                        file: 0,
                        wal: 0,
                        shm: 0,
                    },
                    processor_ms: 0,
                    product_calls,
                },
            }
        })
        .collect();
    let calls = calls_cost(&rows);
    let tokens = tokens_cost(&rows);
    let product_calls = match upkeep_cost(&rows) {
        Some(Upkeep::Index { product_calls, .. }) => product_calls,
        _ => 0,
    };
    let upkeep = upkeep_tokens_cost(&rows);
    println!("rows {}", rows.len());
    println!(
        "calls_cost.model_calls (the harness's) {}",
        calls.model_calls
    );
    println!(
        "tokens_cost (the harness's) in {} out {} lower_bound {}",
        tokens.tokens_in, tokens.tokens_out, tokens.lower_bound
    );
    println!("upkeep_cost.product_calls {product_calls}");
    println!(
        "upkeep_tokens_cost (the product's, the prototype) in {} out {} lower_bound {}",
        upkeep.tokens_in, upkeep.tokens_out, upkeep.lower_bound
    );
}
