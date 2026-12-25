//! What a caller learns of a masked secret by its questions: nothing. A build before this one stored what its own
//! scanner did not know, so a stored text can hold a secret that every answer masks. Such texts are put into the stores
//! of a fixture daemon, and each road that takes a query is asked in pairs: for a word that stands inside the secrets
//! and for one that stands in none. The two answers are held equal to the byte, at each limit, with memories beside
//! them that show both words and without.

use std::path::Path;

use host_runtime::{ClientRoute, RequestOptions};
use kernel::DecisionPayload;
use portable_gateway::DEFAULT_SCAN_BOUND;
use rusqlite::config::DbConfig;
use serde_json::{Value, json};

use super::matching::{Asker, key, memories};
use super::support::direct_host::BUDGET;
use super::{ALPHA_ROOT, Daemon, read_request};

const SESSION: &str = "asks-in-pairs";

/// Shows both words of the first pair, and none of the secret's others.
const SHOWN: &str = "the lantern and the harbour";

/// A right guess and a wrong one, alone, in capitals, cut short, beside words that the texts show or that none holds,
/// beside a word of the placeholder, of the secret's second word, of the secret whole with the name ahead of it, and of
/// the two values that only the name of their member tells for secrets.
const GUESSES: [(&str, &str); 12] = [
    ("lantern", "harbour"),
    ("LANTERN", "HARBOUR"),
    ("lant", "harb"),
    ("lantern deploy", "harbour deploy"),
    ("deploy zzqx lantern", "deploy zzqx harbour"),
    ("redacted lantern", "redacted harbour"),
    ("kq7", "xw4"),
    (concat!("lantern", "!kq7-9"), concat!("harbour", "!xw4-2")),
    (
        concat!("GPG_PASSPHRASE=", "lantern"),
        concat!("GPG_PASSPHRASE=", "harbour"),
    ),
    (
        concat!("GPG_PASSPHRASE=", "lantern", "!kq7-9 set"),
        concat!("GPG_PASSPHRASE=", "harbour", "!xw4-2 set"),
    ),
    ("horse", "camel"),
    ("43217", "43218"),
];

fn secret() -> String {
    ["lantern", "!kq7-9"].concat()
}

/// A text that shows all but the secret in it.
fn holding() -> String {
    format!("deploy with GPG_PASSPHRASE={} set", secret())
}

/// The daemon's answer to `request`, as it came.
async fn answer(daemon: &Daemon, route: ClientRoute, request: Value) -> String {
    let options = RequestOptions {
        timeout: BUDGET,
        ..RequestOptions::default()
    };
    let body = serde_json::to_vec(&request).unwrap();
    let response = daemon.client.request(route, body, options).await;
    String::from_utf8(response.expect("the request is answered").body).unwrap()
}

/// The summary and the rationale of each memory, oldest first: three that hold the secret, in the summary, in a
/// capture's record and in another JSON object, one without it, and `beside` them three that show both words.
fn stored_memories(beside: bool) -> Vec<(String, String)> {
    let record = json!({
        "lead": "for the deploy",
        "quote": format!("passphrase: {}", secret()),
        "source": "memory_capture",
    });
    let phrase = ["correct horse", " battery"].concat();
    let object = json!({"size": 1, "why": holding(), "passphrase": phrase, "passcode": 43217});
    let shown = || beside.then(|| (SHOWN.to_owned(), "beside the deploy".to_owned()));
    let memory = |summary: &str, rationale: String| Some((summary.to_owned(), rationale));
    [
        shown(),
        memory(&holding(), "a rule".to_owned()),
        memory("a deploy rule", String::new()),
        shown(),
        memory("a rule", record.to_string()),
        shown(),
        memory("a rule", object.to_string()),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Writes `memories` through the daemon, one to a commit, and puts the texts behind it as an older build stored them.
async fn plant_memories(daemon: &Daemon, texts: &[(String, String)]) {
    memories(daemon, 0..texts.len(), 1, |index| format!("memory {index}")).await;
    let path = "eidnara/context/kernel/kernel.sqlite";
    let store = rusqlite::Connection::open(daemon.fixture.root().join(path)).unwrap();
    for (index, (summary, rationale)) in texts.iter().cloned().enumerate() {
        let payload = serde_json::to_vec(&DecisionPayload { summary, rationale }).unwrap();
        let planted = store.execute(
            "UPDATE decisions SET decision_payload=?1 WHERE object_id=?2",
            rusqlite::params![payload, key(index)],
        );
        assert_eq!(planted.unwrap(), 1, "memory {index}");
    }
}

/// The pages of `query` as they came, each asked with the members `bounds` and behind the position that the one before
/// it answers, and their rows.
async fn pages(
    daemon: &Daemon,
    route: ClientRoute,
    (query, as_of): (&str, i64),
    bounds: &[(&str, usize)],
) -> (Vec<String>, usize) {
    let root = Path::new(ALPHA_ROOT);
    let mut request = read_request(root, SESSION, "explicit_search", Some(as_of));
    request["matching"] = json!(query);
    request["decisions_of"] = json!("memory");
    for (member, value) in bounds {
        request[member] = json!(value);
    }
    let (mut pages, mut rows) = (Vec::new(), 0);
    loop {
        let page = answer(daemon, route, request.clone()).await;
        let read: Value = serde_json::from_str(&page).unwrap();
        assert_eq!(read["state"]["kind"], "available", "{page}");
        rows += read["rows"].as_array().unwrap().len();
        pages.push(page);
        if read["truncated"] == false {
            return (pages, rows);
        }
        assert!(pages.len() < 32, "{query:?}: the pages never end");
        request["before"] = read["next"].clone();
    }
}

/// A daemon with the memories of [`stored_memories`], and their number.
async fn planted(beside: bool) -> (Daemon, usize) {
    let daemon = Daemon::start().await;
    let texts = stored_memories(beside);
    plant_memories(&daemon, &texts).await;
    (daemon, texts.len())
}

/// Asks `kernel.read` for each pair of [`GUESSES`], at each number of rows that a page may hold, with the members that
/// `bounds` makes of it. The second round asks behind the scans that the first one made.
async fn pages_in_pairs(bounds: impl Fn(usize) -> Vec<(&'static str, usize)>) {
    let mut told_apart = Vec::new();
    for beside in [false, true] {
        let (daemon, count) = planted(beside).await;
        let route = daemon
            .route(Path::new(ALPHA_ROOT), "opencode", SESSION)
            .await;
        let as_of = daemon.tip().await;
        for round in 0..2 {
            for (right, wrong) in GUESSES {
                for rows in (1..=count + 1).chain([32]) {
                    let bounds = bounds(rows);
                    let told = pages(&daemon, route, (right, as_of), &bounds).await;
                    if told != pages(&daemon, route, (wrong, as_of), &bounds).await {
                        told_apart.push(format!("{right:?} with {bounds:?}, {beside}, {round}"));
                    }
                }
            }
        }
    }
    assert!(told_apart.is_empty(), "{told_apart:#?}");
}

#[tokio::test]
async fn a_page_tells_no_word_of_a_masked_secret() {
    for beside in [false, true] {
        let (daemon, count) = planted(beside).await;
        let route = daemon
            .route(Path::new(ALPHA_ROOT), "opencode", SESSION)
            .await;
        let as_of = daemon.tip().await;

        // Each of the memories is served, the secrets masked, so there is something to learn.
        let (served, rows) = pages(&daemon, route, ("deploy", as_of), &[]).await;
        assert_eq!(rows, count);
        assert_eq!(served.concat().matches("<REDACTED:").count(), 5);
        assert!(!served.concat().contains(&secret()));
        let (_, masked) = pages(&daemon, route, ("redacted", as_of), &[]).await;
        assert_eq!(masked, 3);
        let (_, held) = pages(&daemon, route, ("lantern", as_of), &[]).await;
        assert_eq!(held, if beside { 3 } else { 0 });
    }
    pages_in_pairs(|rows| vec![("max_rows", rows)]).await;
}

/// A page that takes its best rows orders them by the terms it counts, and answers how many it counted. One that holds
/// a masked memory does so as well.
#[tokio::test]
async fn a_page_of_the_best_rows_tells_no_word_of_a_masked_secret() {
    let (daemon, count) = planted(true).await;
    let route = daemon
        .route(Path::new(ALPHA_ROOT), "opencode", SESSION)
        .await;
    let as_of = daemon.tip().await;
    // The newest memory is one of the three that hold the secret. Each of the seven shows `deploy`, and it alone `size`.
    let bounds = [("top", 1)];
    let (best, _) = pages(&daemon, route, ("deploy size", as_of), &bounds).await;
    let best: Value = serde_json::from_str(&best[0]).unwrap();
    assert_eq!(best["ranked"], count, "{best}");
    assert_eq!(best["rows"][0]["object"]["object_id"], key(count - 1));
    assert!(best.to_string().contains("<REDACTED:"), "{best}");

    pages_in_pairs(|rows| vec![("top", rows)]).await;
    pages_in_pairs(|rows| vec![("top", rows), ("room", 64)]).await;
}

/// Asks the portable Find for each pair of [`GUESSES`], at each limit and at four bounds of its scan: through the pages
/// of the best rows that it asks for where `ranked`, and else through whole ones.
async fn finds_in_pairs(ranked: bool) {
    let mut told_apart = Vec::new();
    for beside in [false, true] {
        let (daemon, count) = planted(beside).await;
        for scan_bound in [1, 2, 3, DEFAULT_SCAN_BOUND] {
            let asker = if ranked {
                Asker::ranked(&daemon, scan_bound).await
            } else {
                Asker::bound(&daemon, false, scan_bound).await
            };
            for (right, wrong) in GUESSES {
                for limit in (1..=count as u32 + 1).chain([32]) {
                    let told = asker.find_bytes(right, limit).await;
                    if told != asker.find_bytes(wrong, limit).await {
                        let case = format!("{right:?} at {limit} of {scan_bound}, {beside}");
                        told_apart.push(case);
                    }
                }
            }
            if scan_bound == DEFAULT_SCAN_BOUND {
                let (found, _) = asker.find("lantern", 32).await;
                let results = found["results"].as_array().unwrap().len();
                let outcome = &found["sources"][0]["outcome"];
                if results != if beside { 3 } else { 0 } || outcome != "complete" {
                    told_apart.push(format!("{found}"));
                }
            }
        }
    }
    assert!(told_apart.is_empty(), "{told_apart:#?}");
}

#[tokio::test]
async fn a_find_through_whole_pages_tells_no_word_of_a_masked_secret() {
    finds_in_pairs(false).await;
}

#[tokio::test]
async fn a_find_through_pages_of_the_best_rows_tells_no_word_of_a_masked_secret() {
    finds_in_pairs(true).await;
}

/// The text that the tool `name` answers through `route`.
async fn tool(daemon: &Daemon, route: ClientRoute, name: &str, arguments: Value) -> String {
    let request = json!({"name": name, "arguments": arguments});
    let answered = answer(daemon, route, request).await;
    let result: Value = serde_json::from_str(&answered).unwrap();
    assert_eq!(result["isError"], false, "{answered}");
    result["content"][0]["text"].as_str().unwrap().to_owned()
}

/// Writes a note for each of `notes`, oldest first, through the daemon, puts its content and its condition behind it,
/// and lays the history segments, each with its title, its content and its first tier, as an older build stored them.
async fn plant_history(
    daemon: &Daemon,
    route: ClientRoute,
    notes: &[(String, Option<String>)],
    segments: &[(String, String, Option<String>)],
) {
    for index in 0..notes.len() {
        let written = json!({"action": "write", "content": format!("note {index}")});
        tool(daemon, route, "eidnara_note", written).await;
    }
    let path = "eidnara/context/store.db";
    let store = rusqlite::Connection::open(daemon.fixture.root().join(path)).unwrap();
    // The triggers of the table ask functions that the daemon's own connections have.
    store
        .set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER, false)
        .unwrap();
    for (index, (content, condition)) in notes.iter().enumerate() {
        let planted = store.execute(
            "UPDATE notes SET content=?1, surface_condition=?2 WHERE content=?3",
            rusqlite::params![content, condition, format!("note {index}")],
        );
        assert_eq!(planted.unwrap(), 1, "note {index}");
    }
    for (index, (title, content, tier)) in segments.iter().enumerate() {
        store
            .execute(
                "INSERT INTO history_segments
                     (session_id, sequence, start_message, end_message, title, content, p1)
                 VALUES (?1, ?2, ?2, ?2, ?3, ?4, ?5)",
                rusqlite::params![SESSION, index as i64 + 1, title, content, tier],
            )
            .unwrap();
    }
}

/// The daemon's `eidnara_search`, over notes and history segments. It looks for the whole of its query as one text. A
/// title that holds the word inside the secret gives its segment no better place than the body that shows it.
#[tokio::test]
async fn a_search_of_notes_and_history_tells_no_word_of_a_masked_secret() {
    for beside in [false, true] {
        let daemon = Daemon::start().await;
        let route = daemon
            .route(Path::new(ALPHA_ROOT), "opencode", SESSION)
            .await;
        let shown = |text: &str| beside.then(|| text.to_owned());
        let notes: Vec<_> = [
            shown(SHOWN).map(|content| (content, None)),
            Some((holding(), None)),
            shown("a note").map(|content| (content, Some(SHOWN.to_owned()))),
            Some(("a note".to_owned(), Some(holding()))),
        ]
        .into_iter()
        .flatten()
        .collect();
        let body = || "a body".to_owned();
        let segments: Vec<_> = [
            shown(SHOWN).map(|title| (title, body(), None)),
            Some((holding(), body(), None)),
            shown(SHOWN).map(|content| (holding(), content, None)),
            Some(("Release".to_owned(), holding(), None)),
            shown(SHOWN).map(|content| ("Release".to_owned(), content, None)),
            Some(("Release".to_owned(), body(), Some(holding()))),
        ]
        .into_iter()
        .flatten()
        .collect();
        plant_history(&daemon, route, &notes, &segments).await;
        let search = |query: &str, limit: usize| {
            let arguments = json!({"query": query, "limit": limit});
            tool(&daemon, route, "eidnara_search", arguments)
        };
        let hits = |found: &str| serde_json::from_str::<Vec<Value>>(found).unwrap().len();

        // The name ahead of each secret is found, and the secret behind it is masked.
        let found = search("GPG_PASSPHRASE=", 25).await;
        let holds_it = if beside { 6 } else { 5 };
        assert_eq!(hits(&found), holds_it, "{found}");
        assert!(
            found.contains("<REDACTED:") && !found.contains(&secret()),
            "{found}"
        );
        let found = search("lantern", 25).await;
        assert_eq!(hits(&found), if beside { 5 } else { 0 }, "{found}");

        for _ in 0..2 {
            for (right, wrong) in GUESSES {
                for limit in 1..=notes.len() + segments.len() + 1 {
                    let told = search(right, limit).await;
                    let other = search(wrong, limit).await;
                    assert_eq!(told, other, "{right:?} at {limit}, {beside}");
                }
            }
        }
    }
}

/// The store hands over a hundred rows at once. More than that hold the guess inside their secrets alone, and behind
/// them an older note, title and body show it.
#[tokio::test]
async fn a_search_reaches_what_stands_behind_many_that_match_inside_a_secret_alone() {
    const MANY: usize = 101;
    let daemon = Daemon::start().await;
    let route = daemon
        .route(Path::new(ALPHA_ROOT), "opencode", SESSION)
        .await;
    let masked_notes = std::iter::repeat_n((holding(), None), MANY);
    let notes: Vec<_> = std::iter::once((SHOWN.to_owned(), None))
        .chain(masked_notes)
        .collect();
    let segment = |title: &str, content: &str| (title.to_owned(), content.to_owned(), None);
    let segments: Vec<_> = [segment(SHOWN, "a body"), segment("Release", SHOWN)]
        .into_iter()
        .chain(std::iter::repeat_n(segment(&holding(), "a body"), MANY))
        .chain(std::iter::repeat_n(segment("Release", &holding()), MANY))
        .collect();
    plant_history(&daemon, route, &notes, &segments).await;
    for (right, wrong) in [GUESSES[0], GUESSES[6], GUESSES[8]] {
        for limit in [1, 2, 25] {
            let search = |query: &str| {
                let arguments = json!({"query": query, "limit": limit});
                tool(&daemon, route, "eidnara_search", arguments)
            };
            let told = search(right).await;
            assert_eq!(told, search(wrong).await, "{right:?} at {limit}");
            if right == "lantern" {
                let hits: Vec<Value> = serde_json::from_str(&told).unwrap();
                assert_eq!(hits.len(), limit.min(3), "{told}");
            }
        }
    }
}
