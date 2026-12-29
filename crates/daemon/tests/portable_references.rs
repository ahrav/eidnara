//! Measurements of the outside seat h224, for no pull request: what a real build of this commit keeps of a host's
//! record today for each retention class, and what the nearest home of a stored reference that needs no change of the
//! product keeps, costs and answers: a memory row whose text is the metadata that the host permits and whose lineage
//! names the host's record. Each test prints its figures as lines that start with `h224`; a run with `--nocapture`
//! shows them. The daemon is this crate's `eidnara-host` under a data root of the test's own.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "support/cargo_build.rs"]
mod cargo_build;
#[allow(dead_code)]
#[path = "support/data_files.rs"]
mod data_files;
#[allow(dead_code)]
#[path = "support/data_root.rs"]
mod data_root;
#[allow(dead_code)]
#[path = "support/gateway_process.rs"]
mod gateway_process;

use std::collections::BTreeMap;
use std::io::Write as _;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::time::Instant;

use data_files::scan;
use gateway_process::{
    GatewayProcess, delete_command, ended, erase_command, handle_of, private_dir, seeding_command,
    seeding_launcher,
};
use portable_conformance::{BuildProvider, Launch, Provider as _, StoreState};
use rusqlite::{Connection, OpenFlags};
use serde_json::{Value, json};

/// A started daemon of this crate's binary over a data root of the test's own, as `portable_build.rs` starts one.
struct Build {
    /// Ahead of the directory, so that the daemon is stopped while its data root still stands.
    provider: BuildProvider,
    scratch: tempfile::TempDir,
}

impl Build {
    fn started() -> Self {
        let mut build = Self::made(false);
        build.provider.open(None).expect("the build starts");
        // The seeding mode writes only under a data root that holds its marker, as the build provider lays it down.
        let marker = build
            .scratch
            .path()
            .join("data/eidnara/portable-seeding.marker");
        std::fs::File::create_new(marker).expect("the seeding marker");
        build
    }

    /// A build that is not started yet. With `keeps`, each of its gateways is one of the prototype, which keeps
    /// references.
    fn made(keeps: bool) -> Self {
        let scratch = private_dir();
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's bin directory");
        let mut tool = (std::fs::OpenOptions::new().write(true).create_new(true))
            .mode(0o700)
            .open(payload.join("bin/tool"))
            .expect("a new program");
        tool.write_all(b"#dev-binary-bytes").expect("the program");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the notices");
        (std::fs::DirBuilder::new().mode(0o700))
            .create(scratch.path().join("data"))
            .expect("the data root");
        std::os::unix::fs::symlink(scratch.path().join("data"), scratch.path().join("link"))
            .expect("a link to the data root");
        let mut env = vec![
            ("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into()),
            ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC".into(), "1".into()),
        ];
        if keeps {
            env.push(("EIDNARA_PROTOTYPE_HOST_REFERENCES".into(), "1".into()));
        }
        let launch = Launch {
            launcher: seeding_launcher(scratch.path()),
            start_args: vec!["--payload-dir".into(), payload.into_os_string()],
            env,
        };
        let link = scratch.path().join("link");
        let provider = BuildProvider::new(launch, &link).expect("the provider");
        Self { provider, scratch }
    }

    /// The data root's real path.
    fn root(&self) -> PathBuf {
        std::fs::canonicalize(self.scratch.path().join("data")).expect("the data root resolves")
    }

    /// Stops the daemon and starts it again on the same data root.
    fn restart(&mut self) {
        let restarted = self.provider.set_store(&StoreState::Restarted);
        restarted.expect("the daemon restarts");
    }
}

/// A statement of the seeding mode: a put of the text under `name` in `workspace`, as the memory tool writes one, with
/// the category and the lineage given, in the name of `author` where one is given, and for that principal alone where
/// `own`.
fn statement(
    workspace: &str,
    name: &str,
    memory: [&str; 4],
    author: Option<&str>,
    own: bool,
) -> Value {
    let [category, summary, rationale, lineage] = memory;
    let text = json!({"category": category, "summary": summary, "rationale": rationale,
        "source_kind": "assistant", "lineage": lineage});
    let mut line =
        json!({"workspace": workspace, "write": {"put": {"name": name, "memory": text}}});
    if let Some(author) = author {
        line["author"] = json!(author);
        line["own"] = json!(own);
    }
    line
}

/// Seeds the statement through the test seeder and returns the object id and the revision it wrote.
fn seed(root: &Path, statement: &Value) -> (String, u64) {
    let (status, printed, error) = ended(seeding_command(root, &statement.to_string()));
    assert_eq!(status, 0, "the seeder failed: {error}");
    let written: Value = serde_json::from_str(printed.trim()).expect("the written pair");
    let object_id = written["object_id"].as_str().expect("an object id");
    (
        object_id.to_owned(),
        written["revision"].as_u64().expect("a revision"),
    )
}

/// Seeds the statements with eight seeders at a time and returns what each wrote, in the statements' order.
fn seed_all(root: &Path, statements: &[Value]) -> Vec<(String, u64)> {
    let mut written = Vec::with_capacity(statements.len());
    for batch in statements.chunks(8) {
        let seeded = std::thread::scope(|scope| {
            let seeders: Vec<_> = (batch.iter())
                .map(|statement| scope.spawn(move || seed(root, statement)))
                .collect();
            let joined = seeders
                .into_iter()
                .map(|seeder| seeder.join().expect("a seeder"));
            joined.collect::<Vec<_>>()
        });
        written.extend(seeded);
    }
    written
}

/// A gateway bound for the workspace and the principal at the highest of `versions`, with every operation allowed:
/// the process, its handle and Bind's answer.
fn bound(
    root: &Path,
    workspace: &str,
    principal: &str,
    versions: &[u32],
    sources: &[&str],
) -> (GatewayProcess, String, Value) {
    let mut gateway = GatewayProcess::start(root, &[]);
    let request = json!({"bind": {"request_id": "b-1", "versions": versions, "workspace": workspace,
        "principal": principal, "host_session": "s-1", "sources": sources,
        "operations": ["find", "read", "write", "reach", "end"]}});
    let answer = gateway.exchange(&request);
    let handle = handle_of(&answer, "b-1");
    (gateway, handle, answer)
}

fn find(handle: &str, query: &str, sources: &[&str], limit: u32) -> Value {
    json!({"find": {"request_id": "f-1", "handle": handle, "query": query, "sources": sources,
        "limit": limit, "deadline_ms": 5000}})
}

fn read(handle: &str, source: &str, key: &str, revision: u64) -> Value {
    json!({"read": {"request_id": "r-1", "handle": handle, "source": source, "key": key,
        "revision": revision, "deadline_ms": 5000}})
}

/// The count of the regular files under the data root and the sum of their bytes.
fn size(root: &Path) -> (usize, u64) {
    let files = data_root::contents(root);
    let bytes = files.iter().map(|(_, bytes)| bytes.len() as u64).sum();
    (files.len(), bytes)
}

/// The kernel store's tables with the count of their rows.
fn rows(root: &Path) -> BTreeMap<String, i64> {
    let store = root.join("eidnara/context/kernel/kernel.sqlite");
    let store = Connection::open_with_flags(store, OpenFlags::SQLITE_OPEN_READ_ONLY);
    let store = store.expect("the kernel's store opens");
    let tables = "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name";
    let mut tables = store.prepare(tables).expect("the tables");
    let names: Vec<String> = (tables.query_map([], |row| row.get(0)).expect("the names"))
        .map(|name| name.expect("a name"))
        .collect();
    let count = |name: &String| -> i64 {
        let sql = format!("SELECT count(*) FROM \"{name}\"");
        store
            .query_row(&sql, [], |row| row.get(0))
            .expect("a count")
    };
    names
        .iter()
        .map(|name| (name.clone(), count(name)))
        .collect()
}

/// Waits until the kernel's store holds the artifact of `text`, which the daemon publishes behind the commit.
fn published(root: &Path, text: &str) {
    use sha2::Digest as _;
    let digest = format!("{:x}", sha2::Sha256::digest(text));
    let store = root.join("eidnara/context/kernel/kernel.sqlite");
    let store = Connection::open_with_flags(store, OpenFlags::SQLITE_OPEN_READ_ONLY);
    let store = store.expect("the kernel's store opens");
    let row = "SELECT artifact_digest FROM evidence_meta WHERE artifact_digest = ?1";
    let mut row = store.prepare(row).expect("a query of the artifact's row");
    let deadline = Instant::now() + std::time::Duration::from_secs(60);
    while !row.exists([&digest]).expect("the kernel's store reads") {
        assert!(Instant::now() < deadline, "no artifact holds the text");
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// Prints each place under the data root that holds `value` or a digest of it or of one of `texts`.
fn places(root: &Path, what: &str, value: &str, texts: &[&str]) -> Vec<String> {
    let found = scan(root, value, texts);
    println!("h224 scan {what} ({value:?}): {} places", found.len());
    for place in &found {
        println!("h224   {place}");
    }
    found
}

/// A word of the durable record's content, a word of its lineage, and a word of the candidate's key and field.
const CONTENT_MARK: &str = "saxifrage";
const LINEAGE_MARK: &str = "lineage-h224-campion";
const CANDIDATE_MARK: &str = "heliotrope";

/// The bytes of the durable record's content and the candidate's revision: two numbers that no other part of the run
/// writes, so a scan for their digits finds a kept length or revision.
const CONTENT_BYTES: usize = 104_729;
const CANDIDATE_REVISION: u64 = 7_340_231;

/// What a real build keeps today of a host's record for each retention class: a record handed in as a memory
/// (`durable`), a candidate of a Find (`transient`), and a reference, which the build does not serve. The test prints
/// Bind's capabilities, each answer, the gateway's log and every place under the data root where a scan finds the
/// record's content, the digest and the length of the content, its key, its lineage, and the candidate's key, field and
/// revision. It holds the durable record to its known places and the candidate to none.
#[test]
fn where_a_hosts_record_stands_today_by_class() {
    let mut build = Build::started();
    let root = build.root();
    let mut content = format!("the {CONTENT_MARK} record of the harbor ledger. ");
    while content.len() < CONTENT_BYTES {
        content.push_str("lantern ");
    }
    content.truncate(CONTENT_BYTES);
    let memory = ["FACT", content.as_str(), "", LINEAGE_MARK];
    let durable = statement("ws-today", "durable-record", memory, None, false);
    let (object_id, revision) = seed(&root, &durable);
    published(&root, &content);
    println!("h224 durable: seeded object {object_id} at revision {revision}");

    let sources = ["memory", "host_records", "host_references"];
    let (mut gateway, handle, answer) = bound(&root, "ws-today", "p-1", &[1, 2], &sources);
    println!("h224 bind: {}", answer["capabilities"]);
    let key = format!("key-{CANDIDATE_MARK}-7");
    let field = format!("the harbor {CANDIDATE_MARK} field");
    let mut request = find(&handle, "harbor", &sources, 8);
    request["find"]["candidates"] = json!([{"source": "host_records", "key": key,
        "revision": CANDIDATE_REVISION, "fields": [field]}]);
    let found = gateway.exchange(&request);
    println!("h224 find: {found}");
    assert_eq!(found["results"][0]["source"], "memory", "{found}");
    assert_eq!(found["results"][1]["key"], json!(key), "{found}");
    let refer = json!({"write": {"request_id": "w-1", "handle": handle, "source": "host_references",
        "write_id": "w-1", "deadline_ms": 5000,
        "refer": {"key": key, "revision": CANDIDATE_REVISION, "fields": [field]}}});
    // A build that keeps no references does not define the form: the line is refused as the tip's decoder refuses it.
    let refused = gateway.exchange(&refer);
    println!("h224 write refer: {refused}");
    assert_eq!(
        refused,
        json!({"refusal": "malformed_request", "request_id": "w-1"})
    );
    let put = json!({"write": {"request_id": "w-2", "handle": handle, "source": "memory",
        "write_id": "w-2", "deadline_ms": 5000,
        "put": {"content": {"category": "FACT", "summary": field, "rationale": ""}}}});
    println!("h224 write put: {}", gateway.exchange(&put));
    let read = read(&handle, "host_references", &key, CANDIDATE_REVISION);
    println!("h224 read host_references: {}", gateway.exchange(&read));
    let (status, left, log) = gateway.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));
    for line in log.lines() {
        println!("h224 gateway log: {line}");
    }
    build.provider.stop().expect("the daemon stops");

    let kept = places(&root, "durable content word", CONTENT_MARK, &[&content]);
    let kernel = "eidnara/context/kernel/kernel.sqlite";
    let payload = format!("{kernel}: cell decisions.decision_payload: value");
    let digest = format!("{kernel}: cell evidence_meta.artifact_digest: hex digest");
    assert!(
        kept.contains(&payload) && kept.contains(&digest),
        "{kept:?}"
    );
    let length = CONTENT_BYTES.to_string();
    let lengths = places(&root, "durable content length", &length, &[]);
    assert!(
        lengths.iter().any(|place| place.contains("byte_length")),
        "{lengths:?}"
    );
    places(&root, "durable lineage", LINEAGE_MARK, &[]);
    places(&root, "durable key", &object_id, &[]);
    let candidate = places(
        &root,
        "transient key and field",
        CANDIDATE_MARK,
        &[&key, &field],
    );
    let revisions = places(
        &root,
        "transient revision",
        &CANDIDATE_REVISION.to_string(),
        &[],
    );
    assert_eq!((candidate, revisions), (vec![], vec![]));
    let logged = private_dir();
    std::fs::write(logged.path().join("log"), &log).expect("the log");
    for value in [
        CONTENT_MARK,
        LINEAGE_MARK,
        object_id.as_str(),
        CANDIDATE_MARK,
        "ws-today",
        "p-1",
    ] {
        places(
            logged.path(),
            "gateway log",
            value,
            &[&content, &key, &field],
        );
    }
}

/// The metadata that the host permits of its record `at`: a title with one word of its own, `zq<at>x`.
fn title(at: usize) -> String {
    format!("harbor ledger sheet zq{at:04}x of the quarterly plan")
}

/// The lineage of a reference row: the host's own key and revision of the record.
fn lineage(at: usize) -> String {
    format!("host_reference:doc/{at:04}@{}", 41 + at)
}

/// The milliseconds of each of `count` sends of the Find, in rising order. Each answer reports every source `complete`.
fn timed(gateway: &mut GatewayProcess, request: &Value, series: &str, count: usize) -> Vec<f64> {
    let mut spent = Vec::with_capacity(count);
    for at in 0..count {
        let mut request = request.clone();
        request["find"]["request_id"] = json!(format!("{series}-{at}"));
        let started = Instant::now();
        let answer = gateway.exchange(&request);
        spent.push(started.elapsed().as_secs_f64() * 1000.0);
        let reports = answer["sources"].as_array().expect("the reports");
        assert!(
            reports.iter().all(|report| report["outcome"] == "complete"),
            "{answer}"
        );
    }
    spent.sort_by(f64::total_cmp);
    let at = |share: f64| spent[((count - 1) as f64 * share).round() as usize];
    println!(
        "h224 time {series}: n={count} min={:.2} median={:.2} p95={:.2} max={:.2} ms",
        spent[0],
        at(0.5),
        at(0.95),
        spent[count - 1]
    );
    spent
}

/// The two queries of the timed Finds. Under the first the references, candidates or reference rows hold more of its
/// terms than the memories and are the results; under the second the memories are.
const TOP_REFERENCES: &str = "harbor ledger";
const TOP_MEMORIES: &str = "harbor note lantern pier";

/// Times a Find of the sources under each of the two queries, twice thirty sends each, with the candidates where given.
fn series(
    gateway: &mut GatewayProcess,
    handle: &str,
    what: &str,
    sources: &[&str],
    candidates: Option<&Value>,
) {
    for (query, top) in [
        (TOP_REFERENCES, "top-references"),
        (TOP_MEMORIES, "top-memories"),
    ] {
        let mut request = find(handle, query, sources, 32);
        if let Some(candidates) = candidates {
            request["find"]["candidates"] = candidates.clone();
        }
        for run in 1..=2 {
            timed(gateway, &request, &format!("{what}-{top}-run-{run}"), 30);
        }
    }
}

/// Prints the tables whose count of rows differs between the two readings, with the difference.
fn grown(what: &str, before: &BTreeMap<String, i64>, behind: &BTreeMap<String, i64>) {
    for (table, count) in behind {
        let more = count - before.get(table).copied().unwrap_or(0);
        if more != 0 {
            println!("h224 rows {what}: {table} {more:+}");
        }
    }
}

/// Waits until the kernel's store holds `decisions` decisions and its count of artifact rows has stood for three
/// seconds: the daemon publishes an artifact behind a commit, and not for every record.
fn all_published(root: &Path, decisions: i64) {
    let deadline = Instant::now() + std::time::Duration::from_secs(300);
    let mut last = (-1, Instant::now());
    loop {
        let rows = rows(root);
        if rows["evidence_meta"] != last.0 {
            last = (rows["evidence_meta"], Instant::now());
        }
        if rows["decisions"] >= decisions && last.1.elapsed().as_secs() >= 3 {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the store did not settle: {rows:?}"
        );
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}

/// The one result of a Find for the word, or none, as its source, key and revision, with the answer's reports.
fn one(gateway: &mut GatewayProcess, handle: &str, word: &str, sources: &[&str]) -> String {
    let answer = gateway.exchange(&find(handle, word, sources, 32));
    format!(
        "results {} reports {}",
        answer["results"], answer["sources"]
    )
}

/// The nearest home of a stored reference that needs no change of the product: a memory row of the category
/// `REFERENCE` whose summary is the permitted metadata and whose lineage names the host's record, written through the
/// seeding mode. One thousand of them stand beside sixty memories: half for every principal of the workspace and half
/// for the principal p-1 alone. The test prints the bytes and the rows that they add, the time of a Find over them
/// against the same Find over a thousand candidates and against a Find of the sixty memories alone, what a Find and a
/// Read answer of one, what a second principal, a binding of version 1, a second workspace and a grant that is taken
/// back are answered, where a scan finds one reference's key and metadata, and what an erase of one record, a delete
/// of the workspace's memory and a restart leave.
#[test]
fn a_reference_kept_as_a_memory_row_on_a_real_build() {
    let mut build = Build::started();
    let root = build.root();
    let text = |at: usize| format!("harbor note {at} about the lantern by the pier");
    let memories: Vec<Value> = (0..60)
        .map(|at| {
            statement(
                "ws-a",
                &format!("memory-{at}"),
                ["FACT", &text(at), "", "eidnara_memory"],
                None,
                false,
            )
        })
        .collect();
    seed_all(&root, &memories);
    all_published(&root, 60);
    build.restart();
    let (before_size, before_rows) = (size(&root), rows(&root));
    println!(
        "h224 size with 60 memories: {} files, {} bytes",
        before_size.0, before_size.1
    );

    // Ahead of the references: the sixty memories alone, and beside them a thousand candidates of the same text.
    let candidates: Vec<Value> = (0..1000)
        .map(|at| {
            json!({"source": "host_records", "key": format!("doc/{at:04}"), "revision": 41 + at,
            "fields": [title(at)]})
        })
        .collect();
    let candidates = json!(candidates);
    let mut beside = find("", TOP_REFERENCES, &["memory", "host_records"], 32);
    beside["find"]["candidates"] = candidates.clone();
    println!(
        "h224 wire: a Find with 1,000 candidates is a line of {} bytes",
        beside.to_string().len()
    );
    let sources = ["memory", "host_records"];
    let (mut gateway, handle, _) = bound(&root, "ws-a", "p-1", &[2], &sources);
    series(&mut gateway, &handle, "60-memories", &["memory"], None);
    series(
        &mut gateway,
        &handle,
        "60-memories-1000-candidates",
        &sources,
        Some(&candidates),
    );
    assert_eq!(gateway.finish().0, 0);

    let references: Vec<Value> = (0..1000)
        .map(|at| {
            let memory = ["REFERENCE", &title(at), "", &lineage(at)];
            statement(
                "ws-a",
                &format!("reference-{at}"),
                memory,
                Some("p-1"),
                at >= 500,
            )
        })
        .collect();
    let started = Instant::now();
    let written = seed_all(&root, &references);
    println!(
        "h224 seeded 1,000 references in {:.1} s",
        started.elapsed().as_secs_f64()
    );
    all_published(&root, 1060);
    build.restart();
    let (behind_size, behind_rows) = (size(&root), rows(&root));
    println!(
        "h224 size with 1,000 references more: {} files, {} bytes",
        behind_size.0, behind_size.1
    );
    let more = behind_size.1 - before_size.1;
    println!(
        "h224 bytes a reference: {} ({} bytes more in {} files more)",
        more / 1000,
        more,
        behind_size.0 - before_size.0
    );
    grown("for 1,000 references", &before_rows, &behind_rows);

    let (mut gateway, handle, _) = bound(&root, "ws-a", "p-1", &[2], &sources);
    series(
        &mut gateway,
        &handle,
        "60-memories-1000-reference-rows",
        &["memory"],
        None,
    );
    let found = gateway.exchange(&find(&handle, "zq0100x", &["memory"], 32));
    println!("h224 find of one reference row: {found}");
    let (key, revision) = &written[100];
    assert_eq!(found["results"][0]["key"], json!(key), "{found}");
    let content = gateway.exchange(&read(&handle, "memory", key, *revision));
    println!("h224 read of one reference row: {content}");
    assert_eq!(
        content["provenance"]["lineage"],
        json!(lineage(100)),
        "{content}"
    );
    println!(
        "h224 p-1 own row zq0700x: {}",
        one(&mut gateway, &handle, "zq0700x", &["memory"])
    );
    // The host's pairs stand in the rows' lineage, which a Read answers and a Find does not: one Read for each result.
    let mut round_trips = Vec::new();
    for at in 0..10 {
        let started = Instant::now();
        let mut asks = find(&handle, TOP_REFERENCES, &["memory"], 32);
        asks["find"]["request_id"] = json!(format!("rt-{at}"));
        let found = gateway.exchange(&asks);
        let results = found["results"].as_array().expect("results");
        assert_eq!(results.len(), 32, "{found}");
        for (place, result) in results.iter().enumerate() {
            let key = result["key"].as_str().expect("a key");
            let revision = result["revision"].as_u64().expect("a revision");
            let mut asks = read(&handle, "memory", key, revision);
            asks["read"]["request_id"] = json!(format!("rt-{at}-{place}"));
            let answer = gateway.exchange(&asks);
            let lineage = answer["provenance"]["lineage"].as_str();
            assert!(
                lineage.is_some_and(|lineage| lineage.starts_with("host_reference:")),
                "{answer}"
            );
        }
        round_trips.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    round_trips.sort_by(f64::total_cmp);
    println!(
        "h224 time a Find of 32 reference rows and the 32 Reads that name the host's pairs: n=10 min={:.2} median={:.2} max={:.2} ms",
        round_trips[0], round_trips[5], round_trips[9]
    );
    places(
        &root,
        "metadata of p-1's own reference 700",
        "zq0700x",
        &[&title(700)],
    );
    places(
        &root,
        "host key and revision of p-1's own reference 700",
        "doc/0700@741",
        &[&lineage(700)],
    );
    assert_eq!(gateway.finish().0, 0);

    // Who else is answered a reference row: one of the workspace's (zq0100x) and one of p-1's own (zq0700x).
    let memory = ["memory"];
    for (who, workspace, principal, versions) in [
        (
            "a second principal of the workspace, version 2",
            "ws-a",
            "p-2",
            &[2][..],
        ),
        ("the same principal, version 1", "ws-a", "p-1", &[1][..]),
        (
            "the same principal in a second workspace",
            "ws-b",
            "p-1",
            &[2][..],
        ),
    ] {
        let (mut other, handle, _) = bound(&root, workspace, principal, versions, &memory);
        println!(
            "h224 {who}: workspace row {}",
            one(&mut other, &handle, "zq0100x", &memory)
        );
        println!(
            "h224 {who}: own row {}",
            one(&mut other, &handle, "zq0700x", &memory)
        );
        println!(
            "h224 {who}: read {}",
            other.exchange(&read(&handle, "memory", key, *revision))
        );
        assert_eq!(other.finish().0, 0);
    }
    let granted = ["granted"];
    let (mut second, handle, _) = bound(&root, "ws-b", "p-2", &[2], &["memory", "granted"]);
    let reach = json!({"reach": {"request_id": "m-1", "handle": handle,
        "sources": [{"source": "granted", "workspace": "ws-a"}]}});
    println!("h224 a grant: reach {}", second.exchange(&reach));
    println!(
        "h224 a grant: workspace row {}",
        one(&mut second, &handle, "zq0100x", &granted)
    );
    println!(
        "h224 a grant: own row of p-1 {}",
        one(&mut second, &handle, "zq0700x", &granted)
    );
    let end = json!({"end": {"request_id": "e-1", "handle": handle, "source": "granted"}});
    println!("h224 a grant taken back: end {}", second.exchange(&end));
    println!(
        "h224 a grant taken back: workspace row {}",
        one(&mut second, &handle, "zq0100x", &granted)
    );
    let all = json!({"end": {"request_id": "e-2", "handle": handle}});
    println!("h224 the binding ended: end {}", second.exchange(&all));
    println!(
        "h224 the binding ended: {}",
        one(&mut second, &handle, "zq0100x", &memory)
    );
    assert_eq!(second.finish().0, 0);

    // Where one reference's metadata and the host's key of it stand, and what an erase of its record leaves.
    places(
        &root,
        "metadata of reference 100",
        "zq0100x",
        &[&title(100)],
    );
    places(
        &root,
        "host key and revision of reference 100",
        "doc/0100@141",
        &[&lineage(100)],
    );
    let erase = [
        "--workspace",
        "ws-a",
        "--key",
        key.as_str(),
        "--operator",
        "op-1",
    ];
    println!(
        "h224 erase-record: {:?}",
        ended(erase_command(&root, &erase))
    );
    places(
        &root,
        "metadata of reference 100 behind its erase",
        "zq0100x",
        &[&title(100)],
    );
    places(
        &root,
        "host key and revision of reference 100 behind its erase",
        "doc/0100@141",
        &[&lineage(100)],
    );
    let (mut gateway, handle, _) = bound(&root, "ws-a", "p-1", &[2], &memory);
    println!(
        "h224 behind the erase: find {}",
        one(&mut gateway, &handle, "zq0100x", &memory)
    );
    println!(
        "h224 behind the erase: read {}",
        gateway.exchange(&read(&handle, "memory", key, *revision))
    );
    assert_eq!(gateway.finish().0, 0);
    // The operator's erase of a row that is one principal's own, which the command's route does not reach.
    let (own, _) = &written[700];
    let erase = [
        "--workspace",
        "ws-a",
        "--key",
        own.as_str(),
        "--operator",
        "op-1",
    ];
    let erased = ended(erase_command(&root, &erase));
    println!("h224 erase-record of p-1's own reference row 700: {erased:?}");
    let own_title = title(700);
    places(
        &root,
        "metadata of p-1's own reference 700 behind that erase",
        "zq0700x",
        &[&own_title],
    );

    // What a delete of the workspace's memory leaves of another reference, and what a restart behind it serves.
    let delete = ["--workspace", "ws-a", "--operator", "op-1"];
    println!(
        "h224 delete-memory: {:?}",
        ended(delete_command(&root, &delete))
    );
    let (mut gateway, handle, _) = bound(&root, "ws-a", "p-1", &[2], &memory);
    println!(
        "h224 behind the delete: find {}",
        one(&mut gateway, &handle, "zq0200x", &memory)
    );
    assert_eq!(gateway.finish().0, 0);
    places(
        &root,
        "metadata of reference 200 behind the delete",
        "zq0200x",
        &[&title(200)],
    );
    places(
        &root,
        "host key and revision of reference 200 behind the delete",
        "doc/0200@241",
        &[&lineage(200)],
    );
    build.restart();
    let (gone_size, gone_rows) = (size(&root), rows(&root));
    println!(
        "h224 size behind the delete and a restart: {} files, {} bytes",
        gone_size.0, gone_size.1
    );
    grown("behind the delete", &behind_rows, &gone_rows);
    places(
        &root,
        "metadata of reference 200 behind the delete and a restart",
        "zq0200x",
        &[&title(200)],
    );
    places(
        &root,
        "host key of reference 200 behind the delete and a restart",
        "doc/0200@241",
        &[&lineage(200)],
    );
    build.provider.stop().expect("the daemon stops");
}

/// A model of the home "a row of its own", for its cost alone: one table in a SQLite file of its own, in the journal
/// mode and with the sync of a durable store, with no daemon, no gateway and no wire around it. Each of a thousand
/// hand-ins is a transaction of its own, as a `write` is. A Find is one read of the principal's rows and the
/// contract's reference ranking over their metadata. The row holds the host's key, its revision and the permitted
/// metadata, and no column for a digest or a length.
#[test]
fn a_reference_kept_as_a_row_of_its_own_in_a_model_store() {
    let directory = private_dir();
    let path = directory.path().join("references.sqlite");
    let store = Connection::open(&path).expect("the model store");
    store
        .pragma_update(None, "journal_mode", "WAL")
        .expect("the journal mode");
    store
        .pragma_update(None, "synchronous", "FULL")
        .expect("the sync");
    let table = "CREATE TABLE host_references(workspace TEXT NOT NULL, principal TEXT NOT NULL, key TEXT NOT NULL,
        revision INTEGER NOT NULL, fields TEXT NOT NULL, written INTEGER NOT NULL,
        PRIMARY KEY(workspace, principal, key)) STRICT, WITHOUT ROWID";
    store.execute(table, []).expect("the table");
    let hand_in = "INSERT INTO host_references VALUES (?1, ?2, ?3, ?4, ?5, ?6)
        ON CONFLICT(workspace, principal, key) DO UPDATE SET revision = excluded.revision,
        fields = excluded.fields, written = excluded.written";
    let started = Instant::now();
    for at in 0..1000_usize {
        let row = rusqlite::params![
            "ws-a",
            "p-1",
            format!("doc/{at:04}"),
            41 + at as i64,
            title(at),
            at as i64
        ];
        store.execute(hand_in, row).expect("a hand-in");
    }
    let spent = started.elapsed().as_secs_f64() * 1000.0;
    println!(
        "h224 model: 1,000 hand-ins, each a transaction, in {spent:.1} ms ({:.3} ms each)",
        spent / 1000.0
    );
    store
        .execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
        .expect("a checkpoint");
    let bytes = std::fs::metadata(&path).expect("the model store").len();
    println!(
        "h224 model: {bytes} bytes for 1,000 references, {} bytes a reference",
        bytes / 1000
    );

    let mut spent = Vec::new();
    for _ in 0..30 {
        let started = Instant::now();
        let read = "SELECT key, revision, fields FROM host_references WHERE workspace = ?1 AND principal = ?2";
        let mut read = store.prepare_cached(read).expect("the read");
        let held = read.query_map(["ws-a", "p-1"], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
            ))
        });
        let held: Vec<(String, i64, String)> = (held.expect("the rows"))
            .map(|row| row.expect("a row"))
            .collect();
        let entries: Vec<portable_contract::RankEntry<'_>> = (held.iter())
            .map(|(key, _, fields)| portable_contract::RankEntry {
                text: fields,
                recency: 0,
                id: key.as_bytes(),
            })
            .collect();
        let top = portable_contract::rank("harbor ledger", 32, &entries);
        spent.push(started.elapsed().as_secs_f64() * 1000.0);
        let first: Vec<&str> = top.iter().take(2).map(|at| held[*at].0.as_str()).collect();
        assert_eq!((top.len(), first), (32, vec!["doc/0000", "doc/0001"]));
    }
    spent.sort_by(f64::total_cmp);
    println!(
        "h224 model: a read of 1,000 rows and their ranking: n=30 min={:.3} median={:.3} max={:.3} ms",
        spent[0], spent[15], spent[29]
    );
}

/// A host's key that reads as a secret, kept as text of a memory row: what the build stores and answers of it. The
/// rows hold made-up keys of the forms of a cloud access key id and of a hosting token, in the lineage and in the
/// summary. The test prints each seeding's outcome and what a Find and a Read answer.
#[test]
fn a_hosts_key_that_reads_as_a_secret_in_a_memory_rows_text() {
    let mut build = Build::started();
    let root = build.root();
    let cloud = format!("AKIA{}", "Q3EGUKX7ZP4WN2LV");
    let keys = [
        ("cloud-in-both", cloud.clone(), true, true),
        ("cloud-in-lineage", cloud.clone(), false, true),
        ("cloud-in-summary", cloud, true, false),
        (
            "token",
            format!("ghp_{}", "R7mK2pXw9LqZ4vN8sT1yB6cD3fH5jG0aE2uW"),
            true,
            true,
        ),
        ("plain", "doc/plain-7".to_owned(), true, true),
    ];
    let (mut gateway, handle, _) = bound(&root, "ws-s", "p-1", &[2], &["memory"]);
    for (form, key, in_summary, in_lineage) in &keys {
        let named = |holds: &bool| if *holds { key.as_str() } else { "doc/other" };
        let summary = format!(
            "zqsecret{form}x the record {} of the host",
            named(in_summary)
        );
        let lineage = format!("host_reference:{}@7", named(in_lineage));
        let line = statement(
            "ws-s",
            &format!("reference-{form}"),
            ["REFERENCE", &summary, "", &lineage],
            None,
            false,
        );
        let (status, printed, error) = ended(seeding_command(&root, &line.to_string()));
        println!(
            "h224 secret-shaped key ({form}): seeding status {status} {} {}",
            printed.trim(),
            error.trim()
        );
        let Ok(written) = serde_json::from_str::<Value>(printed.trim()) else {
            continue;
        };
        let found = gateway.exchange(&find(&handle, &format!("zqsecret{form}x"), &["memory"], 8));
        println!("h224 secret-shaped key ({form}): find {found}");
        let object = written["object_id"].as_str().expect("an object id");
        let answer = gateway.exchange(&read(&handle, "memory", object, 1));
        println!("h224 secret-shaped key ({form}): read {answer}");
        let kept = answer["content"]["summary"]
            .as_str()
            .is_some_and(|text| text.contains(key.as_str()));
        let named = answer["provenance"]["lineage"]
            .as_str()
            .is_some_and(|text| text.contains(key.as_str()));
        println!(
            "h224 secret-shaped key ({form}): the key stands in the answered summary: {kept}, in the lineage: {named}"
        );
    }
    assert_eq!(gateway.finish().0, 0);
    build.provider.stop().expect("the daemon stops");
}

/// A gateway of the prototype, which keeps references in an index of its own: `eidnara-host gateway` with the
/// prototype's switch in its environment, bound as [`bound`] binds one.
fn keeping(
    root: &Path,
    workspace: &str,
    principal: &str,
    versions: &[u32],
    sources: &[&str],
) -> (GatewayProcess, String, Value) {
    let mut command = gateway_process::gateway_command(root, &[]);
    command.env("EIDNARA_PROTOTYPE_HOST_REFERENCES", "1");
    let mut gateway = GatewayProcess::spawn(command);
    let request = json!({"bind": {"request_id": "b-1", "versions": versions, "workspace": workspace,
        "principal": principal, "host_session": "s-1", "sources": sources,
        "operations": ["find", "read", "write", "reach", "end"]}});
    let answer = gateway.exchange(&request);
    let handle = handle_of(&answer, "b-1");
    (gateway, handle, answer)
}

/// A `write` of the form `refer` on the references: the host's key and revision of its record `at`, and its title. The
/// request's id is no part of its `write_id`, as the contract asks of a client, so a log that holds the one holds
/// nothing of the other.
fn refer(handle: &str, write_id: &str, at: usize, revision: u64) -> Value {
    json!({"write": {"request_id": write_id.replacen('w', "q", 1), "handle": handle, "source": "host_references",
        "write_id": write_id, "deadline_ms": 5000,
        "refer": {"key": format!("doc/{at:04}"), "revision": revision, "fields": [title(at)]}}})
}

fn retire(handle: &str, write_id: &str, at: usize, revision: u64) -> Value {
    json!({"write": {"request_id": write_id.replacen('w', "q", 1), "handle": handle, "source": "host_references",
        "write_id": write_id, "deadline_ms": 5000,
        "retire": {"key": format!("doc/{at:04}"), "revision": revision}}})
}

/// The bytes of a host's record: a number that no other part of the run writes, so a scan for its digits finds a kept
/// length.
const HOST_CONTENT_BYTES: usize = 219_409;

/// The content of the host's record `at`, which the host keeps and never sends: a word of its own in every one.
fn content(at: usize) -> String {
    let paragraph =
        format!("the wolfsbane paragraph of record {at}, which no provider is handed. ");
    let mut content = paragraph.repeat(HOST_CONTENT_BYTES / paragraph.len() + 1);
    content.truncate(HOST_CONTENT_BYTES);
    content
}

/// The times a file under the data root holds `needle`, summed over the prototype's index files.
fn held_in_index(root: &Path, needle: &str) -> usize {
    let files = data_root::contents(root);
    let index = files
        .iter()
        .filter(|(below, _)| below.contains("portable-references"));
    let count = |bytes: &Vec<u8>| {
        bytes
            .windows(needle.len())
            .filter(|window| *window == needle.as_bytes())
            .count()
    };
    index.map(|(_, bytes)| count(bytes)).sum()
}

/// The prototype on a real build: a gateway that keeps references in an index of its own. One thousand references are
/// handed in by `refer` beside sixty memories. The test prints Bind's capabilities, the time of the hand-ins and of a
/// Find over them, what a Find and a Read answer, what the host's reread finds, what a second principal, a binding of
/// version 1, a second workspace, a grant and a gateway without the prototype are answered, what an `end`, a restart,
/// an operator's erase and delete and a `retire` leave, the bytes a reference, and where a scan finds the host's
/// content, its digest and its length (nowhere), and the key and the metadata (in the index alone).
#[test]
fn the_prototype_keeps_references_in_the_gateways_own_index_on_a_real_build() {
    let mut build = Build::started();
    let root = build.root();
    let text = |at: usize| format!("harbor note {at} about the lantern by the pier");
    let memories: Vec<Value> = (0..60)
        .map(|at| {
            statement(
                "ws-a",
                &format!("memory-{at}"),
                ["FACT", &text(at), "", "eidnara_memory"],
                None,
                false,
            )
        })
        .collect();
    seed_all(&root, &memories);
    all_published(&root, 60);
    build.restart();
    let before = size(&root);
    println!(
        "h224 prototype: size with 60 memories: {} files, {} bytes",
        before.0, before.1
    );

    let sources = ["memory", "host_records", "host_references"];
    let (mut gateway, handle, answer) = keeping(&root, "ws-a", "p-1", &[1, 2], &sources);
    println!("h224 prototype bind: {}", answer["capabilities"]);
    let mut spent = Vec::new();
    for at in 0..1000 {
        let started = Instant::now();
        let written = gateway.exchange(&refer(&handle, &format!("w-{at}"), at, 41 + at as u64));
        spent.push(started.elapsed().as_secs_f64() * 1000.0);
        assert_eq!(written["outcome"], "written", "{written}");
    }
    let whole: f64 = spent.iter().sum();
    spent.sort_by(f64::total_cmp);
    println!(
        "h224 prototype: 1,000 hand-ins in {whole:.0} ms: first {:.2}, median {:.2}, last decile from {:.2}, max {:.2} ms",
        spent[0], spent[500], spent[900], spent[999]
    );
    let behind = size(&root);
    let more = behind.1 - before.1;
    println!(
        "h224 prototype: size with 1,000 references more: {} files, {} bytes; {} bytes a reference",
        behind.0,
        behind.1,
        more / 1000
    );

    let both = ["memory", "host_references"];
    series(
        &mut gateway,
        &handle,
        "prototype-60-memories",
        &["memory"],
        None,
    );
    series(
        &mut gateway,
        &handle,
        "prototype-60-memories-1000-references",
        &both,
        None,
    );
    let only_references = find(&handle, TOP_REFERENCES, &["host_references"], 32);
    for run in 1..=2 {
        timed(
            &mut gateway,
            &only_references,
            &format!("prototype-1000-references-alone-run-{run}"),
            30,
        );
    }
    // A host's key of the form of a cloud access key id, which a memory row's lineage refuses and its summary masks.
    let cloud = format!("AKIA{}", "Q3EGUKX7ZP4WN2LV");
    let secret = json!({"write": {"request_id": "q-cloud", "handle": handle, "source": "host_references",
        "write_id": "w-cloud", "deadline_ms": 5000,
        "refer": {"key": cloud, "revision": 7, "fields": ["zqcloudx the record of the host"]}}});
    println!(
        "h224 prototype a key that reads as a secret: refer {}",
        gateway.exchange(&secret)
    );
    let found = gateway.exchange(&find(&handle, "zqcloudx", &["host_references"], 3));
    println!("h224 prototype a key that reads as a secret: find {found}");
    assert_eq!(found["results"][0]["key"], json!(cloud), "{found}");
    let first = gateway.exchange(&find(&handle, "harbor ledger", &both, 3));
    println!("h224 prototype find beside memories: {first}");
    let one_found = gateway.exchange(&find(&handle, "zq0100x harbor", &both, 3));
    println!("h224 prototype find of one beside memories: {one_found}");
    assert_eq!(
        one_found["results"][0],
        json!({"source": "host_references", "key": "doc/0100", "revision": 141}),
        "{one_found}"
    );
    assert_eq!(one_found["results"][1]["source"], "memory", "{one_found}");
    for (key, revision) in [("doc/0100", 141), ("doc/0100", 7), ("doc/9999", 1)] {
        let answer = gateway.exchange(&read(&handle, "host_references", key, revision));
        println!("h224 prototype read {key} at {revision}: {answer}");
    }

    // The host's reread of four results through its own access: the record stands, changed, is gone, or is denied.
    let current = |at: usize| match at {
        101 => Some(142 + 1),
        102 => None,
        _ => Some(41 + at as u64),
    };
    for at in 100..104_usize {
        let found = gateway.exchange(&find(
            &handle,
            &format!("zq{at:04}x"),
            &["host_references"],
            1,
        ));
        let stored = found["results"][0]["revision"]
            .as_u64()
            .expect("a revision");
        let reread = match current(at) {
            None => "deleted: the host takes the reference back".to_owned(),
            Some(_) if at == 103 => "denied to this principal: the host shows nothing".to_owned(),
            Some(revision) if revision == stored => {
                format!("the same: the host uses its {} bytes", content(at).len())
            }
            Some(revision) => {
                format!("changed to {revision}: the host hands the reference in again")
            }
        };
        println!("h224 prototype reread doc/{at:04} at {stored}: {reread}");
    }
    let again = gateway.exchange(&refer(&handle, "w-again", 101, 143));
    let gone = gateway.exchange(&retire(&handle, "w-gone", 102, 143));
    println!("h224 prototype behind the reread: refer {again}, retire {gone}");
    let stale = gateway.exchange(&read(&handle, "host_references", "doc/0101", 142));
    let taken = gateway.exchange(&read(&handle, "host_references", "doc/0102", 143));
    println!(
        "h224 prototype behind the reread: read of the old pair {stale}, of the retired one {taken}"
    );
    println!(
        "h224 prototype behind the retire: the index holds the key doc/0102 {} times and its word zq0102x {} times",
        held_in_index(&root, "doc/0102"),
        held_in_index(&root, "zq0102x")
    );
    let sent_again = gateway.exchange(&refer(&handle, "w-again", 101, 143));
    let reused = gateway.exchange(&refer(&handle, "w-again", 101, 144));
    println!(
        "h224 prototype a write sent again: {sent_again}; under its id as another write: {reused}"
    );

    // Who else is answered the reference doc/0100.
    let only = ["host_references"];
    let asked = |gateway: &mut GatewayProcess, handle: &str, sources: &[&str]| {
        let found = one(gateway, handle, "zq0100x", sources);
        let read = gateway.exchange(&read(handle, "host_references", "doc/0100", 141));
        format!("find {found}; read {read}")
    };
    for (who, workspace, principal, versions) in [
        (
            "a second principal of the workspace, version 2",
            "ws-a",
            "p-2",
            &[2][..],
        ),
        ("the same principal, version 1", "ws-a", "p-1", &[1][..]),
        (
            "the same principal in a second workspace",
            "ws-b",
            "p-1",
            &[2][..],
        ),
    ] {
        let (mut other, handle, answer) = keeping(&root, workspace, principal, versions, &sources);
        let listed = answer["capabilities"]
            .as_array()
            .expect("capabilities")
            .len();
        println!(
            "h224 prototype {who}: {listed} capabilities; {}",
            asked(&mut other, &handle, &only)
        );
        assert_eq!(other.finish().0, 0);
    }
    let (mut plain, plain_handle, answer) = bound(&root, "ws-a", "p-1", &[2], &sources);
    let listed = answer["capabilities"]
        .as_array()
        .expect("capabilities")
        .len();
    println!(
        "h224 a gateway without the prototype: {listed} capabilities; {}",
        asked(&mut plain, &plain_handle, &only)
    );
    assert_eq!(plain.finish().0, 0);
    let (mut second, granted, _) = keeping(
        &root,
        "ws-b",
        "p-1",
        &[2],
        &["memory", "granted", "host_references"],
    );
    let reach = json!({"reach": {"request_id": "m-1", "handle": granted,
        "sources": [{"source": "granted", "workspace": "ws-a"}]}});
    println!(
        "h224 prototype a grant of ws-a's memory to ws-b: reach {}",
        second.exchange(&reach)
    );
    println!(
        "h224 prototype a grant: under the alias {}",
        one(&mut second, &granted, "zq0100x", &["granted"])
    );
    println!(
        "h224 prototype a grant: under the references {}",
        one(&mut second, &granted, "zq0100x", &only)
    );
    assert_eq!(second.finish().0, 0);

    // An `end` of the source, the end of the binding, and a restart of the daemon.
    let end = json!({"end": {"request_id": "e-1", "handle": handle, "source": "host_references"}});
    println!(
        "h224 prototype end of the source: {}",
        gateway.exchange(&end)
    );
    println!(
        "h224 prototype behind the end: {}",
        asked(&mut gateway, &handle, &only)
    );
    let (status, left, log) = gateway.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));
    build.restart();
    let (mut gateway, handle, _) = keeping(&root, "ws-a", "p-1", &[2], &sources);
    println!(
        "h224 prototype behind a restart and a new gateway: {}",
        asked(&mut gateway, &handle, &only)
    );

    // Where the host's content, the key and the metadata stand: under the data root and in the gateway's log.
    let (kept, sent) = (content(100), title(100));
    let length = kept.len().to_string();
    let absent = [
        places(&root, "the host's content", "wolfsbane", &[&kept]),
        places(&root, "the length of the host's content", &length, &[]),
    ];
    assert_eq!(absent, [Vec::<String>::new(), Vec::new()]);
    let metadata = places(&root, "the metadata of doc/0100", "zq0100x", &[&sent]);
    let identifier = places(&root, "the key of doc/0100", "doc/0100", &[]);
    assert!(
        metadata
            .iter()
            .chain(&identifier)
            .all(|place| place.contains("portable-references"))
    );
    let logged = private_dir();
    std::fs::write(logged.path().join("log"), &log).expect("the log");
    for value in ["wolfsbane", "zq0100x", "doc/0100", "w-100", "ws-a", "p-1"] {
        places(
            logged.path(),
            "the gateway's log of 1,000 hand-ins",
            value,
            &[&kept, &sent],
        );
    }
    println!(
        "h224 prototype the gateway's log: {} lines, the last: {}",
        log.lines().count(),
        log.lines().last().unwrap_or("")
    );
    // The gateway's own time for each hand-in, as its log states it.
    let mut own: Vec<u64> = (log.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|line| line["outcome"] == "written")
        .filter_map(|line| line["duration_us"].as_u64())
        .collect();
    let (first, last) = (own[0], own[999]);
    own.sort_unstable();
    println!(
        "h224 prototype the gateway's own time of {} hand-ins: the first {first}, the thousandth {last}, median {}, max {} microseconds",
        own.len(),
        own[own.len() / 2],
        own[own.len() - 1]
    );

    // The operator's erase of one record and delete of the workspace's memory, which know nothing of the index.
    let erase = [
        "--workspace",
        "ws-a",
        "--key",
        "doc/0200",
        "--operator",
        "op-1",
    ];
    println!(
        "h224 prototype erase-record of doc/0200: {:?}",
        ended(erase_command(&root, &erase))
    );
    println!(
        "h224 prototype behind the erase: {}",
        one(&mut gateway, &handle, "zq0200x", &only)
    );
    let delete = ["--workspace", "ws-a", "--operator", "op-1"];
    println!(
        "h224 prototype delete-memory of ws-a: {:?}",
        ended(delete_command(&root, &delete))
    );
    println!(
        "h224 prototype behind the delete, memory: {}",
        one(&mut gateway, &handle, "harbor note", &["memory"])
    );
    println!(
        "h224 prototype behind the delete, references: {}",
        one(&mut gateway, &handle, "zq0300x", &only)
    );
    places(
        &root,
        "the metadata of doc/0300 behind the delete",
        "zq0300x",
        &[&title(300)],
    );
    // The same delete of a launch that knows the prototype, which takes the workspace's index with it.
    let delete = ["--workspace", "ws-a", "--operator", "op-2"];
    let mut taught = delete_command(&root, &delete);
    taught.env("EIDNARA_PROTOTYPE_HOST_REFERENCES", "1");
    println!(
        "h224 prototype delete-memory of ws-a by a launch that knows the index: {:?}",
        ended(taught)
    );
    println!(
        "h224 prototype behind that delete, references: {}",
        one(&mut gateway, &handle, "zq0300x", &only)
    );
    let left = [
        places(
            &root,
            "the metadata of doc/0300 behind that delete",
            "zq0300x",
            &[&title(300)],
        ),
        places(
            &root,
            "the key of doc/0300 behind that delete",
            "doc/0300",
            &[],
        ),
    ];
    assert_eq!(left, [Vec::<String>::new(), Vec::new()]);
    assert_eq!(gateway.finish().0, 0);
    build.provider.stop().expect("the daemon stops");
}

/// The user's switch that turns a project's memory off, and the prototype's index. A project whose own file sets
/// `memory.enabled` to `false` is bound by a gateway of the prototype; a second project with no such file is the
/// control. The test prints what the seeding mode answers for each, what a Find of `memory` answers, what a `refer`
/// answers, what a Find of the references answers, and where the handed-in metadata stands. The contract says of a
/// binding made while memory is turned off that it writes nothing and that a `write` under it answers `denied`.
#[test]
fn a_reference_handed_in_under_a_binding_made_while_memory_is_off() {
    let mut build = Build::started();
    let root = build.root();
    for (name, file) in [
        ("off", Some(r#"{"memory": {"enabled": false}}"#)),
        ("on", None),
    ] {
        let project = build.scratch.path().join(format!("project-{name}"));
        std::fs::create_dir_all(project.join(".eidnara")).expect("the project's directory");
        if let Some(file) = file {
            std::fs::write(project.join(".eidnara/eidnara.jsonc"), file)
                .expect("the project's file");
        }
        let project = std::fs::canonicalize(&project).expect("the project resolves");
        let workspace = format!("ws-{name}");
        let mut line = statement(
            &workspace,
            "memory-1",
            ["FACT", "the harbor note", "", "eidnara_memory"],
            None,
            false,
        );
        line["directory"] = json!(project);
        line["existing_project"] = json!(true);
        let seeded = ended(seeding_command(&root, &line.to_string()));
        println!("h224 memory {name}: the seeding mode answers {seeded:?}");

        let mut command = gateway_process::gateway_command(&root, &[]);
        command.env("EIDNARA_PROTOTYPE_HOST_REFERENCES", "1");
        let mut gateway = GatewayProcess::spawn(command);
        let bind = json!({"bind": {"request_id": "b-1", "versions": [2], "workspace": workspace,
            "principal": "p-1", "host_session": "s-1", "sources": ["memory", "host_references"],
            "operations": ["find", "read", "write"], "directory": project, "existing_project": true}});
        let handle = handle_of(&gateway.exchange(&bind), "b-1");
        println!(
            "h224 memory {name}: find of memory {}",
            one(&mut gateway, &handle, "harbor", &["memory"])
        );
        let at = if file.is_some() { 100 } else { 200 };
        let word = format!("zq{at:04}x");
        let handed = gateway.exchange(&refer(&handle, "w-1", at, 41 + at as u64));
        println!("h224 memory {name}: refer {handed}");
        println!(
            "h224 memory {name}: find of the references {}",
            one(&mut gateway, &handle, &word, &["host_references"])
        );
        assert_eq!(gateway.finish().0, 0);
        places(
            &root,
            &format!("the metadata handed in with memory {name}"),
            &word,
            &[],
        );
    }
    build.provider.stop().expect("the daemon stops");
}

/// Three rules of the prototype on a real build that the larger test does not reach. Two gateways of one workspace and
/// principal hand in two hundred references each at once, and the index holds all four hundred. A reference, a
/// candidate and a memory that hold one term each stand in one ranked list: the memory first, then the candidate and
/// the reference in the byte order of their keys. And an alias that a `reach` maps under the references' name stays an
/// alias: a Find of it answers the other workspace's memory, and a `refer` under it is denied.
#[test]
fn two_writers_one_ranked_list_and_an_alias_under_the_sources_name() {
    let mut build = Build::started();
    let root = build.root();
    let sources = ["memory", "host_records", "host_references"];
    let hand_in = |first: usize| {
        let root = &root;
        move || {
            let (mut gateway, handle, _) = keeping(root, "ws-two", "p-1", &[2], &sources);
            for at in first..first + 200 {
                let written =
                    gateway.exchange(&refer(&handle, &format!("w-{at}"), at, 41 + at as u64));
                assert_eq!(written["outcome"], "written", "{written}");
            }
            assert_eq!(gateway.finish().0, 0);
        }
    };
    std::thread::scope(|scope| {
        let writers = [scope.spawn(hand_in(0)), scope.spawn(hand_in(200))];
        for writer in writers {
            writer.join().expect("a writer");
        }
    });
    let held = held_in_index(&root, "harbor ledger sheet zq");
    println!("h224 two gateways handed in 200 references each at once: the index holds {held}");
    assert_eq!(held, 400);

    let memory = statement(
        "ws-one",
        "memory-1",
        ["FACT", "the harbor note", "", "eidnara_memory"],
        None,
        false,
    );
    seed(&root, &memory);
    let (mut gateway, handle, _) = keeping(&root, "ws-one", "p-1", &[2], &sources);
    let handed = gateway.exchange(&refer(&handle, "w-1", 2, 43));
    assert_eq!(handed["outcome"], "written", "{handed}");
    let mut request = find(&handle, "harbor", &sources, 32);
    request["find"]["candidates"] = json!([
        {"source": "host_records", "key": "doc/0001", "revision": 7, "fields": ["the harbor candidate"]},
        {"source": "host_records", "key": "doc/0003", "revision": 9, "fields": ["the harbor candidate"]}]);
    let found = gateway.exchange(&request);
    println!("h224 one ranked list: {found}");
    let order: Vec<(&str, &str)> = (found["results"].as_array().expect("results").iter())
        .map(|result| {
            (
                result["source"].as_str().unwrap_or(""),
                result["key"].as_str().unwrap_or(""),
            )
        })
        .collect();
    assert_eq!(order[0].0, "memory", "{found}");
    let behind = [
        ("host_records", "doc/0001"),
        ("host_references", "doc/0002"),
        ("host_records", "doc/0003"),
    ];
    assert_eq!(order[1..], behind, "{found}");
    assert_eq!(gateway.finish().0, 0);

    let (mut gateway, handle, _) = keeping(
        &root,
        "ws-other",
        "p-1",
        &[2],
        &["memory", "host_references"],
    );
    let reach = json!({"reach": {"request_id": "m-1", "handle": handle,
        "sources": [{"source": "host_references", "workspace": "ws-one"}]}});
    println!(
        "h224 an alias under the name: reach {}",
        gateway.exchange(&reach)
    );
    println!(
        "h224 an alias under the name: find {}",
        one(&mut gateway, &handle, "harbor", &["host_references"])
    );
    println!(
        "h224 an alias under the name: refer {}",
        gateway.exchange(&refer(&handle, "w-2", 5, 46))
    );
    assert_eq!(gateway.finish().0, 0);
    build.provider.stop().expect("the daemon stops");
}

/// How the prototype's whole-file index grows: the time of a Find of the references alone, of a Find beside the
/// memory, of a Find with the shortest deadline, and of one more hand-in, with 1,000, 10,000 and 100,000 references of
/// one principal in one workspace. The test writes the index in the prototype's own form in place of the file that one
/// real hand-in made, so that the larger sizes take no thousands of hand-ins.
#[test]
fn a_find_and_a_hand_in_as_the_prototypes_index_grows() {
    let mut build = Build::started();
    let root = build.root();
    let memory = statement(
        "ws-grown",
        "memory-1",
        ["FACT", "the harbor note", "", "eidnara_memory"],
        None,
        false,
    );
    seed(&root, &memory);
    let sources = ["memory", "host_references"];
    let (mut gateway, handle, _) = keeping(&root, "ws-grown", "p-1", &[2], &sources);
    let first = gateway.exchange(&refer(&handle, "w-first", 0, 41));
    assert_eq!(first["outcome"], "written", "{first}");
    let directory = root.join("eidnara/portable-references");
    let index = (std::fs::read_dir(&directory).expect("the index's directory"))
        .map(|entry| entry.expect("an entry").path())
        .find(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .expect("the index file");
    for count in [1_000_usize, 10_000, 100_000] {
        let references: Vec<Value> = (0..count)
            .map(|at| {
                json!({"principal": "p-1", "key": format!("doc/{at:06}"), "revision": 41 + at,
                "fields": [title(at)]})
            })
            .collect();
        let written = json!({"references": references, "effects": []}).to_string();
        std::fs::write(&index, &written).expect("the grown index");
        println!(
            "h224 grown index: {count} references in a file of {} bytes",
            written.len()
        );
        let alone = find(&handle, TOP_REFERENCES, &["host_references"], 32);
        timed(
            &mut gateway,
            &alone,
            &format!("grown-{count}-references-alone"),
            10,
        );
        let beside = find(&handle, TOP_REFERENCES, &sources, 32);
        timed(
            &mut gateway,
            &beside,
            &format!("grown-{count}-references-beside-memory"),
            10,
        );
        let mut short = find(&handle, TOP_REFERENCES, &["host_references"], 32);
        short["find"]["request_id"] = json!(format!("short-{count}"));
        short["find"]["deadline_ms"] = json!(1);
        let started = Instant::now();
        let answer = gateway.exchange(&short);
        println!(
            "h224 grown index: {count} references, a Find with a deadline of 1 ms answers {} after {:.2} ms",
            answer["sources"],
            started.elapsed().as_secs_f64() * 1000.0
        );
        let mut spent = Vec::new();
        for at in 0..5 {
            let started = Instant::now();
            let handed =
                gateway.exchange(&refer(&handle, &format!("w-{count}-{at}"), count + at, 7));
            spent.push(started.elapsed().as_secs_f64() * 1000.0);
            assert_eq!(handed["outcome"], "written", "{handed}");
        }
        spent.sort_by(f64::total_cmp);
        println!(
            "h224 grown index: {count} references, one more hand-in takes a median {:.2} ms (n=5)",
            spent[2]
        );
    }
    assert_eq!(gateway.finish().0, 0);
    build.provider.stop().expect("the daemon stops");
}

/// What a tool caller is told of a reference through the gateway's tool mode. A gateway of the prototype hands one
/// reference in; a second one, started in the tool mode with the same switch, is asked by a tool caller to find it and
/// to read it. The test prints the sentence that the tool mode puts beside each answer, which is what a model reads as
/// its next step.
#[test]
fn what_the_tool_mode_tells_a_caller_of_a_reference() {
    let mut build = Build::started();
    let root = build.root();
    let sources = ["memory", "host_references"];
    let (mut gateway, handle, _) = keeping(&root, "ws-tool", "p-1", &[2], &sources);
    let handed = gateway.exchange(&refer(&handle, "w-1", 100, 141));
    assert_eq!(handed["outcome"], "written", "{handed}");
    assert_eq!(gateway.finish().0, 0);

    let bind = json!({"request_id": "b-1", "versions": [2], "workspace": "ws-tool", "principal": "p-1",
        "host_session": "s-2", "sources": sources, "operations": ["find", "read"]});
    let mut command = gateway_process::gateway_command(&root, &["--tools", &bind.to_string()]);
    command.env("EIDNARA_PROTOTYPE_HOST_REFERENCES", "1");
    let mut tools = GatewayProcess::spawn(command);
    let offer = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "h224", "version": "0"}}});
    let served = tools.exchange(&offer);
    assert_eq!(
        served["result"]["protocolVersion"], "2025-11-25",
        "{served}"
    );
    tools.send(
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
            .to_string()
            .as_bytes(),
    );
    let calls = [
        (
            "memory_find",
            json!({"query": "zq0100x", "sources": ["host_references"], "limit": 3}),
        ),
        (
            "memory_find",
            json!({"query": "zq0100x", "sources": sources, "limit": 3}),
        ),
        (
            "memory_read",
            json!({"source": "host_references", "key": "doc/0100", "revision": 141}),
        ),
    ];
    for (id, (tool, arguments)) in calls.into_iter().enumerate() {
        let call = json!({"jsonrpc": "2.0", "id": id + 2, "method": "tools/call",
            "params": {"name": tool, "arguments": arguments}});
        let answer = tools.exchange(&call);
        let blocks = &answer["result"]["content"];
        println!(
            "h224 tool mode {tool} {arguments}: the answer {}",
            blocks[0]["text"]
        );
        println!(
            "h224 tool mode {tool}: the caller is told {}",
            blocks[1]["text"]
        );
    }
    assert_eq!(tools.finish().0, 0);
    build.provider.stop().expect("the daemon stops");
}

/// The home "a memory row" with the host's key and revision in the rationale in place of the lineage: the one text
/// beside the summary that an erase replaces. The test prints what a Read answers of such a row, where a scan finds the
/// host's key and revision ahead of an erase, behind the record's erase and behind the workspace's delete, and what a
/// key that reads as a secret becomes there.
#[test]
fn a_reference_row_whose_rationale_names_the_hosts_record() {
    let mut build = Build::started();
    let root = build.root();
    let row = |at: usize, pair: &str| {
        let rationale = format!("host_reference:{pair}");
        let memory = ["REFERENCE", &title(at), &rationale, "host_reference"];
        statement(
            "ws-r",
            &format!("reference-{at}"),
            memory,
            Some("p-1"),
            false,
        )
    };
    let (first, _) = seed(&root, &row(100, "doc/0100@141"));
    seed(&root, &row(200, "doc/0200@241"));
    let cloud = format!("AKIA{}@7", "Q3EGUKX7ZP4WN2LV");
    let secret = ended(seeding_command(&root, &row(300, &cloud).to_string()));
    println!("h224 rationale: a key that reads as a secret, seeding {secret:?}");
    all_published(&root, 2);
    let (mut gateway, handle, _) = bound(&root, "ws-r", "p-1", &[2], &["memory"]);
    println!(
        "h224 rationale: read {}",
        gateway.exchange(&read(&handle, "memory", &first, 1))
    );
    if let Ok(written) = serde_json::from_str::<Value>(secret.1.trim()) {
        let key = written["object_id"].as_str().expect("an object id");
        println!(
            "h224 rationale: read of the secret-like one {}",
            gateway.exchange(&read(&handle, "memory", key, 1))
        );
    }
    assert_eq!(gateway.finish().0, 0);
    {
        use sha2::Digest as _;
        let summary = title(100);
        println!(
            "h224 rationale: the summary of row 100 is {} bytes and its SHA-256 is {:x}",
            summary.len(),
            sha2::Sha256::digest(&summary)
        );
    }
    artifacts(&root, "ahead of the erase");
    places(
        &root,
        "rationale: the host's pair ahead of an erase",
        "doc/0100@141",
        &["host_reference:doc/0100@141"],
    );
    let erase = [
        "--workspace",
        "ws-r",
        "--key",
        first.as_str(),
        "--operator",
        "op-1",
    ];
    println!(
        "h224 rationale: erase-record {:?}",
        ended(erase_command(&root, &erase)).1
    );
    artifacts(&root, "behind the erase");
    places(
        &root,
        "rationale: the host's pair behind the erase",
        "doc/0100@141",
        &["host_reference:doc/0100@141"],
    );
    places(
        &root,
        "rationale: the metadata behind the erase",
        "zq0100x",
        &[&title(100)],
    );
    let delete = ["--workspace", "ws-r", "--operator", "op-1"];
    println!(
        "h224 rationale: delete-memory {:?}",
        ended(delete_command(&root, &delete)).1
    );
    build.restart();
    artifacts(&root, "behind the delete and a restart");
    places(
        &root,
        "rationale: the second pair behind the delete and a restart",
        "doc/0200@241",
        &["host_reference:doc/0200@241"],
    );
    places(
        &root,
        "rationale: the second row's metadata behind the delete and a restart",
        "zq0200x",
        &[&title(200)],
    );
    build.provider.stop().expect("the daemon stops");
}

/// Prints the kernel store's artifact rows at a moment: each one's digest, the length of its bytes and whether a
/// later commit ended it.
fn artifacts(root: &Path, when: &str) {
    let store = root.join("eidnara/context/kernel/kernel.sqlite");
    let store = Connection::open_with_flags(store, OpenFlags::SQLITE_OPEN_READ_ONLY);
    let store = store.expect("the kernel's store opens");
    let rows =
        "SELECT artifact_digest, byte_length, invalidated_commit_seq IS NOT NULL FROM evidence_meta
        ORDER BY created_commit_seq, evidence_id";
    let mut rows = store.prepare(rows).expect("the artifact rows");
    let rows = rows.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, bool>(2)?,
        ))
    });
    for row in rows.expect("the rows") {
        let (digest, length, ended) = row.expect("a row");
        println!("h224 artifact row {when}: digest {digest} of {length} bytes, ended: {ended}");
    }
}

/// The conformance crate's case files of release 1 and of version 2 on a build whose every gateway is one of the
/// prototype, so that a binding of version 2 is listed the references beside `memory` and `host_records`. The test
/// prints for each set how many cases pass, and each case that does not with its reason: what the case files of the
/// release say of a build that lists a third source.
#[test]
fn the_conformance_case_files_on_a_build_that_lists_the_references() {
    use portable_conformance::{CaseResult, fixtures_dir, fixtures_version_2_dir, run_dir};
    for (set, directory) in [
        ("release 1", fixtures_dir()),
        ("version 2", fixtures_version_2_dir()),
    ] {
        let mut build = Build::made(true);
        let report = run_dir(&mut build.provider, &directory, "outside-seat-h224");
        let report = report.expect("the case files load");
        build.provider.stop().expect("the daemon stops");
        let passed = report
            .cases
            .iter()
            .filter(|case| case.result == CaseResult::Pass);
        println!(
            "h224 case files of {set} on a build that lists the references: {} of {} pass",
            passed.count(),
            report.cases.len()
        );
        for case in report
            .cases
            .iter()
            .filter(|case| case.result != CaseResult::Pass)
        {
            let said = format!("{:?}", case.result);
            println!(
                "h224 case files of {set}: {} {}",
                case.name,
                said.chars().take(600).collect::<String>()
            );
        }
    }
}
