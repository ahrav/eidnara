//! Find read as a top-k query over `kernel.read`'s serving order.
//!
//! `kernel.read` serves a surface at one snapshot newest commit first: `created_commit_seq` descending, then
//! `object_id` ascending, each page starting after the last row of the page before. The lexical ranking the
//! plugins' memory search applies, which a Find over existing memory follows, orders rows by the number of query
//! terms they hold, then newer commit first. A database reads `ORDER BY ... LIMIT` over an index order by
//! stopping at the limit; here the scan order is the ranking's second key, so a scan may stop once the rows it
//! holds are settled: `limit` rows hold every term, and the page ended in a commit older than each of them.
//!
//! Why no unread row then ranks at or ahead of a held row: an unread row is of a commit no newer than the
//! page's last row, so it is older than every held row; it holds at most every term, as each held row does; so
//! it loses to each held row on the first key or on the second, and the order inside one commit never decides.
//! The rule counts a row only after the expiry rule has judged it at the instant the request was received, so
//! no counted row expires later, and every page is read at the first page's snapshot, so a row hidden, corrected
//! or written while the scan runs changes no page.
//!
//! These tests hold that stop rule to the answer of the scan that reads every row, over the real route and over
//! generated surfaces. One wrong rule they reject stops once `limit` rows hold any term: a newer row that holds
//! one term then keeps the place of an older row that holds two. Another stops with the page ended inside a held
//! row's commit: where the ranking orders a commit's rows otherwise than the route serves them, an unread row of
//! that commit then ranks ahead of a held one.

use std::cmp::Ordering;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::{MEMORY_DOMAIN, commit_request, read_request, route_identity};
use daemon::kernel_routes::KernelState;
use daemon::kernel_routes::read::MAX_READ_ROWS;
use daemon::{Handler, dev_descriptor_at};
use host_runtime::{BindOutcome, CompositeComponent, HostInit, PrimaryComponent, RouteHandle};
use serde::Deserialize;
use serde_json::{Value, json};

/// What a scan reads of one served row.
#[derive(Debug, Clone, Deserialize)]
struct Row {
    object: Object,
    decision: Option<Decision>,
}

#[derive(Debug, Clone, Deserialize)]
struct Object {
    object_id: String,
    created_commit_seq: i64,
    domain_id: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Decision {
    decision_kind: String,
    payload: Payload,
}

#[derive(Debug, Clone, Deserialize)]
struct Payload {
    summary: String,
    rationale: String,
}

/// One page of a surface in serving order, and whether older rows follow it.
#[derive(Debug, Deserialize)]
struct Page {
    known_as_of: i64,
    truncated: bool,
    rows: Vec<Row>,
}

/// A row's place in serving order, as a read's `before` takes it.
type Cursor = (i64, String);

const REJECTED_APPROACH: &str = "REJECTED_APPROACH";

/// Whether a rejected approach's summary holds an `Expires at` line whose value, a count of milliseconds in
/// digits alone, is at or before `received_ms`. The contract's rule also parses the summary's other lines; this
/// reading of the one line serves the scan, which needs only that expiry is judged once, at the request's instant.
fn expired(summary: &str, received_ms: u64) -> bool {
    summary.lines().any(|line| {
        line.split_once(':').is_some_and(|(label, value)| {
            let value = value.trim();
            label.trim() == "Expires at"
                && !value.is_empty()
                && value.bytes().all(|byte| byte.is_ascii_digit())
                && value
                    .parse::<u64>()
                    .is_ok_and(|at| (1..=received_ms).contains(&at))
        })
    })
}

/// A memory row that holds a query term: how many terms it holds, and its place in serving order.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Hit {
    matched: usize,
    created_commit_seq: i64,
    object_id: String,
}

impl Hit {
    /// Rank order: more terms first, then the newer commit, then the lesser object id.
    fn rank(&self, other: &Self) -> Ordering {
        other
            .matched
            .cmp(&self.matched)
            .then_with(|| other.created_commit_seq.cmp(&self.created_commit_seq))
            .then_with(|| self.object_id.cmp(&other.object_id))
    }

    /// The hit of a memory decision that has not expired at `received_ms` and holds a term.
    fn of(row: &Row, terms: &[String], received_ms: u64) -> Option<Self> {
        if row.object.domain_id != MEMORY_DOMAIN {
            return None;
        }
        let decision = row.decision.as_ref()?;
        let payload = &decision.payload;
        if decision.decision_kind == REJECTED_APPROACH && expired(&payload.summary, received_ms) {
            return None;
        }
        let text = format!("{}\n{}", payload.summary, payload.rationale).to_lowercase();
        let matched = terms
            .iter()
            .filter(|term| text.contains(term.as_str()))
            .count();
        (matched > 0).then(|| Self {
            matched,
            created_commit_seq: row.object.created_commit_seq,
            object_id: row.object.object_id.clone(),
        })
    }
}

/// The query's distinct terms of two characters or more, lower case.
fn query_terms(query: &str) -> Vec<String> {
    let mut terms: Vec<String> = Vec::new();
    for term in query.to_lowercase().split_whitespace() {
        if term.chars().count() >= 2 && !terms.iter().any(|held| held == term) {
            terms.push(term.to_owned());
        }
    }
    terms
}

/// When a scan stops before the surface ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stop {
    /// At the scan bound alone: every page is read, as the plugins' scan reads them.
    AtBound,
    /// Also once `limit` rows hold every term and the page ended in a commit older than each of them.
    Settled,
    /// The wrong rule: also once `limit` rows hold any term.
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Coverage {
    /// The results are those a read of every visible row gives.
    Complete,
    /// The scan bound ended the read while an unread row could still change the results.
    ScanBound,
}

#[derive(Debug, PartialEq, Eq)]
struct Answer {
    results: Vec<Hit>,
    coverage: Coverage,
    pages: usize,
    rows: usize,
}

/// A scan of one surface at one snapshot. It owns no reader: a driver reads the page `next_read` names and hands
/// it to `take`, until `next_read` names none.
struct Scan {
    terms: Vec<String>,
    limit: usize,
    /// The most rows the scan reads before it stops with a gap.
    bound: usize,
    stop: Stop,
    /// The instant the request was received, which decides every row's expiry.
    received_ms: u64,
    /// The best `limit` hits of the rows read, in rank order.
    held: Vec<Hit>,
    snapshot: Option<i64>,
    cursor: Option<Cursor>,
    coverage: Option<Coverage>,
    pages: usize,
    rows: usize,
}

impl Scan {
    fn new(query: &str, limit: usize, bound: usize, stop: Stop, received_ms: u64) -> Self {
        let terms = query_terms(query);
        Self {
            // A query with no term reads no row and matches none.
            coverage: terms.is_empty().then_some(Coverage::Complete),
            terms,
            limit,
            bound,
            stop,
            received_ms,
            held: Vec::new(),
            snapshot: None,
            cursor: None,
            pages: 0,
            rows: 0,
        }
    }

    /// The snapshot and cursor of the page to read next; `None` once the scan has its answer.
    fn next_read(&self) -> Option<(Option<i64>, Option<&Cursor>)> {
        match self.coverage {
            Some(_) => None,
            None => Some((self.snapshot, self.cursor.as_ref())),
        }
    }

    /// Whether the scan stops after a page whose last row is of the commit `read_to`. The held rows are in rank
    /// order, so where the last holds every term each does, and the last is then of the oldest commit among them.
    fn stops(&self, read_to: i64) -> bool {
        let full = self.held.len() == self.limit;
        match self.stop {
            Stop::AtBound => false,
            Stop::Settled => {
                full && self.held.last().is_some_and(|last| {
                    last.matched == self.terms.len() && last.created_commit_seq > read_to
                })
            }
            Stop::Full => full,
        }
    }

    fn take(&mut self, page: Page) {
        // The stop rule rests on pages of one snapshot that serve commits newest first.
        assert_eq!(
            *self.snapshot.get_or_insert(page.known_as_of),
            page.known_as_of
        );
        let mut read_to = self.cursor.as_ref().map(|(seq, _)| *seq);
        for row in &page.rows {
            let seq = row.object.created_commit_seq;
            assert!(read_to.is_none_or(|read_to| seq <= read_to), "{row:?}");
            read_to = Some(seq);
        }
        self.pages += 1;
        self.rows += page.rows.len();
        self.held.extend(
            page.rows
                .iter()
                .filter_map(|row| Hit::of(row, &self.terms, self.received_ms)),
        );
        self.held.sort_by(Hit::rank);
        self.held.truncate(self.limit);
        let last = page
            .rows
            .last()
            .map(|row| (row.object.created_commit_seq, row.object.object_id.clone()));
        self.coverage = match last {
            Some(last) if page.truncated && !self.stops(last.0) => {
                if self.rows >= self.bound {
                    Some(Coverage::ScanBound)
                } else {
                    self.cursor = Some(last);
                    None
                }
            }
            // A page that leaves rows out serves at least one, or no cursor leads past it.
            None if page.truncated => panic!("a truncated page served no row"),
            _ => Some(Coverage::Complete),
        };
    }

    fn answer(self) -> Answer {
        Answer {
            results: self.held,
            coverage: self.coverage.expect("the scan read to its end"),
            pages: self.pages,
            rows: self.rows,
        }
    }
}

/// The instant every test's request is received.
const RECEIVED_MS: u64 = 1_800_000_000_000;

/// A surface held in memory and served in pages of `page_rows` rows, newest commit first.
struct Surface {
    /// In serving order.
    rows: Vec<Row>,
    page_rows: usize,
}

impl Surface {
    fn page(&self, before: Option<&Cursor>) -> Page {
        let start = before.map_or(0, |(_, object_id)| {
            let at = self
                .rows
                .iter()
                .position(|row| row.object.object_id == *object_id);
            at.expect("the cursor names a served row") + 1
        });
        let end = self.rows.len().min(start + self.page_rows);
        Page {
            known_as_of: 0,
            truncated: end < self.rows.len(),
            rows: self.rows[start..end].to_vec(),
        }
    }

    fn scan(&self, query: &str, limit: usize, bound: usize, stop: Stop) -> Answer {
        let mut scan = Scan::new(query, limit, bound, stop, RECEIVED_MS);
        while let Some((_, before)) = scan.next_read() {
            let page = self.page(before);
            scan.take(page);
        }
        scan.answer()
    }

    /// The top `limit` hits of every row at `received_ms`, ranked with no paging and no stop.
    fn ranked_whole(&self, query: &str, limit: usize, received_ms: u64) -> Vec<Hit> {
        let terms = query_terms(query);
        let mut hits: Vec<Hit> = self
            .rows
            .iter()
            .filter_map(|row| Hit::of(row, &terms, received_ms))
            .collect();
        hits.sort_by(Hit::rank);
        hits.truncate(limit);
        hits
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

const WORDS: [&str; 6] = ["alpha", "bravo", "charlie", "delta", "echo", "foxtrot"];

/// Up to 400 rows of zero to three words each. A commit creates one to four rows, which share its sequence. One
/// row in eight belongs to another domain, one in sixteen holds no decision, and one in six is a rejected
/// approach, a third of them expired and a third with an expiry still ahead. Every other surface serves the rows
/// of one commit by descending object id, an order the ranking does not share.
fn generated_surface(rng: &mut Lcg) -> Surface {
    let total = rng.below(400);
    let ids_descend = rng.below(2) == 0;
    let mut rows = Vec::with_capacity(total);
    let mut created_commit_seq = total as i64 + 1;
    while rows.len() < total {
        let mut commit = Vec::new();
        for _ in 0..(1 + rng.below(4)).min(total - rows.len()) {
            let words: Vec<&str> = (0..rng.below(4))
                .map(|_| WORDS[rng.below(WORDS.len())])
                .collect();
            let mut summary = words.join(" ");
            let mut decision_kind = "PROJECT_RULES";
            if rng.below(6) == 0 {
                decision_kind = REJECTED_APPROACH;
                summary = match rng.below(3) {
                    0 => format!("Trigger: {summary}\nExpires at: 5"),
                    1 => format!("Trigger: {summary}\nExpires at: {}", RECEIVED_MS + 1),
                    _ => format!("Trigger: {summary}"),
                };
            }
            let domain_id = if rng.below(8) == 0 {
                "other"
            } else {
                MEMORY_DOMAIN
            };
            commit.push(Row {
                object: Object {
                    object_id: format!("object-{:04}", rows.len() + commit.len()),
                    created_commit_seq,
                    domain_id: domain_id.to_owned(),
                },
                decision: (rng.below(16) != 0).then(|| Decision {
                    decision_kind: decision_kind.to_owned(),
                    payload: Payload {
                        summary,
                        rationale: String::new(),
                    },
                }),
            });
        }
        if ids_descend {
            commit.reverse();
        }
        rows.extend(commit);
        created_commit_seq -= 1;
    }
    Surface {
        rows,
        page_rows: 1 + rng.below(48),
    }
}

/// One to three words, one in eight of them a word no row holds.
fn generated_query(rng: &mut Lcg) -> String {
    let words: Vec<&str> = (0..1 + rng.below(3))
        .map(|_| match rng.below(8) {
            0 => "zulu",
            _ => WORDS[rng.below(WORDS.len())],
        })
        .collect();
    words.join(" ")
}

#[test]
fn a_settled_scan_answers_what_reading_every_row_answers_on_generated_surfaces() {
    let mut rng = Lcg(0x5eed);
    let (mut stopped_early, mut complete_past_the_bound) = (0, 0);
    let (mut wrong_rule_differs, mut expiry_decides) = (0, 0);
    for case in 0..2_000 {
        let surface = generated_surface(&mut rng);
        let query = generated_query(&mut rng);
        let limit = 1 + rng.below(8);
        let whole = surface.ranked_whole(&query, limit, RECEIVED_MS);
        let context = format!("case {case}: {query:?}, limit {limit}");

        let every = surface.scan(&query, limit, usize::MAX, Stop::AtBound);
        let settled = surface.scan(&query, limit, usize::MAX, Stop::Settled);
        assert_eq!(every.results, whole, "{context}");
        assert_eq!(settled.results, whole, "{context}");
        assert_eq!(settled.coverage, Coverage::Complete, "{context}");
        assert!(settled.pages <= every.pages, "{context}");
        stopped_early += usize::from(settled.pages < every.pages);

        // Under a scan bound the settled scan answers `Complete` only with the whole surface's results, and
        // where the bound stops it, it has read and answered what the scan of every page has.
        let bound = surface.page_rows * (1 + rng.below(4));
        let bounded = surface.scan(&query, limit, bound, Stop::AtBound);
        let bounded_settled = surface.scan(&query, limit, bound, Stop::Settled);
        match bounded_settled.coverage {
            Coverage::Complete => assert_eq!(bounded_settled.results, whole, "{context}"),
            Coverage::ScanBound => assert_eq!(bounded_settled, bounded, "{context}"),
        }
        complete_past_the_bound += usize::from(
            bounded.coverage == Coverage::ScanBound
                && bounded_settled.coverage == Coverage::Complete,
        );

        let wrong = surface.scan(&query, limit, usize::MAX, Stop::Full);
        wrong_rule_differs += usize::from(wrong.results != whole);
        expiry_decides += usize::from(surface.ranked_whole(&query, limit, 0) != whole);
    }
    // The cases reach each state the rule is about: a stop before the last page, an exact answer where the bound
    // leaves the full scan a gap, a surface on which the wrong rule answers another list, and an expired row
    // that would have been a result.
    assert!(stopped_early > 0, "no case stopped early");
    assert!(
        complete_past_the_bound > 0,
        "no case settled past the bound"
    );
    assert!(wrong_rule_differs > 0, "no case tells the wrong rule apart");
    assert!(expiry_decides > 0, "no case holds an expired result");
}

const SESSION: &str = "session-a";

/// A handler whose kernel store is open, bound to one project route.
struct Daemon {
    _data: tempfile::TempDir,
    handler: Handler,
    route: RouteHandle,
    project: PathBuf,
}

impl Daemon {
    async fn start() -> Self {
        let data = tempfile::tempdir().unwrap();
        let descriptor = dev_descriptor_at(data.path().to_str().unwrap());
        let handler = Handler::new();
        handler.disable_kernel_sampler_for_test();
        let init = HostInit {
            host_capabilities: Vec::new(),
            storage: Some(serde_json::to_value(&descriptor).unwrap()),
        };
        PrimaryComponent::initialize(&handler, init).await.unwrap();
        PrimaryComponent::activate(&handler).await.unwrap();
        let started = Instant::now();
        while handler.kernel_state() != KernelState::Ready {
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "kernel not ready"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let project = data.path().join("project");
        fs::create_dir_all(&project).unwrap();
        let route = RouteHandle {
            channel: 7,
            epoch: 1,
        };
        assert!(matches!(
            handler
                .bind(route, route_identity(&project, "test", SESSION))
                .await,
            BindOutcome::Accept
        ));
        Self {
            _data: data,
            handler,
            route,
            project,
        }
    }

    /// The response's bytes as the transport would write them.
    async fn call(&self, request: Value) -> Vec<u8> {
        match self
            .handler
            .dispatch_value_for_test(self.route, request)
            .await
        {
            PreparedOutcome::Response(output) => {
                let measured = output.measure().expect("response measures");
                let mut bytes = Vec::with_capacity(measured.len());
                measured.write_to(&mut bytes).expect("response encodes");
                bytes
            }
            PreparedOutcome::Error { code, message } => panic!("route answered {code}: {message}"),
            PreparedOutcome::Streamed => panic!("route streamed"),
        }
    }

    async fn commit(&self, key: &str, operations: Vec<Value>, tokens: Vec<Value>) {
        let request = commit_request(&self.project, SESSION, key, operations, tokens);
        let committed: Value = serde_json::from_slice(&self.call(request).await).unwrap();
        assert_eq!(committed["state"]["kind"], "available", "{committed}");
    }

    /// Commits one memory for each kind and summary, 256 to a commit, the first oldest.
    async fn commit_memories(&self, memories: &[(&str, String)]) {
        for (batch, chunk) in memories.chunks(256).enumerate() {
            let operations = chunk
                .iter()
                .enumerate()
                .map(|(offset, (decision_kind, summary))| {
                    let spec = memory_spec(batch * 256 + offset, decision_kind, summary);
                    json!({"op": "insert_decision", "spec": spec})
                })
                .collect();
            self.commit(&format!("find-{batch}"), operations, vec![])
                .await;
        }
    }

    async fn page(&self, as_of: Option<i64>, before: Option<&Cursor>) -> Page {
        let mut request = read_request(&self.project, SESSION, "explicit_search", as_of);
        if let Some((created_commit_seq, object_id)) = before {
            request["before"] =
                json!({"created_commit_seq": created_commit_seq, "object_id": object_id});
        }
        serde_json::from_slice(&self.call(request).await).expect("an available page")
    }

    /// Reads the page the scan names next and hands it over.
    async fn read_next(&self, scan: &mut Scan) {
        let (as_of, before) = scan.next_read().expect("the scan names a page");
        let page = self.page(as_of, before).await;
        scan.take(page);
    }

    async fn scan(&self, query: &str, limit: usize, bound: usize, stop: Stop) -> Answer {
        let mut scan = Scan::new(query, limit, bound, stop, RECEIVED_MS);
        while scan.next_read().is_some() {
            self.read_next(&mut scan).await;
        }
        scan.answer()
    }
}

/// Row `index`'s object id. The rows of one commit are served in index order.
fn object_id(index: usize) -> String {
    format!("find-object-{index:05}")
}

fn memory_spec(index: usize, decision_kind: &str, summary: &str) -> Value {
    json!({
        "decision_id": format!("find-decision-{index:05}"),
        "object_id": object_id(index),
        "domain_id": MEMORY_DOMAIN,
        "decision_kind": decision_kind,
        "payload": {"summary": summary, "rationale": ""},
        "source_id": "find-lineage",
        "source_revision": index,
    })
}

/// The results as pairs of terms held and row index.
fn held(answer: &Answer) -> Vec<(usize, usize)> {
    answer
        .results
        .iter()
        .map(|hit| {
            let index = hit.object_id["find-object-".len()..].parse().unwrap();
            (hit.matched, index)
        })
        .collect()
}

/// A surface of one full page and 300 rows more, committed 256 rows at a time. The newest commit holds rows 8448
/// to 8491 and is served first, in index order. The first page ends at row 467, inside the commit of rows 256 to
/// 511, and the oldest commit, rows 0 to 255, ends the second page. Every row holds `paging`; the three oldest
/// hold `ledger`; the 40 newest and row 1 hold `cursor`; rows 464 to 471 hold `seam`. Row 8449 is a rejected
/// approach that has expired, and row 8450 one whose expiry is still ahead.
fn served_memories() -> Vec<(&'static str, String)> {
    let total = MAX_READ_ROWS + 300;
    (0..total)
        .map(|index| {
            let ledger = if index < 3 { " ledger" } else { "" };
            let cursor = if index == 1 || index >= total - 40 {
                " cursor"
            } else {
                ""
            };
            let seam = if (464..=471).contains(&index) {
                " seam"
            } else {
                ""
            };
            let text = format!("note {index} on paging{ledger}{cursor}{seam}");
            let rejected =
                format!("Trigger: {text}\nRejected strategy: none\nRejection reason: none");
            match index {
                8449 => (REJECTED_APPROACH, format!("{rejected}\nExpires at: 1")),
                8450 => (
                    REJECTED_APPROACH,
                    format!("{rejected}\nExpires at: {}", RECEIVED_MS + 1),
                ),
                _ => ("PROJECT_RULES", text),
            }
        })
        .collect()
}

#[tokio::test]
async fn a_settled_scan_of_the_served_surface_stops_early_and_answers_what_reading_every_page_answers()
 {
    let daemon = Daemon::start().await;
    daemon.commit_memories(&served_memories()).await;
    let total = MAX_READ_ROWS + 300;
    let unbounded = usize::MAX;

    // Five rows of the newest commit hold the one term and have not expired, and the first page ends in an
    // older commit, so no unread row can pass them. The expired row 8449 takes no place among them.
    let newest_five = [(1, 8448), (1, 8450), (1, 8451), (1, 8452), (1, 8453)];
    let every = daemon.scan("paging", 5, unbounded, Stop::AtBound).await;
    assert_eq!(held(&every), newest_five);
    assert_eq!(
        (every.coverage, every.pages, every.rows),
        (Coverage::Complete, 2, total)
    );
    let settled = daemon.scan("paging", 5, unbounded, Stop::Settled).await;
    assert_eq!(held(&settled), newest_five);
    assert_eq!(
        (settled.coverage, settled.pages, settled.rows),
        (Coverage::Complete, 1, MAX_READ_ROWS)
    );

    // Fewer rows than the limit hold the term, so the settled scan reads on to the surface's end.
    let settled = daemon.scan("ledger", 5, unbounded, Stop::Settled).await;
    assert_eq!(held(&settled), [(1, 0), (1, 1), (1, 2)]);
    assert_eq!((settled.coverage, settled.pages), (Coverage::Complete, 2));

    // The first page fills the limit with rows that hold one of two terms. The one row that holds both is on
    // the second page and ranks first, so a scan that stopped at five rows of any kind would answer without it.
    let settled = daemon
        .scan("cursor ledger", 5, unbounded, Stop::Settled)
        .await;
    let both_first = [(2, 1), (1, 8452), (1, 8453), (1, 8454), (1, 8455)];
    assert_eq!(held(&settled), both_first);
    assert_eq!((settled.coverage, settled.pages), (Coverage::Complete, 2));

    // Four rows hold the term on the first page, and the page ends inside their commit, whose next rows hold
    // the term too. The settled scan does not rest on the order inside a commit: it reads the second page.
    let settled = daemon.scan("seam", 4, unbounded, Stop::Settled).await;
    let seam_four = [(1, 464), (1, 465), (1, 466), (1, 467)];
    assert_eq!(held(&settled), seam_four);
    assert_eq!((settled.coverage, settled.pages), (Coverage::Complete, 2));

    // A scan bound of one page leaves the scan of every page a gap. The settled scan has its answer inside the
    // bound for `paging`. Where it cannot vouch it answers the same gap: for `ledger`, whose rows it never
    // reached, and for `seam`, whose commit the bound cut.
    let bounded = daemon.scan("paging", 5, MAX_READ_ROWS, Stop::AtBound).await;
    assert_eq!(held(&bounded), newest_five);
    assert_eq!((bounded.coverage, bounded.pages), (Coverage::ScanBound, 1));
    let settled = daemon.scan("paging", 5, MAX_READ_ROWS, Stop::Settled).await;
    assert_eq!(held(&settled), newest_five);
    assert_eq!((settled.coverage, settled.pages), (Coverage::Complete, 1));
    let settled = daemon.scan("ledger", 5, MAX_READ_ROWS, Stop::Settled).await;
    assert_eq!(held(&settled), []);
    assert_eq!((settled.coverage, settled.pages), (Coverage::ScanBound, 1));
    let settled = daemon.scan("seam", 4, MAX_READ_ROWS, Stop::Settled).await;
    assert_eq!(held(&settled), seam_four);
    assert_eq!((settled.coverage, settled.pages), (Coverage::ScanBound, 1));

    // A query with no term of two characters reads no page.
    let none = daemon.scan("a", 5, unbounded, Stop::Settled).await;
    assert_eq!(
        (held(&none), none.coverage, none.pages),
        (vec![], Coverage::Complete, 0)
    );
    daemon.handler.shutdown().await.unwrap();
}

/// The snapshot pins what every page serves. After each scan's first page, a held row is retired, one is
/// corrected, one is quarantined, and a newer row that holds the term is written. The scan of every page reads
/// its second page after those commits, and the settled scan read none after them; both hold the snapshot's five
/// rows. What the store has hidden since is then one read of the held rows at the tip, the same for both.
#[tokio::test]
async fn rows_changed_after_the_first_page_leave_both_scans_the_answer_of_the_snapshot() {
    let daemon = Daemon::start().await;
    daemon.commit_memories(&served_memories()).await;
    let mut every = Scan::new("paging", 5, usize::MAX, Stop::AtBound, RECEIVED_MS);
    let mut settled = Scan::new("paging", 5, usize::MAX, Stop::Settled, RECEIVED_MS);
    daemon.read_next(&mut every).await;
    daemon.read_next(&mut settled).await;
    assert!(settled.next_read().is_none());
    let (snapshot, _) = every.next_read().expect("the scan of every page reads on");
    let snapshot = snapshot.expect("the first page named its snapshot");

    let token = |index| json!({"object_id": object_id(index), "known_as_of": snapshot});
    let corrected = memory_spec(9001, "PROJECT_RULES", "note 8451 on paging, corrected");
    let written = memory_spec(9000, "PROJECT_RULES", "note 9000 on paging");
    daemon
        .commit(
            "after-the-first-page",
            vec![
                json!({"op": "retire_decision", "object_id": object_id(8448)}),
                json!({"op": "supersede_decision", "replaced_object_id": object_id(8451), "spec": corrected}),
                json!({"op": "disposition", "object_id": object_id(8452), "event": "quarantine"}),
                json!({"op": "insert_decision", "spec": written}),
            ],
            vec![token(8448), token(8451)],
        )
        .await;

    while every.next_read().is_some() {
        daemon.read_next(&mut every).await;
    }
    let (every, settled) = (every.answer(), settled.answer());
    let snapshot_five = [(1, 8448), (1, 8450), (1, 8451), (1, 8452), (1, 8453)];
    assert_eq!(held(&every), snapshot_five);
    assert_eq!(held(&settled), snapshot_five);
    assert_eq!((every.pages, settled.pages), (2, 1));

    let ids: Vec<&str> = settled
        .results
        .iter()
        .map(|hit| hit.object_id.as_str())
        .collect();
    let mut at_tip = read_request(&daemon.project, SESSION, "explicit_search", None);
    at_tip["object_ids"] = json!(ids);
    let at_tip: Page = serde_json::from_slice(&daemon.call(at_tip).await).unwrap();
    let served: Vec<&str> = at_tip
        .rows
        .iter()
        .map(|row| row.object.object_id.as_str())
        .collect();
    assert_eq!(served, [object_id(8450), object_id(8453)]);
    daemon.handler.shutdown().await.unwrap();
}
