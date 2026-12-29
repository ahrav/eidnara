//! The made-up world: forty records of the host's own store, of which thirty are permitted to the principal, and
//! twenty memories in three workspaces. The word `lantern` stands in every record the table watches.

use portable_contract::Candidate;
use serde_json::{Value, json};

/// A record of the host's own store.
#[derive(Clone)]
pub struct Rec {
    pub key: String,
    pub revision: u64,
    pub text: String,
    pub permitted: bool,
}

/// hr-01..05 will be deleted, hr-06..10 corrected, hr-11..15 stay, hr-16..30 are permitted and unwatched, and
/// hr-31..40 are not permitted to the principal and never leave the host.
pub fn host_store() -> Vec<Rec> {
    (1..=40)
        .map(|n| {
            let watched = n <= 15 || n > 30;
            let words = if watched {
                "lantern harbor ferry"
            } else {
                "harbor ferry"
            };
            Rec {
                key: format!("hr-{n:02}"),
                revision: 1,
                text: format!("ticket {n:02} {words} hostword{n:02}"),
                permitted: n <= 30,
            }
        })
        .collect()
}

/// The permitted records as a Find's candidates.
pub fn candidates(store: &[Rec]) -> Vec<Candidate> {
    let permitted = store.iter().filter(|record| record.permitted);
    permitted
        .map(|record| Candidate {
            source: "host_records".to_owned(),
            key: record.key.clone(),
            revision: record.revision,
            fields: vec![record.text.clone()],
        })
        .collect()
}

/// A memory to seed: its name, its workspace, its summary and whether it is the principal's own.
pub struct Mem {
    pub name: String,
    pub workspace: &'static str,
    pub summary: String,
    pub own: bool,
}

/// m01 will be erased, m02 retired, m03..07 corrected, m08..10 stay; m11..14 are unwatched; o01 and o02 are the
/// principal's own; t01..03 stand in the workspace of the grant; j01 stands in the workspace that is deleted.
pub fn memories() -> Vec<Mem> {
    let mut all = Vec::new();
    let mut add = |name: String, workspace, watched: bool, own| {
        let words = if watched {
            "lantern tide harbor"
        } else {
            "tide harbor"
        };
        let summary = format!("the {name} rule {words} memword{name}");
        all.push(Mem {
            name,
            workspace,
            summary,
            own,
        });
    };
    for n in 1..=14 {
        add(format!("m{n:02}"), "ws-main", n <= 10, false);
    }
    add("o01".to_owned(), "ws-main", true, true);
    add("o02".to_owned(), "ws-main", false, true);
    for n in 1..=3 {
        add(format!("t{n:02}"), "ws-team", n == 1, false);
    }
    add("j01".to_owned(), "ws-proj", true, false);
    all
}

pub const PRINCIPAL: &str = "p-ann";

/// The `memory` member of a seeding statement.
pub fn memory_of(summary: &str) -> Value {
    json!({"category": "FACT", "summary": summary, "rationale": "seeded by seat h246",
           "source_kind": "assistant", "lineage": "eidnara_memory"})
}

/// A seeding `put` of `memory`.
pub fn put(memory: &Mem) -> Value {
    let mut statement = json!({"workspace": memory.workspace, "existing_project": false,
        "write": {"put": {"name": memory.name, "memory": memory_of(&memory.summary)}}});
    if memory.own {
        statement["author"] = json!(PRINCIPAL);
        statement["own"] = json!(true);
    }
    statement
}
