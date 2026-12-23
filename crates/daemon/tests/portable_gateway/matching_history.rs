//! Find through the matching pages against Find through every row of the surface, over a store with history: the
//! two gateways of `matching.rs`, asked behind corrections, merges, folds, retirements, cautions and hiding marks of
//! the workspace's memories, and behind another workspace's writes between them.

use super::*;

/// The words of the generated texts: one most memories hold, one few hold, three a query asks for together, and
/// two more.
const WORDS: [&str; 7] = [
    "everyterm",
    "fewterm",
    "trione",
    "tritwo",
    "trithree",
    "alphaterm",
    "omegaterm",
];

/// The queries each pair of Finds asks: of one term many, few and no memories hold, and of two and three terms.
const QUERIES: [&str; 5] = [
    "everyterm",
    "fewterm",
    "noneterm",
    "trione tritwo trithree",
    "alphaterm omegaterm fewterm",
];

/// A deterministic generator of the history's writes.
struct Lcg(u64);

impl Lcg {
    fn below(&mut self, bound: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % bound
    }

    /// A text of `everyterm` nine times in ten, `fewterm` one time in forty, and up to three more words.
    fn text(&mut self, index: usize) -> String {
        let mut text = format!("note {index:05}");
        if self.below(10) != 0 {
            text.push_str(" everyterm");
        }
        if self.below(40) == 0 {
            text.push_str(" fewterm");
        }
        for _ in 0..self.below(4) {
            text.push(' ');
            text.push_str(WORDS[2 + self.below(5) as usize]);
        }
        text
    }
}

/// A live memory of the workspace: its object id and its revision in the memories' one lineage.
#[derive(Clone)]
struct Live {
    object_id: String,
    revision: u64,
}

/// Sends `operations` as one commit of a plugin's route at `root`, and answers whether the daemon took it.
async fn taken(daemon: &Daemon, root: &str, key: &str, operations: Vec<Value>) -> bool {
    let root = Path::new(root);
    let route = daemon.route(root, "opencode", "plugin-session").await;
    let answer = daemon
        .commit_answer(route, root, "plugin-session", key, operations)
        .await;
    daemon
        .client
        .close_route(route)
        .await
        .expect("route closes");
    answer["state"]["kind"] == "available"
}

/// A correction of `replaced` by the memory `object_id` at `revision`, with `text`.
fn supersede(replaced: &str, object_id: &str, revision: u64, text: &str) -> Value {
    let mut operation = insert_decision(object_id, text, json!({"source_revision": revision}));
    operation["op"] = json!("supersede_decision");
    operation["replaced_object_id"] = json!(replaced);
    operation
}

/// The git object id the cited evidence of a dispute names.
const EVIDENCE_OID: &str = "0123456789abcdef0123456789abcdef01234567";

/// Over 240 writes of a generated history, a Find answers the same through the pages its scan asks for as through
/// every row of the surface: asked behind every eighth write, for five queries at four limits, with no scan bound.
/// The writes are inserts of 1 to 256 memories, corrections, merges of two or three memories into a new one,
/// folds into a memory an earlier commit wrote, retirements, cautions, hiding marks, and another workspace's
/// memories of every word. Both gateways rank, name keys and read heads through the one gateway library, so the
/// test holds the scan alone: the rows a scan is served, the position it reads on from, and where it stops. Behind
/// the same writes a third gateway asks under a scan bound of 1, 7 and 60 rows: each of its answers that says
/// `complete` is the answer of the scan with no bound.
#[tokio::test]
async fn a_find_through_matching_pages_answers_as_a_scan_of_every_row_over_a_history() {
    const EVENTS: [&str; 5] = [
        "mark_stale",
        "mark_disputed",
        "explicit_reject",
        "contradict",
        "quarantine",
    ];
    let daemon = Daemon::start().await;
    let mut rng = Lcg(86);
    let mut live: Vec<Live> = Vec::new();
    let mut next = 0usize;
    let mut fresh = |rng: &mut Lcg| {
        next += 1;
        let lead = ["alpha-", "Alpha-", "a.", "z_"][rng.below(4) as usize];
        (format!("{lead}{next:05}"), next as u64, next)
    };
    // Inserts, corrections, merges, folds, retirements, marks and foreign writes the daemon took.
    let mut written = [0usize; 7];
    // Finds asked of each gateway, scans of more than one page, and answers that hold a result.
    let mut asked = [0usize; 3];
    // Answers under a scan bound that say `partial`, and those that say `complete`.
    let mut vouched = [0usize; 2];
    let mut differences = Vec::new();
    for round in 0..240 {
        let name = format!("history-{round}");
        let pick = |rng: &mut Lcg, live: &[Live]| rng.below(live.len().max(1) as u64) as usize;
        match rng.below(20) {
            0..=6 => {
                let count = match rng.below(3) {
                    0 => 1 + rng.below(256),
                    _ => 1 + rng.below(8),
                };
                let mut rows = Vec::new();
                let mut operations = Vec::new();
                for _ in 0..count {
                    let (object_id, revision, index) = fresh(&mut rng);
                    let extra = json!({"source_revision": revision});
                    operations.push(insert_decision(&object_id, &rng.text(index), extra));
                    rows.push(Live {
                        object_id,
                        revision,
                    });
                }
                if taken(&daemon, ALPHA_ROOT, &name, operations).await {
                    written[0] += 1;
                    live.extend(rows);
                }
            }
            7..=9 if !live.is_empty() => {
                let old = pick(&mut rng, &live);
                let (object_id, revision, index) = fresh(&mut rng);
                let operation =
                    supersede(&live[old].object_id, &object_id, revision, &rng.text(index));
                if taken(&daemon, ALPHA_ROOT, &name, vec![operation]).await {
                    written[1] += 1;
                    live[old] = Live {
                        object_id,
                        revision,
                    };
                }
            }
            10 if live.len() > 3 => {
                let mut merged: Vec<Live> = Vec::new();
                for _ in 0..2 + rng.below(2) {
                    let old = pick(&mut rng, &live);
                    merged.push(live.swap_remove(old));
                }
                let (object_id, revision, index) = fresh(&mut rng);
                let text = rng.text(index);
                let operations = merged
                    .iter()
                    .map(|old| supersede(&old.object_id, &object_id, revision, &text))
                    .collect();
                if taken(&daemon, ALPHA_ROOT, &name, operations).await {
                    written[2] += 1;
                    live.push(Live {
                        object_id,
                        revision,
                    });
                } else {
                    live.extend(merged);
                }
            }
            11 if live.len() > 1 => {
                let old = pick(&mut rng, &live);
                let old = live.swap_remove(old);
                let survivor = live.iter().find(|row| row.revision > old.revision).cloned();
                let folded = match &survivor {
                    Some(survivor) => {
                        let operation = supersede(
                            &old.object_id,
                            &survivor.object_id,
                            survivor.revision,
                            "a fold keeps the survivor's stored text",
                        );
                        taken(&daemon, ALPHA_ROOT, &name, vec![operation]).await
                    }
                    None => false,
                };
                if folded {
                    written[3] += 1;
                } else {
                    live.push(old);
                }
            }
            12..=14 if !live.is_empty() => {
                let old = pick(&mut rng, &live);
                let operation = json!({"op": "retire_decision", "object_id": live[old].object_id});
                if taken(&daemon, ALPHA_ROOT, &name, vec![operation]).await {
                    written[4] += 1;
                    live.swap_remove(old);
                }
            }
            15..=17 if !live.is_empty() => {
                let row = pick(&mut rng, &live);
                let event = EVENTS[rng.below(5) as usize];
                let mut operation =
                    json!({"op": "disposition", "object_id": live[row].object_id, "event": event});
                if matches!(event, "mark_disputed" | "contradict") {
                    operation["evidence_ref"] =
                        json!({"path": "src/lib.rs", "git_object_id": EVIDENCE_OID});
                }
                if taken(&daemon, ALPHA_ROOT, &name, vec![operation]).await {
                    written[5] += 1;
                }
            }
            _ => {
                let (object_id, revision, _) = fresh(&mut rng);
                let extra = json!({"source_revision": revision});
                let operation =
                    insert_decision(&format!("beta-{object_id}"), &WORDS.join(" "), extra);
                if taken(&daemon, BETA_ROOT, &name, vec![operation]).await {
                    written[6] += 1;
                }
            }
        }
        if round % 8 != 7 {
            continue;
        }
        let ended = daemon.ended_connections().await;
        let asking = Asker::bound(&daemon, false, usize::MAX).await;
        let every_row = Asker::bound(&daemon, true, usize::MAX).await;
        let mut answers = Vec::new();
        for query in QUERIES {
            for limit in [1, 3, 10, 32] {
                let (found, read) = asking.find(query, limit).await;
                let (expected, _) = every_row.find(query, limit).await;
                asked[0] += 1;
                asked[1] += usize::from(read.0 > 1);
                asked[2] += usize::from(found["results"] != json!([]));
                if found != expected {
                    differences.push(format!(
                        "behind write {round}, {query:?} at limit {limit}: through the matching pages \
                         {found}, through every row {expected}"
                    ));
                }
                answers.push((query, limit, found));
            }
        }
        drop(asking);
        drop(every_row);
        daemon.await_ended_connections(ended + 2).await;
        // Under a scan bound, an answer that says `complete` is the answer of the scan with no bound.
        for bound in [1, 7, 60] {
            let bounded = Asker::bound(&daemon, false, bound).await;
            for (query, limit, unbounded) in &answers {
                let (found, _) = bounded.find(query, *limit).await;
                let complete = found["sources"][0]["outcome"] == "complete";
                vouched[usize::from(complete)] += 1;
                if complete && found != *unbounded {
                    differences.push(format!(
                        "behind write {round}, {query:?} at limit {limit} under a scan bound of {bound}: \
                         {found}, and with no bound {unbounded}"
                    ));
                }
            }
            let ended = daemon.ended_connections().await;
            drop(bounded);
            daemon.await_ended_connections(ended + 1).await;
        }
    }
    eprintln!(
        "writes taken {written:?}, {} live memories; finds {asked:?}; under a scan bound {vouched:?}",
        live.len()
    );
    assert!(written.iter().all(|&count| count > 0), "{written:?}");
    assert!(asked[1] > 0 && asked[2] > 0, "{asked:?}");
    assert!(vouched[0] > 0 && vouched[1] > 0, "{vouched:?}");
    assert!(
        differences.is_empty(),
        "{} differences, the first of them:\n{}",
        differences.len(),
        differences[..differences.len().min(8)].join("\n")
    );
}
