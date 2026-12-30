//! Outside seat h349 (explore, fields): what the contract's scripted provider answers a Find at `limit` 32 where 33
//! references were handed in behind one memory and one reference that match the same word. It prints lines that begin
//! `H349` and asserts nothing; it stands on a branch of the seat's own and lands nowhere.
//!
//! `cargo test --locked -p portable-conformance --test outside_h349 -- --ignored --nocapture`

use portable_conformance::{Case, ScriptedProvider, run};
use serde_json::{Value, json};

/// The references that a team's records leave under the reader's principal, newest last.
const DEAD: usize = 33;

fn refer(write: usize, key: &str) -> Value {
    json!({"write": {"gateway": "g", "source": "host_references", "write_id": format!("a-lamp-{write}"),
        "deadline_ms": 5000, "form": {"refer": {"key": key, "revision": 7, "order": 1, "fields": ["delta"]}},
        "expect": "written_reference"}})
}

/// One memory and the reader's own reference, then `DEAD` references, then one Find of `sources` at 32 with `expect`.
fn case(sources: &[&str], expect: Value) -> Case {
    let mut steps = vec![
        json!({"workspace": {"name": "a"}}),
        json!({"put": {"memory": "own", "workspace": "a", "category": "DECISION", "summary": "delta",
            "rationale": "the memory beside the pointers", "writer": "assistant", "lineage": "own"}}),
        json!({"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [2],
            "sources": ["memory", "host_references"], "operations": ["find", "write"], "expect": {"bound": {}}}}),
        refer(0, "own-record"),
    ];
    steps.extend((1..=DEAD).map(|record| refer(record, &format!("team-{record}"))));
    steps.push(
        json!({"find": {"gateway": "g", "query": "delta", "sources": sources, "limit": 32,
        "deadline_ms": 1000, "expect": expect}}),
    );
    serde_json::from_value(json!({"name": "h349", "steps": steps})).expect("the case decodes")
}

/// The `count` newest of the team's references, as the rows of the daemon rank them at a tie.
fn newest(count: usize) -> Vec<Value> {
    (0..count)
        .map(|at| json!({"key": format!("team-{}", DEAD - at), "revision": 7}))
        .collect()
}

/// The `count` references whose keys come first by their bytes, the reader's own among them.
fn lowest(count: usize) -> Vec<Value> {
    let mut keys: Vec<String> = (1..=DEAD).map(|record| format!("team-{record}")).collect();
    keys.push("own-record".to_owned());
    keys.sort();
    (keys.iter().take(count))
        .map(|key| json!({"key": key, "revision": 7}))
        .collect()
}

#[test]
#[ignore = "a measurement of the outside seat h349"]
fn h349_what_a_find_at_32_holds_of_33_references() {
    let stale = json!({"source": "host_references", "outcome": "complete", "freshness": "stale"});
    let current = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    let expectations = [
        (
            "references alone: 32 of the 34 that match, complete and stale, the 32 lowest keys",
            vec!["host_references"],
            json!({"count": 32, "references": lowest(32), "sources": [stale]}),
        ),
        (
            "references alone: 32 of the 34 that match, complete and stale, the 32 newest",
            vec!["host_references"],
            json!({"count": 32, "references": newest(32), "sources": [stale]}),
        ),
        (
            "memory and references: the memory and the 31 lowest keys",
            vec!["memory", "host_references"],
            json!({"count": 32, "includes": ["own"], "references": lowest(31), "sources": [current, stale]}),
        ),
    ];
    for (name, sources, expect) in expectations {
        let mut provider = ScriptedProvider::both_versions().with_write();
        let case = case(&sources, expect);
        let mut report = run(&mut provider, std::slice::from_ref(&case), "h349");
        let result = format!("{:?}", report.cases.remove(0).result);
        println!("H349 contract {name}: {}", &result[..result.len().min(160)]);
    }
}
