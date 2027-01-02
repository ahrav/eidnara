//! Find's scan against generated surfaces: the scan that stops once its rows are settled answers what the contract
//! crate's reference ranking of every row of the surface answers. No word of [`WORDS`] is a stop word, which the
//! gateway may leave out of a query's terms and the reference ranking counts.
//!
//! The double here serves every row of one surface, held in memory in serving order, whatever the scan asks for, in
//! pages of a fixed count of rows, and counts the pages it serves. The expected results come from [`portable_contract::rank`] and
//! [`portable_contract::expired`] over all the rows at once, with no page, no bound and no stop, so they do not
//! depend on how the gateway pages its scan.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use portable_contract::{FindAnswer, FindRequest, REJECTED_APPROACH, RankEntry, expired, rank};
use portable_gateway::{
    CallFailed, Daemon, Gateway, GatewayConfig, NextPage, Received, Rows, Unreachable,
};
use serde_json::{Value, json};

use super::scripted::memory_is_on;
use super::{after_last, bind_request, handle_of};

/// The wall time every Find here is received at.
const NOW_MS: u64 = 1_800_000_000_000;

/// The state every page is read at.
const SNAPSHOT: u64 = 1_000;

const WORDS: [&str; 6] = ["alpha", "bravo", "charlie", "delta", "echo", "foxtrot"];

/// A row of a generated surface: what the double serves of it and what the reference ranks.
struct Entry {
    seq: u64,
    id: String,
    domain: &'static str,
    /// The row's decision kind; a row with none is no decision.
    kind: Option<&'static str>,
    summary: String,
    /// The words of [`WORDS`] the summary holds.
    words: Vec<&'static str>,
}

impl Entry {
    fn row(&self) -> Value {
        json!({
            "decision": self.kind.map(|kind| json!({
                "decision_kind": kind,
                "payload": {"rationale": "", "summary": self.summary},
            })),
            "labeled": false,
            "object": {
                "created_commit_seq": self.seq,
                "domain_id": self.domain,
                "object_id": self.id,
                "object_kind": if self.kind.is_some() { "decision" } else { "evidence" },
                "sensitivity": "normal",
                "source_id": "eidnara_memory",
                "source_kind": "assistant",
                "source_revision": 1,
            },
            "scope_id": "project:scope",
            "visibility": "visible",
        })
    }

    /// Whether the row is a memory of the binding, which the scan bound counts.
    fn memory(&self) -> bool {
        self.domain == "memory" && self.kind.is_some()
    }

    /// Whether the row is a memory that has not expired at [`NOW_MS`].
    fn live(&self) -> bool {
        self.memory()
            && !self
                .kind
                .is_some_and(|kind| expired(kind, &self.summary, NOW_MS))
    }
}

/// A surface in serving order, served in pages of `page_rows` rows, and the count of the scan's pages it served.
struct Surface<'a> {
    entries: &'a [Entry],
    page_rows: usize,
    pages: &'a AtomicUsize,
}

impl Surface<'_> {
    /// A page of `rows`; a truncated one answers its last row's position as `next`.
    fn page<'e>(rows: impl Iterator<Item = &'e Entry>, truncated: bool) -> Vec<u8> {
        let rows: Vec<Value> = rows.map(Entry::row).collect();
        let mut page = json!({
            "known_as_of": SNAPSHOT,
            "rows": rows,
            "state": {"kind": "available"},
            "truncated": truncated,
        });
        if truncated {
            page["next"] = after_last(&rows);
        }
        serde_json::to_vec(&page).unwrap()
    }

    fn after(&self, next: Option<&NextPage>) -> Vec<u8> {
        self.pages.fetch_add(1, Ordering::SeqCst);
        let start = next.map_or(0, |next| {
            assert_eq!(next.as_of, SNAPSHOT, "a later page names the snapshot");
            let at = self.entries.iter().position(|entry| {
                entry.seq == next.created_commit_seq && entry.id == next.object_id
            });
            at.expect("the cursor names a served row") + 1
        });
        let end = self.entries.len().min(start + self.page_rows);
        Self::page(self.entries[start..end].iter(), end < self.entries.len())
    }

    /// The keys the reference ranking of `rows` gives for `query` at `limit`, as Find's results.
    fn ranked(rows: &[&Entry], query: &str, limit: usize) -> Vec<Value> {
        let texts: Vec<String> = rows
            .iter()
            .map(|row| format!("{}\n", row.summary))
            .collect();
        let entries: Vec<RankEntry<'_>> = rows
            .iter()
            .zip(&texts)
            .map(|(row, text)| RankEntry {
                text,
                recency: row.seq,
                id: row.id.as_bytes(),
            })
            .collect();
        rank(query, limit, &entries)
            .into_iter()
            .map(|at| json!({"source": "memory", "key": format!("key-{}", rows[at].id), "revision": 1}))
            .collect()
    }
}

impl Daemon for Surface<'_> {
    type Route = ();

    async fn open(&self, _root: &Path, _session: &str, _: Option<&str>) -> Result<(), Unreachable> {
        Ok(())
    }

    async fn read(
        &self,
        _route: &(),
        rows: Rows<'_>,
        _limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        Ok(match rows {
            Rows::Tip(_) => self.after(None),
            Rows::Next(next, _) => self.after(Some(next)),
            Rows::Objects { ids: [], .. } => memory_is_on().to_string().into(),
            Rows::Objects { ids, .. } => {
                let heads = self.entries.iter();
                Self::page(
                    heads.filter(|entry| ids.contains(&entry.id.as_str())),
                    false,
                )
            }
        })
    }

    async fn chain(
        &self,
        _route: &(),
        ids: &[&str],
        _limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let chains: Vec<Value> = ids
            .iter()
            .map(|id| {
                json!({
                    "state": "resolved",
                    "first_id": format!("key-{id}"),
                    "head_id": id,
                    "head_first_id": format!("key-{id}"),
                    "head_revision": 1,
                    "head_hops": 1,
                    "head_live": true,
                })
            })
            .collect();
        Ok(serde_json::to_vec(&json!({"chains": chains, "state": {"kind": "available"}})).unwrap())
    }
}

/// A linear congruential generator with Knuth's MMIX constants, so a failing case names its number.
struct Lcg(u64);

impl Lcg {
    fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize) % bound
    }
}

/// Up to 400 rows of zero to three words each, newest first. A commit creates one to four rows, which share its
/// sequence and are served by ascending object id. One row in eight belongs to another domain, one in sixteen is
/// no decision, and one in six is a rejected approach, a third of them expired and a third with an expiry still
/// ahead.
fn generated(rng: &mut Lcg) -> Vec<Entry> {
    let total = rng.below(400);
    let mut entries = Vec::with_capacity(total);
    let mut seq = SNAPSHOT;
    while entries.len() < total {
        seq -= 1;
        for _ in 0..(1 + rng.below(4)).min(total - entries.len()) {
            let words: Vec<&'static str> = (0..rng.below(4))
                .map(|_| WORDS[rng.below(WORDS.len())])
                .collect();
            let text = words.join(" ");
            let rejected =
                format!("Trigger: {text}\nRejected strategy: none\nRejection reason: none");
            let (kind, summary) = match rng.below(18) {
                0 => (REJECTED_APPROACH, format!("{rejected}\nExpires at: 5")),
                1 => (
                    REJECTED_APPROACH,
                    format!("{rejected}\nExpires at: {}", NOW_MS + 1),
                ),
                2 => (REJECTED_APPROACH, rejected),
                _ => ("PROJECT_RULES", text),
            };
            entries.push(Entry {
                seq,
                id: format!("object-{:04}", entries.len()),
                domain: if rng.below(8) == 0 { "other" } else { "memory" },
                kind: (rng.below(16) != 0).then_some(kind),
                summary,
                words,
            });
        }
    }
    entries
}

/// One to three words, one in eight of them a word no row holds.
fn generated_query(rng: &mut Lcg) -> Vec<&'static str> {
    (0..1 + rng.below(3))
        .map(|_| match rng.below(8) {
            0 => "zulu",
            _ => WORDS[rng.below(WORDS.len())],
        })
        .collect()
}

/// The answer of one Find over `entries` served `page_rows` to a page, under `scan_bound`, and the pages it read.
async fn scan(
    config: &GatewayConfig,
    entries: &[Entry],
    page_rows: usize,
    scan_bound: usize,
    query: &str,
    limit: usize,
) -> (Value, usize) {
    let pages = AtomicUsize::new(0);
    let surface = Surface {
        entries,
        page_rows,
        pages: &pages,
    };
    // The clock stands at the instant of the receipt, so no Find here meets its deadline.
    let at = Instant::now();
    let mut gateway = Gateway::with_daemon(config.clone(), surface)
        .with_scan_bound(scan_bound)
        .with_clock(move || at);
    let bound = gateway
        .bind(&bind_request("b-1", &[1], "ws-alpha", "p-1"))
        .await;
    let request = FindRequest {
        request_id: "f-1".to_owned(),
        handle: handle_of(&bound),
        query: query.to_owned(),
        sources: vec!["memory".to_owned()],
        limit: u32::try_from(limit).unwrap(),
        deadline_ms: 5_000,
        candidates: None,
    };
    let received = Received {
        at,
        unix_ms: NOW_MS,
    };
    let answer: FindAnswer = gateway.find(&request, received).await;
    (
        serde_json::to_value(&answer).unwrap(),
        pages.load(Ordering::SeqCst),
    )
}

fn answer(results: Vec<Value>, outcome: &str, gap: Option<&str>) -> Value {
    let mut report = json!({"source": "memory", "outcome": outcome, "freshness": "current"});
    if let Some(gap) = gap {
        report["gap"] = json!(gap);
    }
    json!({"request_id": "f-1", "results": results, "sources": [report]})
}

/// The pages a scan of `entries` reads and whether it then vouches for its rows, worked from the stop rule and the
/// surface alone. Among rows that hold every word the serving order is the rank order, so the `limit` such rows a
/// scan holds are the first `limit` it ranked, and the last of them is of the oldest commit. The scan stops behind
/// the first page whose last row is of an older commit than that one, and at the first memory past its bound, where
/// it vouches only if that memory is of an older commit.
fn expected_scan(
    entries: &[Entry],
    page_rows: usize,
    scan_bound: usize,
    words: &[&str],
    limit: usize,
) -> (usize, bool) {
    let mut held = Vec::new();
    let mut memories = 0;
    let mut pages = 0;
    for page in entries.chunks(page_rows) {
        pages += 1;
        let mut past_bound = None;
        for entry in page.iter().filter(|entry| entry.memory()) {
            if memories == scan_bound {
                past_bound = Some(entry.seq);
                break;
            }
            memories += 1;
            let holds_every_word = words.iter().all(|word| entry.words.contains(word));
            if entry.live() && holds_every_word && held.len() < limit {
                held.push(entry.seq);
            }
        }
        let unranked_from = past_bound.or(page.last().map(|entry| entry.seq));
        let oldest_held = held.get(limit - 1);
        if oldest_held.is_some_and(|oldest| unranked_from.is_some_and(|commit| *oldest > commit)) {
            return (pages, true);
        }
        if past_bound.is_some() {
            return (pages, false);
        }
    }
    // A surface with no row is one page with no row.
    (pages.max(1), true)
}

/// FD3, S4, with the stop rule this follow of #1344 gives the scan: over 1,000 generated surfaces the scan answers
/// `complete` with the reference ranking of every live memory of the surface, after exactly the pages the rule
/// names, which are all of them where fewer live memories than the limit hold every term. Under a scan bound it
/// reads the pages the rule names and answers `complete` with the same results where the rule vouches at the bound,
/// and `scan_bound` with the reference ranking of the rows inside the bound where it does not. The cases reach a
/// stop on the first page and one behind it and ahead of the last, a `complete` answer where memories lie past the
/// bound, a bound that cuts the answer, and an expired row that would have been a result.
#[tokio::test]
async fn a_settled_scan_answers_what_the_reference_ranking_of_every_row_answers() {
    let scratch = tempfile::tempdir().unwrap();
    let config = GatewayConfig::new(scratch.path().join("connection.json"))
        .with_home(None)
        .with_reserved_probe(scratch.path().join("no-reserved-path"));
    let mut rng = Lcg(0x5eed);
    let (mut stopped_on_the_first, mut stopped_behind_the_first) = (0, 0);
    let (mut complete_past_the_bound, mut cut_by_the_bound, mut expiry_decides) = (0, 0, 0);
    for case in 0..1_000 {
        let entries = generated(&mut rng);
        let page_rows = 1 + rng.below(48);
        let words = generated_query(&mut rng);
        let query = words.join(" ");
        let limit = 1 + rng.below(8);
        let scan_bound = page_rows * (1 + rng.below(4));
        let context = format!("case {case}: {query:?}, limit {limit}, {page_rows} rows a page");

        let live: Vec<&Entry> = entries.iter().filter(|entry| entry.live()).collect();
        let whole = Surface::ranked(&live, &query, limit);
        let (found, pages) = scan(&config, &entries, page_rows, usize::MAX, &query, limit).await;
        assert_eq!(found, answer(whole.clone(), "complete", None), "{context}");
        let all_pages = entries.len().div_ceil(page_rows).max(1);
        let (expected_pages, _) = expected_scan(&entries, page_rows, usize::MAX, &words, limit);
        assert_eq!(pages, expected_pages, "{context}");
        let hold_every_term = live
            .iter()
            .filter(|entry| words.iter().all(|word| entry.words.contains(word)))
            .count();
        if hold_every_term < limit {
            assert_eq!(pages, all_pages, "{context}");
        }
        stopped_on_the_first += usize::from(pages == 1 && all_pages > 1);
        stopped_behind_the_first += usize::from(1 < pages && pages < all_pages);

        let memories = entries.iter().filter(|entry| entry.memory()).count();
        let inside = entries
            .iter()
            .scan(0, |seen, entry| {
                *seen += usize::from(entry.memory());
                (*seen <= scan_bound).then_some(entry)
            })
            .filter(|entry| entry.live())
            .collect::<Vec<_>>();
        let (found, pages) = scan(&config, &entries, page_rows, scan_bound, &query, limit).await;
        let (expected_pages, vouches) =
            expected_scan(&entries, page_rows, scan_bound, &words, limit);
        assert_eq!(pages, expected_pages, "{context}, bound {scan_bound}");
        if vouches {
            assert_eq!(found, answer(whole.clone(), "complete", None), "{context}");
            complete_past_the_bound += usize::from(memories > scan_bound);
        } else {
            let cut = Surface::ranked(&inside, &query, limit);
            assert!(memories > scan_bound, "{context}");
            cut_by_the_bound += usize::from(cut != whole);
            assert_eq!(
                found,
                answer(cut, "partial", Some("scan_bound")),
                "{context}"
            );
        }

        let unexpired: Vec<&Entry> = entries.iter().filter(|entry| entry.memory()).collect();
        expiry_decides += usize::from(Surface::ranked(&unexpired, &query, limit) != whole);
    }
    assert!(
        stopped_on_the_first > 0,
        "no case stopped on its first page"
    );
    assert!(
        stopped_behind_the_first > 0,
        "no case stopped behind its first page"
    );
    assert!(
        complete_past_the_bound > 0,
        "no case settled past the bound"
    );
    assert!(cut_by_the_bound > 0, "no bound cut an answer");
    assert!(expiry_decides > 0, "no case holds an expired result");
}
