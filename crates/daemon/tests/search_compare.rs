//! `eidnara-host search compare` as a process, beside a host in this process. Each expected place follows by hand from the
//! words of the memories and from their order.

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use host_runtime::CancellationToken;
use portable_contract::{BindRequest, MAX_LINE_BYTES, Request, decode_request};
use portable_gateway::{
    Gateway, GatewayConfig, SeedError, SeedMemory, SeedStanding, SeedStatement, Written, seed_as,
};
use serde_json::{Value, json};
use support::gateway_process::private_dir;
use support::in_process_host::{start_host, watchdog};

const WORKSPACE: &str = "ws-compared";

/// A running host whose stores and socket stand under a data root of the test's own.
struct Running {
    root: tempfile::TempDir,
    host: tokio::task::JoinHandle<Result<(), host_runtime::HostError>>,
    stop: CancellationToken,
}

impl Running {
    async fn start() -> Self {
        let root = private_dir();
        let stop = CancellationToken::new();
        let host = start_host(root.path(), daemon::Handler::new(), stop.clone()).await;
        let running = Self { root, host, stop };
        // The store opens behind the host's start.
        watchdog(async {
            let open = SeedMemory::tool("FACT", "the store is open");
            while running.try_put("ws-open", "open", open).await.is_err() {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await;
        running
    }

    fn connection_file(&self) -> std::path::PathBuf {
        host_runtime::runtime_dir_path(Some(self.root.path()))
            .unwrap()
            .join(host_runtime::CONNECTION_FILE_NAME)
    }

    async fn seed(
        &self,
        workspace: &str,
        principal: &str,
        statement: SeedStatement<'_>,
        standing: SeedStanding,
    ) -> Result<Written, SeedError> {
        let bind = bind(workspace, principal, 1, &["memory"], &["find"]);
        self.seed_by(&bind, statement, standing).await
    }

    async fn seed_by(
        &self,
        bind: &BindRequest,
        statement: SeedStatement<'_>,
        standing: SeedStanding,
    ) -> Result<Written, SeedError> {
        let config = GatewayConfig::new(self.connection_file());
        seed_as(&config, bind, &statement, standing).await
    }

    async fn try_put(
        &self,
        workspace: &str,
        name: &str,
        memory: SeedMemory<'_>,
    ) -> Result<Written, SeedError> {
        let statement = SeedStatement::Put {
            name,
            memory,
            writer: "seeder",
        };
        self.seed(workspace, "seeder", statement, SeedStanding::Unnamed)
            .await
    }

    /// Writes a memory of [`WORKSPACE`] that everybody there reads, and gives its key.
    async fn put(&self, name: &str, summary: &str) -> String {
        let memory = SeedMemory::tool("FACT", summary);
        let written = self.try_put(WORKSPACE, name, memory).await;
        written.unwrap().object_id
    }

    /// Runs the command for `person` over `questions`, a line each: its status and what it printed.
    fn compare(&self, person: &str, questions: &[Value]) -> (i32, String, String) {
        let lines: Vec<String> = questions.iter().map(Value::to_string).collect();
        let args = ["--workspace", WORKSPACE, "--principal", person];
        self.compare_lines(&args, &lines.join("\n"))
    }

    fn compare_lines(&self, args: &[&str], lines: &str) -> (i32, String, String) {
        let mut input = tempfile::tempfile().unwrap();
        input.write_all(lines.as_bytes()).unwrap();
        std::io::Seek::rewind(&mut input).unwrap();
        let output = compare_command(self.root.path(), args)
            .stdin(input)
            .output();
        let output = output.unwrap();
        let text = |bytes| String::from_utf8(bytes).unwrap();
        (
            output.status.code().unwrap(),
            text(output.stdout),
            text(output.stderr),
        )
    }

    /// The answers of a run that gives each question its line and says nothing else.
    fn answers(&self, person: &str, questions: &[Value]) -> Vec<Value> {
        let (status, stdout, stderr) = self.compare(person, questions);
        assert_eq!((status, stderr.as_str()), (0, ""), "{stdout}");
        let lines = stdout
            .lines()
            .map(|line| serde_json::from_str(line).unwrap());
        let answers: Vec<Value> = lines.collect();
        assert_eq!(answers.len(), questions.len(), "{stdout}");
        answers
    }

    async fn end(self) {
        self.stop.cancel();
        watchdog(self.host).await.unwrap().expect("the host stops");
    }
}

fn compare_command(root: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_eidnara-host"));
    command
        .args(["search", "compare"])
        .args(args)
        .env_clear()
        .env("XDG_DATA_HOME", root);
    command
}

fn bind(
    workspace: &str,
    principal: &str,
    version: u32,
    sources: &[&str],
    operations: &[&str],
) -> BindRequest {
    let owned = |words: &[&str]| words.iter().map(|&word| word.to_owned()).collect();
    BindRequest {
        request_id: "b-1".to_owned(),
        versions: vec![version],
        workspace: workspace.to_owned(),
        principal: principal.to_owned(),
        host_session: "s-1".to_owned(),
        sources: owned(sources),
        operations: owned(operations),
        directory: None,
        existing_project: false,
    }
}

fn record(source: &str, key: &str, revision: u32) -> Value {
    json!({"source": source, "key": key, "revision": revision})
}

/// `record` with the members that `beside` adds.
fn beside(mut record: Value, beside: Value) -> Value {
    let members = beside.as_object().unwrap().clone();
    record.as_object_mut().unwrap().extend(members);
    record
}

/// What a way says of the two sources that the store holds, both read whole.
fn whole() -> Value {
    json!({"sources": [complete("memory", "current"), complete("host_references", "stale")]})
}

fn complete(source: &str, freshness: &str) -> Value {
    json!({"source": source, "outcome": "complete", "freshness": freshness})
}

/// One question over four memories, with room for two in each way. By hand: the query stands as it is written in the first
/// and the last, both of its words apart in the second, and neither in the third; of equal matches the newest goes first.
///
/// Fails on the build that has no such command, on one that answers a phrase by its words, and on one that lists a record
/// once for each way.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn each_way_finds_a_memory_that_the_other_misses_and_one_stands_in_both() {
    let running = Running::start().await;
    let written = running
        .put("written", "A blue harbor, painted in 1901")
        .await;
    let words = running.put("words", "The harbor is blue at noon").await;
    running.put("meant", "Where the ships dock").await;
    let every = running.put("every", "The blue harbor takes ships").await;
    let asked = json!({"query": "blue harbor", "limit": 2});
    let found = |key: &str, rest: Value| beside(record("memory", key, 1), rest);
    let expected = json!({
        "query": "blue harbor",
        "results": [
            found(&every, json!({"exact": 1, "lexical": 1, "not_in": []})),
            found(&written, json!({"exact": 2, "not_in": ["lexical"]})),
            found(&words, json!({"lexical": 2, "not_in": ["exact"]})),
        ],
        "ways": {"exact": whole(), "lexical": whole()},
    });
    assert_eq!(running.answers("ann", &[asked]), [expected]);
    running.end().await;
}

/// By hand: a key names its memory in the exact way alone, also once the memory was corrected, and the line then holds the
/// newer revision under that key; the id of the correction is no key. The text it had, a memory that was retired, and a rejected approach that has expired are
/// found by no way, as no Find finds them. A phrase without a word of two letters is found as it is written alone, and no way
/// calls the references current there.
///
/// Fails on a build that takes the row's own id for the key or answers it as one, that reads rows a Find does not serve, and
/// that asks the exact way for the words.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_key_and_a_phrase_are_found_as_they_stand_and_what_no_find_serves_stands_in_no_way() {
    let running = Running::start().await;
    let put = async |name, memory| running.try_put(WORKSPACE, name, memory).await.unwrap();
    let change = async |statement| {
        let changed = running.seed(WORKSPACE, "seeder", statement, SeedStanding::Unnamed);
        changed.await.unwrap()
    };
    let first = SeedMemory::tool("FACT", "The quay is closed for works");
    let first = put("quay", first).await;
    let second = change(SeedStatement::Correct {
        predecessor: &first,
        memory: SeedMemory::tool("FACT", "The quay is open again"),
        writer: "seeder",
    });
    let second = second.await;
    assert_ne!(second.object_id, first.object_id);
    let gone = put("gone", SeedMemory::tool("FACT", "The mole was built anew")).await;
    change(SeedStatement::Retire {
        memory: &gone,
        writer: "seeder",
    })
    .await;
    let past = "Trigger: fog\nRejected strategy: fog lamps\nRejection reason: glare\nExpires at: 1";
    put("past", SeedMemory::tool("REJECTED_APPROACH", past)).await;
    let sharp = running.put("sharp", "The crane runs on C++ alone").await;

    let quay = |rest: Value| beside(record("memory", &first.object_id, 2), rest);
    let by_exact = json!({"exact": 1, "not_in": ["lexical"]});
    let expected = [
        (first.object_id.as_str(), json!([quay(by_exact.clone())])),
        (
            "The quay is closed for works",
            json!([quay(json!({"lexical": 1, "not_in": ["exact"]}))]),
        ),
        ("The mole was built anew", json!([])),
        ("fog lamps", json!([])),
        (second.object_id.as_str(), json!([])),
        (
            "C++",
            json!([beside(record("memory", &sharp, 1), by_exact)]),
        ),
    ];
    let questions = expected
        .each_ref()
        .map(|(query, _)| json!({"query": query}));
    for (answer, (query, results)) in running.answers("ann", &questions).iter().zip(expected) {
        assert_eq!(answer["results"], results, "{query}");
        for way in ["exact", "lexical"] {
            assert_eq!(answer["ways"][way], whole(), "{query}");
        }
    }
    running.end().await;
}

/// The line of one person's question is the same, byte for byte, with and without a memory that is kept for another, which
/// would stand first in each way: no record, no place, no count and no word of it changes. The other person's own run
/// finds that memory in each way, and one that names no person does not.
///
/// Fails on a build whose route names no person or the wrong one, on one that takes rows off behind the cut, and on one that
/// answers nothing where no person is named.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn another_persons_memory_changes_no_byte_of_the_line() {
    let running = Running::start().await;
    let shared = running.put("every", "The blue harbor takes ships").await;
    let asked = [
        json!({"query": "blue harbor", "limit": 1}),
        json!({"query": "moorings"}),
    ];
    let lines = asked.each_ref().map(Value::to_string).join("\n");
    let nobody = || running.compare_lines(&["--workspace", WORKSPACE], &lines);
    let ahead = (running.compare("ann", &asked), nobody());
    let own = SeedStatement::Put {
        name: "own",
        memory: SeedMemory::tool("FACT", "Bob's own blue harbor"),
        writer: "bob",
    };
    let own = running.seed(WORKSPACE, "bob", own, SeedStanding::Own).await;
    assert_eq!((running.compare("ann", &asked), nobody()), ahead);
    let (status, stdout, stderr) = &ahead.0;
    assert_eq!((*status, stderr.as_str()), (0, ""), "{stdout}");
    assert!(stdout.contains(&shared), "{stdout}");
    assert_eq!(ahead.1, ahead.0, "nobody reads what everybody does");
    let bobs = running.answers("bob", &asked[..1]);
    let first = json!({"exact": 1, "lexical": 1, "not_in": []});
    let own = record("memory", &own.unwrap().object_id, 1);
    assert_eq!(bobs[0]["results"], json!([beside(own, first)]));
    running.end().await;
}

/// The host's own records enter with the question, and each way ranks them beside the memories and beside the references
/// that stand for the person. A report on them is never `complete`: what they say of the host's system ends with the
/// candidates, and its age is the caller's word. The references are `stale`. Without candidates no way speaks of the source.
/// One cut is made of all sources: a memory that holds the phrase goes ahead of a candidate that does.
///
/// Fails on a build that calls the candidates the whole of the host's system or current, on one that leaves a way out for
/// them, on one that ranks a reference that was taken back, and on one that cuts each source by itself.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_hosts_records_stand_in_each_way_and_are_never_called_complete() {
    let running = Running::start().await;
    hand_in(&running).await;
    let candidate = |key: &str, text: &str| json!({"source": "host_records", "key": key, "revision": 4, "fields": [text]});
    let questions = [
        json!({
            "query": "moorings", "fetched_at_ms": 1_798_855_000_000_u64,
            "candidates": [candidate("T-10", "Where the ships dock"), candidate("T-2", "moorings")],
        }),
        json!({"query": "T-10", "candidates": [candidate("T-10", "Where the ships dock")]}),
        json!({"query": "moorings", "candidates": []}),
        json!({"query": "moorings"}),
    ];
    let answers = running.answers("ann", &questions);
    let both = |place: u32| json!({"exact": place, "lexical": place, "not_in": []});
    let reference = beside(record("host_references", "D-1", 9), both(1));
    let ticket = beside(record("host_records", "T-2", 4), both(2));
    assert_eq!(answers[0]["results"], json!([reference, ticket]));
    let named = json!({"exact": 1, "not_in": ["lexical"]});
    let named = beside(record("host_records", "T-10", 4), named);
    assert_eq!(answers[1]["results"], json!([named]));
    let host = |fetched_at_ms: Value| {
        json!({
            "source": "host_records", "outcome": "partial", "gap": "beyond_candidates",
            "freshness": "unknown", "fetched_at_ms": fetched_at_ms,
        })
    };
    let of_host = [json!(1_798_855_000_000_u64), Value::Null, Value::Null].map(host);
    for way in ["exact", "lexical"] {
        for (answer, host) in answers.iter().zip(&of_host) {
            let mut expected = whole();
            expected["sources"]
                .as_array_mut()
                .unwrap()
                .push(host.clone());
            assert_eq!(answer["ways"][way], expected, "{way}");
        }
        assert_eq!(answers[3]["ways"][way], whole(), "{way}");
    }
    let memory = running.put("every", "The blue harbor takes ships").await;
    let both_hold = json!({
        "query": "blue harbor", "limit": 1, "candidates": [candidate("T-3", "a blue harbor")],
    });
    let first = json!({"exact": 1, "lexical": 1, "not_in": []});
    let first = json!([beside(record("memory", &memory, 1), first)]);
    assert_eq!(running.answers("ann", &[both_hold])[0]["results"], first);
    running.end().await;
}

/// Hands in two references for `ann` that hold the word `moorings`, D-1 and D-2, and takes the second back.
async fn hand_in(running: &Running) {
    let mut gateway = Gateway::new(GatewayConfig::new(running.connection_file()));
    let asked = bind(
        WORKSPACE,
        "ann",
        2,
        &["host_references"],
        &["find", "write"],
    );
    let bound = serde_json::to_value(gateway.bind(&asked).await).unwrap();
    let refer = |key: &str, revision: u32| json!({"refer": {"key": key, "revision": revision, "order": 1, "fields": ["moorings"]}});
    let retire = json!({"retire": {"key": "D-2", "revision": 5, "order": 1}});
    for (at, form) in [refer("D-1", 9), refer("D-2", 5), retire]
        .into_iter()
        .enumerate()
    {
        let write = json!({
            "request_id": "w", "handle": bound["handle"], "source": "host_references",
            "write_id": format!("w-{at}"), "deadline_ms": 5000,
        });
        let line = json!({"write": beside(write, form)}).to_string();
        let Ok(Request::Write(write)) = decode_request(line.as_bytes()) else {
            panic!("{line}");
        };
        let answer = gateway.write(&write, std::time::Instant::now()).await;
        let answer = serde_json::to_value(answer).unwrap();
        assert_eq!(answer["outcome"], "written", "{answer}");
    }
    gateway.close().await;
}

/// A line that is no question ends the run with status 1 and one line on standard error, which names its place and nothing
/// of it. The answers ahead of it stand.
///
/// Fails on a build that answers a question that it did not read whole, that takes a `null` or an array for the member that
/// was meant, that reads a line without an end, or that prints a part of a line.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_line_that_is_no_question_ends_the_run_and_is_not_repeated() {
    let running = Running::start().await;
    let members = "it is no JSON object of a question's members";
    let bounds = "its query, its limit or a candidate is out of a Find's bounds";
    let blank = "its query is blank";
    let wide = format!(r#"{{"query": "zebrine {}"}}"#, "z".repeat(4_096));
    let of_memory = r#"{"query": "zebrine", "candidates": [{"source": "memory", "key": "k", "revision": 1, "fields": []}]}"#;
    let by_place =
        r#"{"query": "zebrine", "candidates": [["host_records", "zebrine", 1, ["zebrine"]]]}"#;
    let endless = "z".repeat(MAX_LINE_BYTES);
    let first = json!({"query": "blue"}).to_string();
    let alone = running.compare_lines(&["--workspace", WORKSPACE], &first);
    assert!(alone.1.starts_with(r#"{"query":"blue","#), "{alone:?}");
    assert_eq!((alone.0, alone.2.as_str()), (0, ""));
    for (line, reason) in [
        ("zebrine", members),
        (r#"{"query": "zebrine", "workspace": "zebrine"}"#, members),
        ("", members),
        (r#"["zebrine", 3, [], 7]"#, members),
        (r#"{"query": "zebrine", "limit": null}"#, members),
        (r#"{"query": "zebrine", "candidates": null}"#, members),
        (by_place, members),
        (&endless, "its line has 16 MiB or more"),
        (r#"{"query": " "}"#, blank),
        (r#"{"query": ""}"#, blank),
        (r#"{"query": "zebrine", "limit": 0}"#, bounds),
        (r#"{"query": "zebrine", "limit": 33}"#, bounds),
        (of_memory, bounds),
        (&wide, bounds),
    ] {
        let lines = format!("{first}\n{line}\n{{\"query\": \"harbor\"}}\n");
        let (status, stdout, stderr) = running.compare_lines(&["--workspace", WORKSPACE], &lines);
        let said = format!("eidnara-host: search compare: question 2: {reason}\n");
        assert_eq!((status, stderr), (1, said), "{line:.80}");
        assert_eq!(stdout, alone.1, "{line:.80}");
    }
    running.end().await;
}

/// Ten records stand in each way where a question gives no limit. With a directory the run is over the project there, under
/// any id of a workspace and under the project's own name in the list of projects; beside the name of another project it ends
/// ahead of the first question.
///
/// Fails on a build with another default or none, on one that reads the workspace in the place of the directory, and on one
/// that answers for another project than the one named.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_directory_names_the_project_and_ten_records_stand_where_no_limit_is_given() {
    let running = Running::start().await;
    let folder = running.root.path().join("yard");
    std::fs::create_dir(&folder).unwrap();
    let folder = folder.canonicalize().unwrap();
    let mapped = BindRequest {
        directory: Some(folder.to_str().unwrap().to_owned()),
        existing_project: true,
        ..bind("any", "seeder", 1, &["memory"], &["find"])
    };
    let mut keys = Vec::new();
    for at in 0..11 {
        let (name, summary) = (format!("crane-{at}"), format!("crane {at} stands"));
        let statement = SeedStatement::Put {
            name: &name,
            memory: SeedMemory::tool("FACT", &summary),
            writer: "seeder",
        };
        let written = running.seed_by(&mapped, statement, SeedStanding::Unnamed);
        keys.push(written.await.unwrap().object_id);
    }
    running.put("elsewhere", "crane 99 stands").await;
    let digest = |folder: &Path| {
        let digest = <sha2::Sha256 as sha2::Digest>::digest(folder.as_os_str().as_encoded_bytes());
        format!("project:{digest:x}")
    };
    let asked = json!({"query": "crane"}).to_string();
    let over = |workspace: &str| {
        let directory = folder.to_str().unwrap();
        let args = ["--workspace", workspace, "--directory", directory];
        running.compare_lines(&args, &asked)
    };
    let (status, stdout, stderr) = over("any");
    assert_eq!((status, stderr.as_str()), (0, ""), "{stdout}");
    let answer: Value = serde_json::from_str(&stdout).unwrap();
    let results = answer["results"].as_array().unwrap();
    let shown: Vec<&str> = (results.iter().filter(|it| it["exact"].is_u64()))
        .map(|it| it["key"].as_str().unwrap())
        .collect();
    let newest: Vec<&str> = keys.iter().rev().take(10).map(|key| &**key).collect();
    assert_eq!(shown, newest);
    assert_eq!(over(&digest(&folder)).1, stdout);
    let (status, stdout, stderr) = over(&digest(running.root.path()));
    assert_eq!((status, stdout.as_str()), (1, ""));
    let named = format!("names that folder's project {}", digest(&folder));
    assert!(stderr.contains(&named), "{stderr}");
    running.end().await;
}

/// A store can hold a name that no answer of version 2 carries; the daemon's own route writes none. A Find leaves the
/// memory out and says so, and so does the exact way.
///
/// Fails on a build that shows such a memory, and on one that leaves it out and calls the source whole.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_memory_that_no_answer_can_carry_is_left_out_and_told() {
    let running = Running::start().await;
    let whole_one = running.put("every", "The blue harbor takes ships").await;
    let past = running.put("past", "The blue harbor at dusk").await;
    let path = "eidnara/context/kernel/kernel.sqlite";
    let store = rusqlite::Connection::open(running.root.path().join(path)).unwrap();
    let payload =
        json!({"summary": "The blue harbor at dusk", "rationale": "", "author": "n".repeat(257)});
    let set = "UPDATE decisions SET decision_payload=CAST(?1 AS BLOB) WHERE object_id=?2";
    assert_eq!(store.execute(set, [payload.to_string(), past]).unwrap(), 1);
    let answer = &running.answers("ann", &[json!({"query": "blue harbor"})])[0];
    let found = json!({"exact": 1, "lexical": 1, "not_in": []});
    let found = beside(record("memory", &whole_one, 1), found);
    assert_eq!(answer["results"], json!([found]));
    let mut cut = complete("memory", "current");
    (cut["outcome"], cut["gap"]) = (json!("partial"), json!("read_interrupted"));
    for way in ["exact", "lexical"] {
        assert_eq!(answer["ways"][way]["sources"][0], cut, "{way}");
    }
    running.end().await;
}

/// A memory is corrected again and again while a run asks for it. Each line that calls the memory whole in both ways shows it
/// once, at one revision, in both.
///
/// Fails, as soon as a correction falls between two ways, on a build that reads the store once for each way: the line then
/// shows the key at two revisions and says of each that the other way lacks it.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_memory_that_changes_under_a_run_is_shown_at_one_revision() {
    let running = Arc::new(Running::start().await);
    let first = SeedMemory::tool("FACT", "The harbor in state 0");
    let first = running.try_put(WORKSPACE, "harbor", first).await.unwrap();
    let (mut at, mut last) = (0, first.clone());
    let mut revisions = BTreeSet::new();
    while revisions.len() < 2 {
        let asked = Arc::clone(&running);
        let questions = vec![json!({"query": "harbor"}); 60];
        let run = tokio::task::spawn_blocking(move || asked.answers("ann", &questions));
        while !run.is_finished() {
            at += 1;
            let summary = format!("The harbor in state {at}");
            let statement = SeedStatement::Correct {
                predecessor: &last,
                memory: SeedMemory::tool("FACT", &summary),
                writer: "seeder",
            };
            let seeded = running.seed(WORKSPACE, "seeder", statement, SeedStanding::Unnamed);
            last = watchdog(seeded).await.unwrap();
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        for answer in run.await.unwrap() {
            let ways = ["exact", "lexical"];
            if ways.map(|way| answer["ways"][way] == whole()) == [true; 2] {
                let found = answer["results"][0].clone();
                let revision = found["revision"].as_u64().unwrap();
                let both = json!({"exact": 1, "lexical": 1, "not_in": []});
                let expected = record("memory", &first.object_id, revision as u32);
                assert_eq!(answer["results"], json!([beside(expected, both)]));
                revisions.insert(revision);
            }
        }
    }
    Arc::into_inner(running).unwrap().end().await;
}

/// The command line names the workspace, and a Bind's refusal is told by its word, with status 1.
///
/// Fails on a build that answers a command line it did not read, or calls a run without a daemon a success.
#[test]
fn a_wrong_argument_is_a_usage_error_and_an_absent_daemon_is_named() {
    let root = private_dir();
    let run = |args: &[&str]| {
        let output = compare_command(root.path(), args).output().unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        let first = stderr.lines().next().unwrap_or_default().to_owned();
        (output.status.code().unwrap(), first)
    };
    let relative = "--directory requires an absolute path of at most 4096 bytes";
    for (args, reason) in [
        (&[][..], "search compare requires --workspace"),
        (
            &["--workspace", "w", "--key", "k"],
            "unknown workspace argument: --key",
        ),
        (
            &["--workspace", "w", "--principal", ""],
            "--principal requires a value",
        ),
        (&["--workspace", "w", "--directory", "here"], relative),
    ] {
        assert_eq!(
            run(args),
            (2, format!("eidnara-host: {reason}")),
            "{args:?}"
        );
    }
    let refused = |word: &str| {
        let line = format!("eidnara-host: search compare: refused with {word}");
        (1, line)
    };
    assert_eq!(run(&["--workspace", "w"]), refused("daemon_unreachable"));
    let long = ["--workspace", "w", "--principal", &"p".repeat(257)];
    assert_eq!(run(&long), refused("malformed_request"));
}
