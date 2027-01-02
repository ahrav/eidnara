//! Find's scan through the matching pages of `kernel.read`, against the scan of every row, on the fixture daemon: one
//! gateway sends what its scan asks for, the best rows of each page; one goes through a double of the seam that asks for
//! whole pages, every row that holds a term; and one through a double that drops the ask, so its scan
//! is served every row of the surface and counts the terms alone.

use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use portable_contract::{MAX_REVISION, REJECTED_APPROACH};
use portable_gateway::{CallFailed, Daemon as Seam, Gateway, Route, Rows, Unreachable, Wire};
use serde_json::{Value, json};

use super::find::find_request;
use super::read::supersede;
use super::sequences::Rng;
use super::{
    ALPHA_ROOT, BETA_ROOT, Daemon, after_last, bind_request, decoded, find, handle_of,
    insert_decision, start, whole_pages,
};

/// The most rows of one commit.
const COMMIT_ROWS: usize = 256;

/// The time limit of each call to the daemon here: the gateway's clock stands still, and a fixture daemon may take
/// longer over a page of every row than a Find's longest deadline.
const CALL_LIMIT: Duration = Duration::from_secs(120);

/// The words that another workspace's rows and the hidden rows hold.
const EVERY_WORD: &str = "fewterm endsterm noneterm everyterm trione tritwo trithree";

/// Pages of the surface by the commit and the object each was asked behind, `None` for the first.
type Pages = HashMap<Option<(u64, String)>, Vec<u8>>;

/// What the scan of one Find read: its pages, those of them that say rows follow and hold none, the rows it was
/// served, the count `ranked_at_most` of its first page, and behind that page the pages it asked for whole and the times it started again. It counts a scan that
/// sends an ask, for the best rows or for whole pages, and stays zero with
/// [`Asked::EveryRow`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Read {
    pub(super) pages: (usize, usize),
    pub(super) rows: usize,
    first_at_most: Option<u64>,
    again: (usize, usize),
}

/// What an [`Arm`] sends of a scan's ask.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Asked {
    /// The ask itself, for the best rows of each page.
    Ranked,
    /// The ask without `top` and `room`: each page holds every row of a term that it reads.
    Whole,
    /// No ask: each page holds every row of the surface.
    EveryRow,
}

/// A memory to write as the newest of `ws-alpha`, once, ahead of the page of a scan with that number, counted from one.
type Plant = Arc<Mutex<Option<(usize, Value)>>>;

/// The fixture daemon's seam. It counts the pages and the rows of a scan that sends an ask, and writes the [`Plant`] of
/// such a scan. With [`Asked::EveryRow`] it drops the
/// ask, and gives a truncated page, which then carries no `next`, the position of its last row; it keeps each page
/// of the surface, since the store stands still while a test asks.
struct Arm<'a> {
    wire: Wire,
    daemon: &'a Daemon,
    plant: Plant,
    pages: Asked,
    read: Arc<Mutex<Read>>,
    kept: Mutex<Pages>,
}

impl Seam for Arm<'_> {
    type Route = Route;

    async fn open(
        &self,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> Result<Route, Unreachable> {
        self.wire.open(root, session, principal).await
    }

    async fn read(
        &self,
        route: &Route,
        rows: Rows<'_>,
        _limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let (at, every_row) = match rows {
            Rows::Tip(_) => (None, Rows::Tip(None)),
            Rows::Next(next, _) => {
                let at = (next.created_commit_seq, next.object_id.clone());
                (Some(at), Rows::Next(next, None))
            }
            Rows::Objects { .. } => return self.wire.read(route, rows, CALL_LIMIT).await,
        };
        if self.pages != Asked::EveryRow {
            if let Rows::Next(next, Some(asked)) = rows {
                let mut read = self.read.lock().unwrap();
                match asked.best {
                    None => read.again.0 += 1,
                    Some(_) if next.created_commit_seq > next.as_of => read.again.1 += 1,
                    Some(_) => {}
                }
            }
            let rows = if self.pages == Asked::Whole {
                whole_pages(rows)
            } else {
                rows
            };
            let page = self.read.lock().unwrap().pages.0 + 1;
            let due = self.plant.lock().unwrap().take_if(|(at, _)| *at == page);
            if let Some((_, memory)) = due {
                self.daemon
                    .commit(Path::new(ALPHA_ROOT), "planted", vec![memory])
                    .await;
            }
            // The store is healthy, and the gateway would ask for a ranked page that failed once more and hide the failure.
            let body = self.wire.read(route, rows, CALL_LIMIT).await.unwrap();
            let page: Value = serde_json::from_slice(&body).unwrap();
            let rows = page["rows"].as_array().unwrap().len();
            let mut read = self.read.lock().unwrap();
            read.pages.0 += 1;
            if read.pages.0 == 1 {
                read.first_at_most = page["ranked_at_most"].as_u64();
            }
            read.pages.1 += usize::from(page["truncated"] == true && rows == 0);
            read.rows += rows;
            return Ok(body);
        }
        if let Some(page) = self.kept.lock().unwrap().get(&at) {
            return Ok(page.clone());
        }
        let body = self.wire.read(route, every_row, CALL_LIMIT).await?;
        let mut page: Value = serde_json::from_slice(&body).unwrap();
        if page["truncated"] == true {
            page["next"] = after_last(page["rows"].as_array().unwrap());
        }
        let page = serde_json::to_vec(&page).unwrap();
        self.kept.lock().unwrap().insert(at, page.clone());
        Ok(page)
    }

    async fn chain(
        &self,
        route: &Route,
        ids: &[&str],
        _limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.wire.chain(route, ids, CALL_LIMIT).await
    }
}

/// A gateway bound to `ws-alpha` through an [`Arm`], and what its latest scan read.
pub(super) struct Asker<'a> {
    gateway: Gateway<Arm<'a>>,
    handle: String,
    plant: Plant,
    read: Arc<Mutex<Read>>,
}

impl<'a> Asker<'a> {
    /// A gateway whose scan reads every row of the surface with `every_row`, and else whole pages of the rows that hold
    /// a term.
    pub(super) async fn bound(daemon: &'a Daemon, every_row: bool, scan_bound: usize) -> Self {
        let pages = if every_row {
            Asked::EveryRow
        } else {
            Asked::Whole
        };
        Self::asking(daemon, pages, scan_bound, 1).await
    }

    /// A gateway whose scan sends its ask as it stands.
    pub(super) async fn ranked(daemon: &'a Daemon, scan_bound: usize) -> Self {
        Self::asking(daemon, Asked::Ranked, scan_bound, 1).await
    }

    /// A gateway bound at `version` whose scan sends what `pages` says of its ask.
    async fn asking(daemon: &'a Daemon, pages: Asked, scan_bound: usize, version: u32) -> Self {
        let read = Arc::<Mutex<Read>>::default();
        let plant = Plant::default();
        let seam = Arm {
            wire: Wire::at(&daemon.fixture.connection_file()),
            daemon,
            plant: Arc::clone(&plant),
            pages,
            read: Arc::clone(&read),
            kept: Mutex::default(),
        };
        let mut gateway = Gateway::with_daemon(daemon.config(), seam)
            .with_scan_bound(scan_bound)
            .with_clock(start);
        let request = bind_request("b-1", &[version], "ws-alpha", "p-1");
        let handle = handle_of(&gateway.bind(&request).await);
        Self {
            gateway,
            handle,
            plant,
            read,
        }
    }

    /// The answer of a Find for `query` at `limit`, and what its scan read.
    pub(super) async fn find(&self, query: &str, limit: u32) -> (Value, Read) {
        let (answer, read) = self.find_bytes(query, limit).await;
        (decoded(&answer), read)
    }

    pub(super) async fn find_bytes(&self, query: &str, limit: u32) -> (Vec<u8>, Read) {
        *self.read.lock().unwrap() = Read::default();
        let request = find_request(&self.handle, query, limit);
        let answer = find(&self.gateway, &request).await;
        let read = *self.read.lock().unwrap();
        (answer, read)
    }
}

fn answer(keys: impl IntoIterator<Item = usize>, report: Value) -> Value {
    let results: Vec<Value> = keys
        .into_iter()
        .map(|index| json!({"source": "memory", "key": key(index), "revision": 1, "label": "inferred"}))
        .collect();
    json!({"request_id": "f-1", "results": results, "sources": [report]})
}

fn complete() -> Value {
    json!({"source": "memory", "outcome": "complete", "freshness": "current"})
}

fn scan_bound() -> Value {
    json!({"source": "memory", "outcome": "partial", "gap": "scan_bound", "freshness": "current"})
}

/// The object id of the memory `index`, which is its key.
pub(super) fn key(index: usize) -> String {
    format!("alpha-{index:05}")
}

/// Writes the memories `indexes` in `ws-alpha`, `per_commit` to a commit, each with the text `text` gives it. Of two
/// memories the one of the later commit is served and ranked first, and inside a commit the one of the lower index.
pub(super) async fn memories(
    daemon: &Daemon,
    indexes: std::ops::Range<usize>,
    per_commit: usize,
    text: impl Fn(usize) -> String,
) {
    let end = indexes.end;
    for first in indexes.step_by(per_commit) {
        let operations = (first..end.min(first + per_commit))
            .map(|index| insert_decision(&key(index), &text(index), json!({})))
            .collect();
        let name = format!("memories-{first}");
        daemon
            .commit(Path::new(ALPHA_ROOT), &name, operations)
            .await;
    }
}

/// The rows no answer holds: 64 of another workspace, 64 observations of the memory domain in `ws-alpha` itself, and
/// there a secret memory and a rejected one, each of every word; and an expired rejected approach, which the daemon
/// serves and the gateway leaves out, so it holds neither `fewterm` nor `noneterm` and the first page for either holds
/// no row. They are the newest rows of the store, so one that reached an answer would lead it.
async fn rows_outside_every_answer(daemon: &Daemon) {
    let alpha = Path::new(ALPHA_ROOT);
    let foreign = (0..64)
        .map(|index| insert_decision(&format!("beta-{index:05}"), EVERY_WORD, json!({})))
        .collect();
    daemon
        .commit(Path::new(BETA_ROOT), "foreign", foreign)
        .await;
    let observations = (0..64)
        .map(|index| {
            json!({"op": "insert_observation", "spec": {
                "observation_id": format!("observation-{index}"),
                "object_id": format!("observed-{index}"),
                "domain_id": "memory",
                "observation_kind": "code_present",
                "payload": {"summary": EVERY_WORD, "classification": "code_present"},
                "observed_at": 1,
                "dependencies": [],
                "source_id": "eidnara_memory",
                "source_revision": 1,
            }})
        })
        .collect();
    daemon.commit(alpha, "observations", observations).await;
    let lapsed = "Trigger: endsterm everyterm trione tritwo trithree\nRejected strategy: none\n\
                  Rejection reason: none\nExpires at: 1";
    let hidden = vec![
        insert_decision("alpha-secret", EVERY_WORD, json!({"sensitivity": "secret"})),
        insert_decision("alpha-doomed", EVERY_WORD, json!({})),
        insert_decision(
            "alpha-lapsed",
            lapsed,
            json!({"decision_kind": REJECTED_APPROACH}),
        ),
    ];
    daemon.commit(alpha, "hidden", hidden).await;
    let reject =
        json!({"op": "disposition", "object_id": "alpha-doomed", "event": "explicit_reject"});
    let disposed = daemon.commit(alpha, "reject", vec![reject]).await;
    assert_eq!(
        disposed["dispositions"][0]["disposition"], "rejected",
        "{disposed}"
    );
}

/// F1, FD1, I2: a Find answers the same through the pages its scan asks for, and through whole ones, as through every
/// row of the surface, at
/// four limits, for a query the three oldest memories hold, one the oldest and the newest hold, one no memory holds,
/// one every memory holds and one of three terms no memory holds together. The store holds more memories than one
/// call of the daemon tests, so the first page for the oldest three, and the one for no memory, says that rows follow
/// and holds none, and the scan reads on behind it; and behind that call's cut stand more bytes than a page of every row holds. Eight answers are worked by hand from
/// the texts: a memory of more terms leads, then the newer commit, then the lower index. One of them is at limit 32:
/// both arms rank and cut through the one gateway, so a cut that is short in both agrees with itself, and the three
/// keys of the other answers do not reach it.
#[tokio::test]
async fn a_find_through_matching_pages_answers_as_a_scan_of_every_row() {
    const FEW: usize = 3;
    const LARGE: usize = 19;
    const COUNT: usize = FEW + LARGE + 36 * COMMIT_ROWS;
    let text = |index: usize| {
        let mut text = format!("note {index:05} everyterm");
        if index < FEW {
            text.push_str(" fewterm");
        }
        if index == 0 || index == COUNT - 1 {
            text.push_str(" endsterm");
        }
        text.push_str([" trione", " tritwo", " trithree", ""][index % 4]);
        text
    };
    let daemon = Daemon::start().await;
    memories(&daemon, 0..FEW, FEW, text).await;
    // One field of 480 KiB each, in commits of their own: together they pass the 8 MiB of one page.
    memories(&daemon, FEW..FEW + LARGE, 1, |index| {
        format!("{} {}", text(index), "z".repeat(480 * 1024))
    })
    .await;
    memories(&daemon, FEW + LARGE..COUNT, COMMIT_ROWS, text).await;
    rows_outside_every_answer(&daemon).await;

    let asking = Asker::bound(&daemon, false, usize::MAX).await;
    let every_row = Asker::bound(&daemon, true, usize::MAX).await;
    let ranked = Asker::ranked(&daemon, usize::MAX).await;
    let three = "trione tritwo trithree";
    for query in ["fewterm", "endsterm", "noneterm", "everyterm", three] {
        for limit in [1, 3, 10, 32] {
            let (found, _) = asking.find(query, limit).await;
            let (expected, _) = every_row.find(query, limit).await;
            assert_eq!(found, expected, "{query:?} at limit {limit}");
            let (found, _) = ranked.find(query, limit).await;
            assert_eq!(found, expected, "ranked, {query:?} at limit {limit}");
        }
    }

    // The rows a scan to the store's end is served. Three of each four memories hold one of the three terms, 9,238
    // less 2,309, and the lapsed approach holds all three: whole pages serve those 6,930. A ranked page serves its best
    // three and ends where its walk ends, behind at most 8,192 decisions in whole commits. The first holds the lapsed
    // approach, which is no result, so the scan asks that page again whole, 512 rows down to the memory 8,638. Behind it
    // stand 8,557 decisions: a walk takes the 87 left of that commit and 31 commits of 256, and another the last 534.
    // And a scan stops at a ranked page that left rows out: the newest three memories settle `note`, which each holds.
    let (_, read) = asking.find(three, 3).await;
    assert_eq!(read.rows, 6_930);
    let (_, read) = ranked.find(three, 3).await;
    assert_eq!((read.pages, read.rows), ((4, 0), 3 + 512 + 3 + 3));
    let (_, read) = ranked.find("note", 3).await;
    assert_eq!((read.pages, read.rows), ((1, 0), 3));

    // The newest commit holds the memories 8,982 to 9,237, and 8,983 is the first of them with none of the three.
    for (query, limit, keys, pages) in [
        ("fewterm", 32, vec![0, 1, 2], (2, 1)),
        ("fewterm", 1, vec![0], (2, 1)),
        // The first call ends before the commit of the memories 1,046 to 1,301, and its first row holds the term.
        ("01046", 10, vec![1_046], (2, 1)),
        ("endsterm", 10, vec![9_237, 0], (2, 0)),
        ("noneterm", 10, vec![], (2, 1)),
        ("everyterm", 3, vec![8_982, 8_983, 8_984], (1, 0)),
        ("everyterm", 32, (8_982..=9_013).collect(), (1, 0)),
        (three, 3, vec![8_982, 8_984, 8_985], (5, 0)),
    ] {
        let (found, read) = asking.find(query, limit).await;
        assert_eq!(
            found,
            answer(keys, complete()),
            "{query:?} at limit {limit}"
        );
        assert_eq!(read.pages, pages, "{query:?} at limit {limit}");
    }
}

/// The scan bound counts the memories that hold a term of the query. Of 300 memories under a
/// bound of 100, the three oldest hold `fewterm`: the scan answers them `complete`, where the scan of every row stops
/// at its bound with none. `halfterm` stands in every second memory and `rareterm` in the memory 150: both scans stop
/// at the bound, and the scan of the served rows has ranked the newest 200 memories and leads with 150, which the
/// scan of every row, over the newest 100, does not reach.
#[tokio::test]
async fn the_scan_bound_counts_the_memories_that_hold_a_term() {
    let daemon = Daemon::start().await;
    memories(&daemon, 0..300, 10, |index| {
        let mut text = format!("note {index:05}");
        if index < 3 {
            text.push_str(" fewterm");
        }
        if index % 2 == 0 {
            text.push_str(" halfterm");
        }
        if index == 150 {
            text.push_str(" rareterm");
        }
        text
    })
    .await;
    let asking = Asker::bound(&daemon, false, 100).await;
    let every_row = Asker::bound(&daemon, true, 100).await;
    let few = asking.find("fewterm", 10).await.0;
    assert_eq!(few, answer([0, 1, 2], complete()));
    let few = every_row.find("fewterm", 10).await.0;
    assert_eq!(few, answer([], scan_bound()));
    let half = asking.find("halfterm rareterm", 2).await.0;
    assert_eq!(half, answer([150, 290], scan_bound()));
    let half = every_row.find("halfterm rareterm", 2).await.0;
    assert_eq!(half, answer([290, 292], scan_bound()));
    let ranked = Asker::ranked(&daemon, 100).await;
    let few = ranked.find("fewterm", 10).await.0;
    assert_eq!(few, answer([0, 1, 2], complete()));
    let (half, read) = ranked.find("halfterm rareterm", 2).await;
    assert_eq!(half, answer([150, 290], scan_bound()));
    assert_eq!((read.pages, read.rows), ((2, 0), 2 + 150));
}

/// Two walks of a scan for `halfterm rareterm`: 30 memories of `halfterm` in the oldest commit, of which the memories
/// 19 and 20 hold `rareterm` too; 8,192 memories of neither word in 32 commits, so the first page's walk ends ahead of
/// the oldest commit; and 60 memories of `halfterm` in the newest commit, each with the members `newest` gives it.
async fn two_walks(daemon: &Daemon, newest: impl Fn(usize) -> Value) {
    let alpha = Path::new(ALPHA_ROOT);
    let old = (0..30)
        .map(|index| {
            let rare = if [19, 20].contains(&index) {
                " rareterm"
            } else {
                ""
            };
            let text = format!("old {index:02} halfterm{rare}");
            insert_decision(&format!("alpha-old-{index:02}"), &text, json!({}))
        })
        .collect();
    daemon.commit(alpha, "old", old).await;
    memories(daemon, 0..32 * COMMIT_ROWS, COMMIT_ROWS, |_| {
        "a filler of neither word".to_owned()
    })
    .await;
    let new = (0..60)
        .map(|index| {
            let text = format!("new {index:02} halfterm");
            insert_decision(&format!("alpha-new-{index:02}"), &text, newest(index))
        })
        .collect();
    daemon.commit(alpha, "new", new).await;
}

/// Takes the admission of each of the memories `ids` of `ws-alpha`, so that the surface hides it and a page's walk
/// keeps it where it holds a term. The daemon admits each memory it takes in, so the rows are taken from the store
/// itself.
pub(super) fn take_admissions(daemon: &Daemon, ids: impl Iterator<Item = String>) {
    let mut store = rusqlite::Connection::open(daemon.kernel_file()).unwrap();
    let taking = store.transaction().unwrap();
    for id in ids {
        let take = "DELETE FROM admission_decisions WHERE subject_object_id=?1";
        assert_eq!(taking.execute(take, [&id]), Ok(1), "{id}");
    }
    taking.commit().unwrap();
}

/// More secret memories than one walk tests stand between two served ones, and every one of them holds the query's word. A
/// Find reads one page, whichever it asks for, holds the two and is complete. Rejects a walk that hidden memories end: the
/// Find then reads a second page behind one of the newest memory alone, and how many it reads tells how many there are.
#[tokio::test]
async fn a_find_goes_past_any_number_of_secret_memories_in_one_page() {
    const COMMITS: usize = 33;
    let daemon = Daemon::start().await;
    memories(&daemon, 0..1, 1, |_| "a lantern".to_owned()).await;
    for commit in 0..COMMITS {
        let secret = (0..COMMIT_ROWS)
            .map(|row| {
                let id = format!("alpha-secret-{commit}-{row}");
                insert_decision(&id, "a lantern", json!({"sensitivity": "secret"}))
            })
            .collect();
        let name = format!("secret-{commit}");
        daemon.commit(Path::new(ALPHA_ROOT), &name, secret).await;
    }
    memories(&daemon, 1..2, 1, |_| "a lantern".to_owned()).await;
    let whole = Asker::bound(&daemon, false, usize::MAX).await;
    for asker in [whole, Asker::ranked(&daemon, usize::MAX).await] {
        let (found, read) = asker.find("lantern", 8).await;
        assert_eq!(found, answer([1, 0], complete()));
        assert_eq!((read.pages, read.rows), ((1, 0), 2));
    }
}

/// [`two_walks`] with no admission for each third of the newest memories.
async fn two_walks_with_hidden_candidates(daemon: &Daemon) {
    two_walks(daemon, |_| json!({})).await;
    let hidden = (2..60).step_by(3);
    take_admissions(daemon, hidden.map(|index| format!("alpha-new-{index:02}")));
}

/// G2: a hidden record moves no stop of a ranked scan. Of the 60 newest memories 40 are served, so under a bound of 60
/// a scan counts those and the memories 0 to 19 of the oldest commit, and stops at its memory 20: the memory 19 leads,
/// of both terms, and the newest served memory follows. The first page's 60 decisions fit its room of 60, so it answers
/// their number for its count, and no room is left for the second page's 30. A scan that stopped there would rank no
/// memory of the oldest commit. This one starts again and counts, 40 and then 30, past the bound, and reads the second
/// page whole: five pages.
#[tokio::test]
async fn hidden_candidates_of_a_ranked_page_move_no_stop_at_the_scan_bound() {
    let daemon = Daemon::start().await;
    two_walks_with_hidden_candidates(&daemon).await;
    let expected = ranked_as(&["alpha-old-19", "alpha-new-00"], scan_bound());
    for (asker, pages, first_at_most) in [
        (Asker::bound(&daemon, false, 60).await, (2, 0), None),
        (Asker::ranked(&daemon, 60).await, (5, 0), Some(60)),
    ] {
        let (found, read) = asker.find("halfterm rareterm", 2).await;
        assert_eq!((found, read.pages), (expected.clone(), pages));
        assert_eq!(read.first_at_most, first_at_most);
    }
}

/// G2: the daemon's count and the gateway's judge a row alike. The store of the test above, where the 20 that no scan
/// counts are of three kinds: 7 secret, which the surface hides; 7 of a revision past the contract's, which it serves
/// and the gateway passes over; and 6 the user rejected. On top stand 64 memories of another workspace, of both terms.
/// The answer is the one worked out there. A page that counted each row its surface serves would count 47 of the newest
/// commit, and the scan would stop 7 rows sooner, ahead of the memory 19.
#[tokio::test]
async fn rows_no_scan_counts_move_no_stop_of_a_ranked_scan() {
    let daemon = Daemon::start().await;
    two_walks(&daemon, |index| match index % 9 {
        2 => json!({"sensitivity": "secret"}),
        5 => json!({"source_revision": MAX_REVISION + 2}),
        _ => json!({}),
    })
    .await;
    let rejected = (8..60)
        .step_by(9)
        .map(|index| {
            let id = format!("alpha-new-{index:02}");
            json!({"op": "disposition", "object_id": id, "event": "explicit_reject"})
        })
        .collect();
    let disposed = daemon
        .commit(Path::new(ALPHA_ROOT), "reject", rejected)
        .await;
    let dispositions = disposed["dispositions"].as_array().unwrap();
    assert_eq!(dispositions.len(), 6);
    assert!(
        dispositions
            .iter()
            .all(|one| one["disposition"] == "rejected")
    );
    let foreign = (0..64)
        .map(|index| insert_decision(&format!("beta-{index:05}"), "halfterm rareterm", json!({})))
        .collect();
    daemon
        .commit(Path::new(BETA_ROOT), "foreign", foreign)
        .await;

    let expected = ranked_as(&["alpha-old-19", "alpha-new-00"], scan_bound());
    for (asker, pages) in [
        (Asker::bound(&daemon, false, 60).await, (2, 0)),
        (Asker::ranked(&daemon, 60).await, (5, 0)),
    ] {
        let (found, read) = asker.find("halfterm rareterm", 2).await;
        assert_eq!((found, read.pages), (expected.clone(), pages));
    }
}

/// G3: a scan that starts again to count stays at the snapshot of its first pass. On [`two_walks`] with a third of the
/// newest memories hidden, under a bound of 60, the ranked scan starts again at its third read. A memory of both terms
/// written ahead of that read would lead the answer of a scan at the tip. The next Find counts it and stops one row
/// sooner, at the memory 19 of the oldest commit.
#[tokio::test]
async fn a_scan_that_starts_again_reads_the_snapshot_of_its_first_pass() {
    let daemon = Daemon::start().await;
    two_walks_with_hidden_candidates(&daemon).await;
    let asker = Asker::ranked(&daemon, 60).await;
    let both = "halfterm rareterm";
    let planted = insert_decision("alpha-planted", both, json!({}));
    *asker.plant.lock().unwrap() = Some((3, planted));
    let (during, read) = asker.find(both, 2).await;
    assert_eq!(
        during,
        ranked_as(&["alpha-old-19", "alpha-new-00"], scan_bound())
    );
    assert_eq!((read.pages, read.first_at_most), ((5, 0), Some(60)));
    let (behind, _) = asker.find(both, 2).await;
    assert_eq!(
        behind,
        ranked_as(&["alpha-planted", "alpha-new-00"], scan_bound())
    );
}

/// G3: a first page that is asked again whole is read at the snapshot of its ranked one, for each cause to ask again.
/// Five memories of one commit each under a bound of three: the ranked page counts five, past the bound. And under no
/// bound five with an expired approach on top, which the ranked page holds for one of its best two and the scan leaves
/// out. A memory written between the two reads would lead the answer of a scan at the tip, as it leads the next Find's.
#[tokio::test]
async fn a_first_page_asked_again_whole_reads_the_snapshot_of_its_ranked_one() {
    let lapsed =
        "Trigger: pageterm\nRejected strategy: none\nRejection reason: none\nExpires at: 1";
    for (scan_bound, expired) in [(3, false), (usize::MAX, true)] {
        let daemon = Daemon::start().await;
        memories(&daemon, 0..5, 1, |_| "pageterm".to_owned()).await;
        if expired {
            let kind = json!({"decision_kind": REJECTED_APPROACH});
            let lapsed = insert_decision("alpha-lapsed", lapsed, kind);
            daemon
                .commit(Path::new(ALPHA_ROOT), "lapsed", vec![lapsed])
                .await;
        }
        let asker = Asker::ranked(&daemon, scan_bound).await;
        let planted = insert_decision("alpha-planted", "pageterm", json!({}));
        *asker.plant.lock().unwrap() = Some((2, planted));
        let (during, read) = asker.find("pageterm", 2).await;
        assert_eq!(during, answer([4, 3], complete()), "{expired}");
        assert_eq!(read.pages, (2, 0), "{expired}");
        let (behind, _) = asker.find("pageterm", 2).await;
        let results = behind["results"].as_array().unwrap();
        assert_eq!(results[0]["key"], "alpha-planted", "{behind}");
        assert_eq!(results[1]["key"], key(4), "{behind}");
    }
}

/// G1: where the daemon cannot rank a page ahead of its reads, the scan reads the page it answers in its place. In one
/// store the oldest of 701 memories has two texts of 300 KiB, so its stored size does not say whether a scan counts
/// it, and a bound of 600 has the page ask. In the other the 18 best of 718 weigh 480 KiB each, more than one read by
/// id takes. Both kinds of scan are served the same rows, more than the limit of one ranked page for each page read.
#[tokio::test]
async fn a_page_the_daemon_does_not_rank_answers_as_a_whole_page() {
    let daemon = Daemon::start().await;
    let long = "z".repeat(300 * 1024);
    let payload = json!({"summary": format!("pageterm {long}"), "rationale": long});
    let two_long = insert_decision(&key(0), "", json!({"payload": payload}));
    daemon
        .commit(Path::new(ALPHA_ROOT), "two-long", vec![two_long])
        .await;
    memories(&daemon, 1..701, COMMIT_ROWS, |_| "pageterm".to_owned()).await;
    same_rows(&daemon, 600, "pageterm", 3).await;

    let daemon = Daemon::start().await;
    memories(&daemon, 0..18, 1, |_| {
        format!("pageterm bestterm {}", "z".repeat(480 * 1024))
    })
    .await;
    memories(&daemon, 18..718, COMMIT_ROWS, |_| "pageterm".to_owned()).await;
    same_rows(&daemon, usize::MAX, "pageterm bestterm", 32).await;
}

/// Writes `memories` in `ws-alpha`, oldest first, each in a commit of its own: an object id, a summary and a rationale.
async fn texts(daemon: &Daemon, memories: &[(&str, &str, &str)]) {
    for (id, summary, rationale) in memories {
        let payload = json!({"payload": {"summary": summary, "rationale": rationale}});
        let memory = insert_decision(id, "", payload);
        daemon.commit(Path::new(ALPHA_ROOT), id, vec![memory]).await;
    }
}

/// The answer of a Find with the results `keys`, in rank order.
fn ranked_as(keys: &[&str], report: Value) -> Value {
    let result = |key| json!({"source": "memory", "key": key, "revision": 1, "label": "inferred"});
    let results: Vec<Value> = keys.iter().map(result).collect();
    json!({"request_id": "f-1", "results": results, "sources": [report]})
}

/// G1: a capture's record ranks by what was said in it, on a ranked page as through whole ones. Oldest first: a record
/// whose lead and quotation hold the three terms, one of them spelled with a letter's code, so its stored text holds
/// two; a plain memory of two; and a record whose quotation holds one and whose session's id is the other two. By what
/// was said they lead in that order; by the stored texts, of two, two and three terms, in the reverse one. A page that
/// ranks by the stored texts holds other rows at limits 1 and 2, and a gateway that does puts its rows in another order.
#[tokio::test]
async fn a_captures_record_ranks_by_what_was_said_in_it_through_ranked_pages() {
    let daemon = Daemon::start().await;
    let said = r#"{"source":"memory_capture","lead":"kilnterm","quote":"gateterm y\u0061rdterm"}"#;
    let named = r#"{"source":"memory_capture","session":"gateterm yardterm","quote":"kilnterm"}"#;
    let memories = [
        ("alpha-said", "a note", said),
        ("alpha-plain", "gateterm yardterm", ""),
        ("alpha-named", "a note", named),
    ];
    texts(&daemon, &memories).await;
    let whole = Asker::bound(&daemon, false, usize::MAX).await;
    let ranked = Asker::ranked(&daemon, usize::MAX).await;
    let query = "kilnterm gateterm yardterm";
    for limit in [1, 2, 3] {
        let order = ["alpha-said", "alpha-plain", "alpha-named"];
        let expected = ranked_as(&order[..limit as usize], complete());
        for (asker, rows) in [(&whole, 3), (&ranked, limit as usize)] {
            let (found, read) = asker.find(query, limit).await;
            assert_eq!(found, expected, "limit {limit}, {rows} rows");
            assert_eq!((read.pages, read.rows), ((1, 0), rows), "limit {limit}");
        }
    }
}

/// G1, G2: a capture's record that holds a term in its own words alone, in its session's id or in a member's name, is
/// counted, stands behind every row that holds one, and is no result. It is the newest of four rows; the others are
/// plain memories of the word, and the oldest holds `rareterm` too. At limits 2 and 3 a ranked page leaves it out, so
/// no page is asked again. Under a bound of three it takes a place: a scan stops ahead of the oldest memory and leads
/// with the newest plain one. Under a bound of four the oldest leads. A page or a gateway that leaves the record out of
/// its count reaches the oldest memory under a bound of three, and a page that ranks the record by its stored text
/// holds it at limits 2 and 3.
#[tokio::test]
async fn a_record_of_a_term_in_its_own_words_alone_is_counted_last_and_no_result() {
    let daemon = Daemon::start().await;
    let record = r#"{"source":"memory_capture","session":"duskmarten","quote":"Shut the gate."}"#;
    let memories = [
        ("alpha-rare", "duskmarten quote rareterm", ""),
        ("alpha-older", "duskmarten quote", ""),
        ("alpha-newer", "duskmarten quote", ""),
        ("alpha-record", "a note", record),
    ];
    texts(&daemon, &memories).await;
    let order = ["alpha-rare", "alpha-newer", "alpha-older"];
    for (bound, limit, keys, report, pages, rows) in [
        (usize::MAX, 2, &order[..2], complete(), 1, 2),
        (usize::MAX, 3, &order[..], complete(), 1, 3),
        (usize::MAX, 32, &order[..], complete(), 1, 4),
        (3, 1, &order[1..2], scan_bound(), 2, 1 + 4),
        (4, 1, &order[..1], complete(), 1, 1),
    ] {
        let whole = Asker::bound(&daemon, false, bound).await;
        let ranked = Asker::ranked(&daemon, bound).await;
        for word in ["duskmarten", "quote"] {
            let query = format!("{word} rareterm");
            let case = format!("{query:?} at limit {limit} under a bound of {bound}");
            let expected = ranked_as(keys, report.clone());
            assert_eq!(whole.find(&query, limit).await.0, expected, "whole, {case}");
            let (found, read) = ranked.find(&query, limit).await;
            assert_eq!(found, expected, "ranked, {case}");
            assert_eq!((read.pages, read.rows), ((pages, 0), rows), "{case}");
        }
    }
}

/// G1: a memory whose stored text holds a secret that this build masks, as an older build left it, ranks by the text it
/// is served with, on a ranked page as through whole ones. The secret holds `innerterm` and `bothterm`, and `outerterm`
/// and `bothterm` stand beside it too. By the served text the memory holds one term of each query but `innerterm`, of
/// which it is no result, and by the stored text two of each query of two. Beside it stand three clean memories of one
/// term each, so where it is the oldest it comes last. A ranked page that orders it by the stored text leads with it at
/// limit 1 and holds it in place of a clean memory at limit 2, for both queries of two terms.
#[tokio::test]
async fn a_memory_with_a_masked_secret_ranks_by_its_served_text_through_ranked_pages() {
    let secret = ["Zx9", "!innerterm-bothterm7"].concat();
    let stored = format!("outerterm bothterm GPG_PASSPHRASE={secret} set");
    let served = "outerterm bothterm GPG_PASSPHRASE=<REDACTED:password> set";
    let clean = [
        ("alpha-outer", "outerterm", ""),
        ("alpha-inner", "innerterm", ""),
        ("alpha-both", "bothterm", ""),
    ];
    let mut wrong = Vec::new();
    for oldest in [true, false] {
        let daemon = Daemon::start().await;
        let mut memories = clean.to_vec();
        memories.insert(if oldest { 0 } else { 3 }, ("alpha-old", "", ""));
        texts(&daemon, &memories).await;
        // The daemon masks what it takes in, so the text is written into the store itself.
        let store = (daemon.fixture.root()).join("eidnara/context/kernel/kernel.sqlite");
        let store = rusqlite::Connection::open(store).unwrap();
        let payload = json!({"summary": stored, "rationale": ""}).to_string();
        let write = "UPDATE decisions SET decision_payload=?1 WHERE object_id='alpha-old'";
        assert_eq!(store.execute(write, [payload.as_bytes()]).unwrap(), 1);
        let row = daemon.row(Path::new(ALPHA_ROOT), "alpha-old").await;
        assert_eq!(row.unwrap()["decision"]["payload"]["summary"], served);

        let whole = Asker::bound(&daemon, false, usize::MAX).await;
        let ranked = Asker::ranked(&daemon, usize::MAX).await;
        for (query, beside, with_old) in [
            ("outerterm", &["alpha-outer"][..], true),
            ("innerterm", &["alpha-inner"], false),
            ("bothterm", &["alpha-both"], true),
            ("bothterm innerterm", &["alpha-both", "alpha-inner"], true),
            ("outerterm innerterm", &["alpha-inner", "alpha-outer"], true),
        ] {
            let mut order = beside.to_vec();
            if with_old {
                order.insert(if oldest { order.len() } else { 0 }, "alpha-old");
            }
            for limit in [1, 2, 3, 32] {
                let case = format!("{query:?} at limit {limit}, oldest: {oldest}");
                let (expected, _) = whole.find_bytes(query, limit).await;
                let best = &order[..order.len().min(limit as usize)];
                assert_eq!(decoded(&expected), ranked_as(best, complete()), "{case}");
                if ranked.find_bytes(query, limit).await.0 != expected {
                    wrong.push(case);
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Holds a ranked scan to the answer of a scan of whole pages and to the rows it is served.
async fn same_rows(daemon: &Daemon, scan_bound: usize, query: &str, limit: u32) {
    let whole = Asker::bound(daemon, false, scan_bound).await;
    let ranked = Asker::ranked(daemon, scan_bound).await;
    let (expected, whole) = whole.find(query, limit).await;
    let (found, ranked) = ranked.find(query, limit).await;
    assert_eq!(found, expected, "{query:?}");
    assert_eq!(ranked.rows, whole.rows, "{query:?}");
    assert!(ranked.rows > ranked.pages.0 * limit as usize, "{query:?}");
}

/// `least` to `most` words: one in three is one of eight stop words, one in twelve one of four others, and the rest are
/// of 4,000 words of which the low numbers are the frequent ones and the high ones stand in a few memories.
fn words(rng: &mut Rng, least: usize, most: usize) -> String {
    const COMMON: [&str; 12] = [
        "the", "to", "is", "of", "in", "and", "for", "it", "we", "should", "avoid", "module",
    ];
    let count = least + rng.below(most - least + 1);
    let words: Vec<String> = (0..count)
        .map(|_| match rng.below(96) {
            stop @ ..32 => COMMON[stop / 4].to_owned(),
            common @ 32..40 => COMMON[common / 2 - 8].to_owned(),
            _ => format!("w{:04}", rng.below(4_000) * rng.below(4_000) / 4_000),
        })
        .collect();
    words.join(" ")
}

/// G1, G2: a Find through ranked pages answers byte for byte as a scan of whole pages on the same daemon, for generated
/// queries of 1 to 6 words at four limits, each fourth under a scan bound of 80. The store holds 9,216 generated
/// memories, of which one walk tests no more than 8,192, also without the secret ones, and each seventh is hidden and, of the others, each eleventh has a
/// revision past the contract's; and 64 of another workspace. Of the hidden ones every second is secret, whose text no
/// walk tests, and the others have no admission, so a walk keeps those that hold a term. The counts at the end say that
/// the queries reached what they are for: answers at their limit and below it, stops at the scan bound, pages asked again
/// whole, scans that started again, and scans that were served fewer rows. A page is asked again here where the bound
/// falls among the rows it left out. No row is an expired approach, for which one is asked again too, as
/// [`a_first_page_asked_again_whole_reads_the_snapshot_of_its_ranked_one`] holds, nor a capture's record.
#[tokio::test]
async fn generated_queries_answer_through_ranked_pages_as_through_whole_pages() {
    const QUERIES: usize = 400;
    const COMMITS: usize = 36;
    let mut rng = Rng(1_602);
    let daemon = Daemon::start().await;
    for commit in 0..COMMITS {
        let operations = (0..COMMIT_ROWS)
            .map(|row| {
                let index = commit * COMMIT_ROWS + row;
                let extra = match (index % 14, index % 11) {
                    (3, _) => json!({"sensitivity": "secret"}),
                    // Hidden for want of an admission, which is taken below.
                    (10, _) => json!({}),
                    (_, 5) => json!({"source_revision": MAX_REVISION + 2}),
                    _ => json!({}),
                };
                insert_decision(&key(index), &words(&mut rng, 6, 14), extra)
            })
            .collect();
        let name = format!("generated-{commit}");
        daemon
            .commit(Path::new(ALPHA_ROOT), &name, operations)
            .await;
    }
    let foreign = (0..64)
        .map(|index| {
            insert_decision(
                &format!("beta-{index:05}"),
                &words(&mut rng, 6, 14),
                json!({}),
            )
        })
        .collect();
    daemon
        .commit(Path::new(BETA_ROOT), "foreign", foreign)
        .await;
    take_admissions(&daemon, (10..COMMITS * COMMIT_ROWS).step_by(14).map(key));

    let mut askers = Vec::new();
    for scan_bound in [usize::MAX, 80] {
        let whole = Asker::bound(&daemon, false, scan_bound).await;
        askers.push((whole, Asker::ranked(&daemon, scan_bound).await));
    }
    let (mut full, mut short, mut stopped, mut served) = (0, 0, 0, (0, 0));
    let (mut whole_again, mut started_again) = (0, 0);
    for number in 0..QUERIES {
        let query = words(&mut rng, 1, 6);
        let limit = [1, 3, 10, 32][rng.below(4)];
        let (whole, ranked) = &askers[usize::from(number % 4 == 3)];
        let ((expected, all), (found, best)) = tokio::join!(
            whole.find_bytes(&query, limit),
            ranked.find_bytes(&query, limit)
        );
        served.0 += all.rows;
        served.1 += best.rows;
        whole_again += best.again.0;
        started_again += best.again.1;
        assert!(
            found == expected,
            "query {number}, {query:?} at limit {limit}"
        );
        let expected = decoded(&expected);
        let results = expected["results"].as_array().unwrap().len();
        full += usize::from(results == limit as usize);
        short += usize::from(results < limit as usize);
        stopped += usize::from(expected["sources"][0]["gap"] == "scan_bound");
    }
    let reached = [full, short, stopped, whole_again, started_again];
    assert!(reached.iter().all(|count| *count > 0), "{reached:?}");
    assert!(served.1 < served.0 / 2, "rows served: {served:?}");
}

/// A Find of version 2 on the fixture daemon orders the heads of one commit's corrections by their keys. Three memories
/// are corrected by one plan, and the head of the least key has the greatest object id. A page at limit 1 holds two of
/// the three heads and not that one, so the scan asks it again whole; at limit 2 a page holds all three. Version 1 takes
/// the head of the least object id, and asks nothing again.
#[tokio::test]
async fn heads_of_one_plan_come_in_the_order_of_their_keys() {
    let daemon = Daemon::start().await;
    let alpha = Path::new(ALPHA_ROOT);
    let pairs = [
        ("key-a", "head-z"),
        ("key-b", "head-y"),
        ("key-c", "head-x"),
    ];
    let first =
        pairs.map(|(key, _)| insert_decision(key, "planterm", json!({"source_revision": 1})));
    daemon.commit(alpha, "first", first.to_vec()).await;
    let corrections = pairs.map(|(key, head)| supersede(key, head, "planterm", 2));
    daemon
        .commit(alpha, "corrected", corrections.to_vec())
        .await;
    for (version, limit, keys, again) in [
        (2, 1, &["key-a"][..], 1),
        (2, 2, &["key-a", "key-b"], 0),
        (2, 3, &["key-a", "key-b", "key-c"], 0),
        (1, 1, &["key-c"], 0),
    ] {
        let asker = Asker::asking(&daemon, Asked::Ranked, usize::MAX, version).await;
        let (found, read) = asker.find("planterm", limit).await;
        let case = format!("version {version} at limit {limit}");
        assert_eq!(keys_of(&found), keys, "{case}");
        assert_eq!(found["sources"], json!([complete()]), "{case}");
        assert_eq!(read.again, (again, 0), "{case}");
    }
}

/// The keys of an answer's results.
fn keys_of(found: &Value) -> Vec<&str> {
    let results = found["results"].as_array().unwrap();
    results
        .iter()
        .map(|it| it["key"].as_str().unwrap())
        .collect()
}

/// A Find of version 2 through ranked pages, and through whole ones, answers what one sort of the generated memories gives
/// by the count of terms, the commit and the key. Of 400 memories in commits of 80, one plan corrects 200, and the heads'
/// object ids run against their keys. A tie at the limit that has more rows than one lookup takes, those ahead of it
/// among them, gives none of its rows, with `read_interrupted`. The counts at the end say that the queries reached what
/// they are for: cuts that the object ids would have made otherwise, ties past the bound, pages asked again whole and
/// cut pages that were not.
#[tokio::test]
async fn generated_queries_of_version_2_answer_in_the_order_of_the_keys() {
    let mut rng = Rng(2_067);
    let daemon = Daemon::start().await;
    let text = |rng: &mut Rng| {
        let words: Vec<String> = (0..4).map(|_| format!("t{:02}", rng.below(24))).collect();
        words.join(" ")
    };
    // Each memory's text, its commit's place, its key and the object id of its head.
    let mut stored: Vec<(String, usize, String, String)> = Vec::new();
    for commit in 0..5 {
        let mut operations = Vec::new();
        for index in commit * 80..(commit + 1) * 80 {
            let (text, id) = (text(&mut rng), key(index));
            let revision = json!({"source_revision": 1});
            operations.push(insert_decision(&id, &text, revision));
            stored.push((text, commit, id.clone(), id));
        }
        let name = format!("generated-{commit}");
        daemon
            .commit(Path::new(ALPHA_ROOT), &name, operations)
            .await;
    }
    let mut corrections = Vec::new();
    for index in (0..400).step_by(2) {
        let (summary, head) = (text(&mut rng), format!("head-{:05}", 400 - index));
        corrections.push(supersede(&key(index), &head, &summary, 2));
        stored[index] = (summary, 5, key(index), head);
    }
    daemon
        .commit(Path::new(ALPHA_ROOT), "corrections", corrections)
        .await;

    let ranked = Asker::asking(&daemon, Asked::Ranked, usize::MAX, 2).await;
    let whole = Asker::asking(&daemon, Asked::Whole, usize::MAX, 2).await;
    let (mut turned, mut past_bound, mut again, mut once) = (0, 0, 0, 0);
    for number in 0..300 {
        let words = 1 + rng.below(4);
        let query: Vec<String> = (0..words)
            .map(|_| format!("t{:02}", rng.below(24)))
            .collect();
        let terms: BTreeSet<&str> = query.iter().map(String::as_str).collect();
        let mut order: Vec<_> = (stored.iter())
            .map(|(text, commit, key, id)| {
                let held = terms.iter().filter(|term| text.contains(**term)).count();
                ((Reverse(held), Reverse(*commit)), key.as_str(), id.as_str())
            })
            .filter(|((held, _), ..)| held.0 > 0)
            .collect();
        order.sort_unstable();
        let limit = [1, 2, 3, 10, 32][rng.below(5)];
        let mut keys: Vec<&str> = order.iter().take(limit).map(|(_, key, _)| *key).collect();
        let mut report = complete();
        if let Some([(last, ..), (next, ..)]) = order.get(limit - 1..=limit)
            && last == next
        {
            if order.iter().filter(|(rank, ..)| rank <= last).count() > 64 {
                keys.truncate(order.iter().filter(|(rank, ..)| rank < last).count());
                report["outcome"] = json!("partial");
                report["gap"] = json!("read_interrupted");
                past_bound += 1;
            } else {
                let mut by_id = order.clone();
                by_id.sort_unstable_by_key(|(rank, _, id)| (*rank, *id));
                let by_id: BTreeSet<&str> =
                    by_id.iter().take(limit).map(|(_, key, _)| *key).collect();
                turned += usize::from(by_id != keys.iter().copied().collect());
            }
        }
        let (query, case) = (query.join(" "), format!("query {number} at limit {limit}"));
        for asker in [&ranked, &whole] {
            let (found, read) = asker.find(&query, limit as u32).await;
            assert_eq!(keys_of(&found), keys, "{case}: {query:?}");
            assert_eq!(found["sources"], json!([report]), "{case}: {query:?}");
            again += read.again.0;
            once += usize::from(read.again.0 == 0 && read.rows == limit + 1);
        }
    }
    let reached = [turned, past_bound, again, once];
    assert!(reached.iter().all(|count| *count > 5), "{reached:?}");
}

/// The stop rule where rows share a commit: the scan vouches for the rows it holds only against a position, or a
/// first row past its bound, of an older commit than each of them, and reads on where a row of a held row's commit
/// could follow. The memories 1 and 2 stand in one commit, the newest, and the memory 0 in an older one; each holds
/// `twinterm`, and the scan is served 1 ahead of 2. Under a bound of one row the first row past it, 2, is of the held
/// row's commit: `scan_bound`. Under a bound of two it is 0, of an older commit than both: `complete`. Then a page
/// that its cap ends inside a commit: 600 memories of `pageterm` in commits of 256, so the first page of 512 rows
/// ends inside the oldest commit, at the memory 170, and holds the memory 100 of both terms; the memory 200, of both
/// terms and of that commit, is still to come. At limit 1 the scan holds its limit behind the first page and reads
/// the second, which a scan that stops with no test of the held row's commit does not.
#[tokio::test]
async fn a_scan_holds_no_stop_inside_the_commit_of_a_row_it_holds() {
    let daemon = Daemon::start().await;
    memories(&daemon, 0..1, 1, |_| "twinterm".to_owned()).await;
    memories(&daemon, 1..3, 2, |_| "twinterm".to_owned()).await;
    for (bound, limit, keys, report) in [
        (1, 1, vec![1], scan_bound()),
        (1, 2, vec![1], scan_bound()),
        (2, 1, vec![1], complete()),
        (2, 2, vec![1, 2], complete()),
        (3, 2, vec![1, 2], complete()),
    ] {
        let asking = Asker::bound(&daemon, false, bound).await;
        let (found, read) = asking.find("twinterm", limit).await;
        assert_eq!(found, answer(keys, report), "bound {bound}, limit {limit}");
        assert_eq!(read.pages, (1, 0), "bound {bound}, limit {limit}");
    }

    memories(&daemon, 3..603, COMMIT_ROWS, |index| {
        let both = if index == 100 || index == 200 {
            " deepterm"
        } else {
            ""
        };
        format!("pageterm{both}")
    })
    .await;
    let asking = Asker::bound(&daemon, false, usize::MAX).await;
    for (query, limit, keys, pages) in [
        // The first page ends at the memory 170, in the commit of the memories 3 to 258, which holds 100 and 200.
        ("pageterm deepterm", 1, vec![100], (2, 0)),
        ("pageterm deepterm", 2, vec![100, 200], (2, 0)),
        // The newest commit holds the memories 515 to 602, and the first page ends in an older one.
        ("pageterm", 1, vec![515], (1, 0)),
    ] {
        let (found, read) = asking.find(query, limit).await;
        assert_eq!(
            found,
            answer(keys, complete()),
            "{query:?} at limit {limit}"
        );
        assert_eq!(read.pages, pages, "{query:?} at limit {limit}");
    }
}
