//! `eidnara-host search compare` as a process, beside a host in this process whose embedding model is a table of vectors
//! written by hand. Each expected place follows by hand from the words of the memories, from their order and from two rows
//! of [`TABLE`].

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

use std::collections::{BTreeMap, HashSet};
use std::io::Write as _;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use daemon::kernel_route_fixtures::route_identity;
use daemon::projection_gates::ProjectionHook;
use daemon::query_route::QueryRouteLimits;
use host_runtime::local_embeddings::embed_tokens::EmbedTokens;
use host_runtime::local_embeddings::inference::InferenceError;
use host_runtime::local_embeddings::{
    EmbeddingEngine, LocalEmbeddingsComponent, LocalEmbeddingsLimits,
};
use host_runtime::{CancellationToken, Client, RouteTarget, TargetKind};
use kernel::KernelStore;
use portable_contract::{BindRequest, Request, decode_request};
use portable_gateway::{
    Gateway, GatewayConfig, SeedError, SeedMemory, SeedStanding, SeedStatement, Written, seed_as,
    unmapped_root,
};
use serde_json::{Value, json};
use support::direct_host::request_json;
use support::embedding_fixtures::{DIMS, FINGERPRINT, identity, kernel_incarnation_id, lane};
use support::gateway_process::private_dir;
use support::in_process_host::{start_host_with, watchdog};
use support::projection_gate::{campaign_json, manifest_json_with, write_records};

const WORKSPACE: &str = "ws-compared";

const WAYS: [&str; 3] = ["exact", "lexical", "semantic"];

/// Each text that has a vector of its own, with the axes among which it lies at equal parts: one or four, so that its
/// length is 1 and the product of two of them is exact: 1, 0.5 or 0.
const TABLE: [(&str, &[usize]); 5] = [
    ("blue harbor", &[0]),
    ("Where the ships dock", &[0]),
    ("The blue harbor takes ships", &[0, 1, 2, 3]),
    ("moorings", &[0, 1, 2, 3]),
    ("Bob's own blue harbor", &[0]),
];

/// The axis of every text that the table does not hold, at a right angle to each that it does.
const FAR: [usize; 1] = [7];

/// A text at which the model breaks.
const BREAKS: &str = "a text that breaks the model";

/// A text at which the model says that it is there and then waits, where the test holds it.
const HELD: &str = "a text at which the model waits";

/// The model, with how often it read each text, and the two ends by which a test holds it at [`HELD`].
#[derive(Default)]
struct Table(Mutex<BTreeMap<String, usize>>, Mutex<Option<Hold>>);

type Hold = (mpsc::Sender<()>, mpsc::Receiver<()>);

impl EmbeddingEngine for Table {
    fn embed(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, InferenceError> {
        let vector = |text: &&str| {
            *self
                .0
                .lock()
                .unwrap()
                .entry((*text).to_owned())
                .or_default() += 1;
            if *text == BREAKS {
                return Err(InferenceError::Execution("as the test asks".to_owned()));
            }
            if *text == HELD
                && let Some((reached, go_on)) = self.1.lock().unwrap().take()
            {
                reached.send(()).unwrap();
                go_on.recv_timeout(Duration::from_secs(20)).unwrap();
            }
            let row = TABLE.iter().find(|(held, _)| held == text);
            let axes = row.map_or(&FAR[..], |(_, axes)| axes);
            let mut vector = vec![0.0; DIMS];
            for &axis in axes {
                vector[axis] = if axes.len() == 4 { 0.5 } else { 1.0 };
            }
            Ok(vector)
        };
        texts.iter().map(vector).collect()
    }

    fn untruncated_token_len(&self, text: &str) -> Result<EmbedTokens, InferenceError> {
        Ok(EmbedTokens::new(text.split_whitespace().count() as u32))
    }
}

/// A loaded model over a [`Table`] of its own.
fn model() -> (LocalEmbeddingsComponent, Arc<Table>) {
    let table = Arc::new(Table::default());
    let engine = Arc::clone(&table) as Arc<dyn EmbeddingEngine>;
    let limits = LocalEmbeddingsLimits::default();
    let model = LocalEmbeddingsComponent::ready_with_engine(lane(FINGERPRINT), engine, limits);
    (model.unwrap(), table)
}

/// A running host whose stores and socket stand under a data root of the test's own.
struct Running {
    root: tempfile::TempDir,
    host: tokio::task::JoinHandle<Result<(), host_runtime::HostError>>,
    stop: CancellationToken,
    core: Arc<daemon::HandlerCore>,
}

impl Running {
    async fn start() -> Self {
        Self::start_on(private_dir(), model().0).await
    }

    async fn start_on(root: tempfile::TempDir, model: LocalEmbeddingsComponent) -> Self {
        let handler = daemon::Handler::new().with_local_embeddings(model.clone());
        let core = handler.core_for_test();
        let stop = CancellationToken::new();
        let host = start_host_with(root.path(), handler, model, stop.clone()).await;
        let running = Self {
            root,
            host,
            stop,
            core,
        };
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
        let config = GatewayConfig::new(self.connection_file());
        seed_as(&config, &bind, &statement, standing).await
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
/// The model puts the third at 1 and the last at 0.5 from the query, and the two others at a right angle.
///
/// Fails on the build that has no such command, on one that answers a phrase by its words, on one that takes the semantic
/// way from the words, and on one that lists a record once for each way.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn each_way_finds_a_memory_that_the_two_others_miss_and_one_stands_in_all_three() {
    let running = Running::start().await;
    let written = running
        .put("written", "A blue harbor, painted in 1901")
        .await;
    let words = running.put("words", "The harbor is blue at noon").await;
    let meant = running.put("meant", "Where the ships dock").await;
    let every = running.put("every", "The blue harbor takes ships").await;
    let asked = json!({"query": "blue harbor", "limit": 2});
    let found = |key: &str, rest: Value| beside(record("memory", key, 1), rest);
    let expected = json!({
        "query": "blue harbor",
        "results": [
            found(&every, json!({
                "exact": 1, "lexical": 1, "semantic": 2, "similarity": 0.5, "not_in": [],
            })),
            found(&meant, json!({
                "semantic": 1, "similarity": 1.0, "not_in": ["exact", "lexical"],
            })),
            found(&written, json!({"exact": 2, "not_in": ["lexical", "semantic"]})),
            found(&words, json!({"lexical": 2, "not_in": ["exact", "semantic"]})),
        ],
        "ways": {"exact": whole(), "lexical": whole(), "semantic": whole()},
    });
    assert_eq!(running.answers("ann", &[asked]), [expected]);
    running.end().await;
}

/// By hand: a key names its memory in the exact way alone, also once the memory was corrected, and the line then holds the
/// newer revision under that key. The text it had, a memory that was retired, and a rejected approach that has expired are
/// found by no way, as no Find finds them. A phrase without a word of two letters is found as it is written alone. The
/// semantic way shows the two memories that stand and no other, the newer first: the table holds neither and no query, so
/// all lie on one axis.
///
/// Fails on a build that takes the row's own id for the key, that reads rows a Find does not serve, and that asks the exact
/// way for the words.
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
    assert_ne!(second.await.object_id, first.object_id);
    let gone = put("gone", SeedMemory::tool("FACT", "The mole was built anew")).await;
    change(SeedStatement::Retire {
        memory: &gone,
        writer: "seeder",
    })
    .await;
    let past = "Trigger: fog\nRejected strategy: fog lamps\nRejection reason: glare\nExpires at: 1";
    put("past", SeedMemory::tool("REJECTED_APPROACH", past)).await;
    let sharp = running.put("sharp", "The crane runs on C++ alone").await;

    let near =
        |place: usize, rest: Value| beside(json!({"semantic": place, "similarity": 1.0}), rest);
    let quay = |rest: Value| beside(record("memory", &first.object_id, 2), near(2, rest));
    let crane = |rest: Value| beside(record("memory", &sharp, 1), near(1, rest));
    let by_exact = json!({"exact": 1, "not_in": ["lexical"]});
    let by_meaning = json!({"not_in": ["exact", "lexical"]});
    let neither = json!([crane(by_meaning.clone()), quay(by_meaning.clone())]);
    let expected = [
        (
            first.object_id.as_str(),
            json!([quay(by_exact.clone()), crane(by_meaning.clone())]),
        ),
        (
            "The quay is closed for works",
            json!([
                quay(json!({"lexical": 1, "not_in": ["exact"]})),
                crane(by_meaning.clone()),
            ]),
        ),
        ("The mole was built anew", neither.clone()),
        ("fog lamps", neither),
        ("C++", json!([crane(by_exact), quay(by_meaning)])),
    ];
    let questions = expected
        .each_ref()
        .map(|(query, _)| json!({"query": query}));
    for (answer, (query, results)) in running.answers("ann", &questions).iter().zip(expected) {
        assert_eq!(answer["results"], results, "{query}");
        for way in WAYS {
            let memory = &answer["ways"][way]["sources"][0];
            assert_eq!(*memory, complete("memory", "current"), "{query}");
        }
    }
    running.end().await;
}

/// The line of one person's question is the same, byte for byte, with and without a memory that is kept for another, which
/// would stand first in each way: no record, no place, no count and no word of it changes. The other person's own run
/// finds that memory in each way, and one that names no person does not.
///
/// Fails on a build whose route names no person or the wrong one, on one that takes rows off behind the cut, and on one
/// that takes the semantic way from the search index, which holds no memory of this kind for its own person either.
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
    let bobs = running.answers("bob", &asked[..1]);
    let first = json!({"exact": 1, "lexical": 1, "semantic": 1, "similarity": 1.0, "not_in": []});
    let own = record("memory", &own.unwrap().object_id, 1);
    assert_eq!(bobs[0]["results"], json!([beside(own, first)]));
    running.end().await;
}

/// The host's own records enter with the question, and each way ranks them beside the memories and beside the references
/// that stand for the person. A report on them is never `complete`: what they say of the host's system ends with the
/// candidates, and its age is the caller's word. The references are `stale`, as in each Find. Without candidates no way
/// speaks of the source.
///
/// Fails on a build that calls the candidates the whole of the host's system or current, on one that leaves a way out for
/// them, and on one that ranks a reference that was taken back.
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
    let each = |place: u32| json!({"exact": place, "lexical": place, "semantic": place, "similarity": 1.0, "not_in": []});
    let reference = record("host_references", "D-1", 9);
    let ticket = beside(record("host_records", "T-2", 4), each(2));
    let near = json!({"semantic": 3, "similarity": 0.5, "not_in": ["exact", "lexical"]});
    let near = beside(record("host_records", "T-10", 4), near);
    let expected = json!([beside(reference.clone(), each(1)), ticket, near]);
    assert_eq!(answers[0]["results"], expected);
    // The key is no text of the table's, so each of the two lies at a right angle to it.
    let far = json!({"semantic": 1, "similarity": 0.0, "not_in": ["exact", "lexical"]});
    let named = json!({"exact": 1, "semantic": 2, "similarity": 0.0, "not_in": ["lexical"]});
    let named = beside(record("host_records", "T-10", 4), named);
    assert_eq!(
        answers[1]["results"],
        json!([named, beside(reference, far)])
    );
    let host = |fetched_at_ms: Value| {
        json!({
            "source": "host_records", "outcome": "partial", "gap": "beyond_candidates",
            "freshness": "unknown", "fetched_at_ms": fetched_at_ms,
        })
    };
    let of_host = [json!(1_798_855_000_000_u64), Value::Null, Value::Null].map(host);
    for way in WAYS {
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
/// Fails on a build that answers a question that it did not read whole, or that prints a part of it.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_line_that_is_no_question_ends_the_run_and_is_not_repeated() {
    let running = Running::start().await;
    let members = "it is no JSON object of a question's members";
    let bounds = "its query, its limit or a candidate is out of a Find's bounds";
    let wide = format!(r#"{{"query": "zebrine {}"}}"#, "z".repeat(4_096));
    let of_memory = r#"{"query": "zebrine", "candidates": [{"source": "memory", "key": "k", "revision": 1, "fields": []}]}"#;
    for (line, reason) in [
        ("zebrine", members),
        (r#"{"query": "zebrine", "workspace": "zebrine"}"#, members),
        ("", members),
        (r#"{"query": " "}"#, bounds),
        (r#"{"query": "zebrine", "limit": 0}"#, bounds),
        (r#"{"query": "zebrine", "limit": 33}"#, bounds),
        (of_memory, bounds),
        (&wide, bounds),
    ] {
        let lines = format!("{{\"query\": \"blue\"}}\n{line}\n{{\"query\": \"harbor\"}}\n");
        let (status, stdout, stderr) = running.compare_lines(&["--workspace", WORKSPACE], &lines);
        let said = format!("eidnara-host: search compare: question 2: {reason}\n");
        assert_eq!((status, stderr), (1, said), "{line:.80}");
        assert_eq!(stdout.lines().count(), 1, "{line:.80}: {stdout}");
    }
    running.end().await;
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

/// Where the daemon's build holds no model the line names what is missing and gives the two other ways whole, with status
/// 0. The semantic way then has no list, no count and no `complete`, and no record is said to be missing from it. The same
/// holds where the model is there and does not load, under another word.
///
/// Fails on a build that calls a way that did not run empty, and on one that ends without the two others.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_daemon_without_a_model_says_so_and_gives_the_two_other_ways() {
    let missing = "the daemon's build holds no embedding model; the package @eidnara/host-linux-x64-gnu of each release holds it (gte-modernbert-base-f32, 596 MB) with ONNX Runtime";
    let failed =
        "the embedding model did not load or gave no answer; the daemon's log names the cause";
    for (lane, state, word, reason) in [
        (
            "local_embeddings_unsupported",
            "unsupported",
            "model_missing",
            missing,
        ),
        ("no lane", "degraded", "model_failed", failed),
    ] {
        let model = LocalEmbeddingsComponent::unsupported(lane);
        let running = Running::start_on(private_dir(), model).await;
        let key = running.put("every", "The blue harbor takes ships").await;
        // The host's own first look at its modules comes behind its start.
        let client = Client::connect(running.connection_file()).await.unwrap();
        watchdog(async {
            loop {
                let metrics = client.host_status().await.unwrap().metrics;
                let module = &metrics["components"]["local_embeddings"]["metrics"];
                if module["local_embeddings_state"] == state {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await;
        client.close().await.unwrap();
        let found = json!({"exact": 1, "lexical": 1, "not_in": []});
        let expected = json!({
            "query": "blue harbor",
            "results": [beside(record("memory", &key, 1), found)],
            "ways": {
                "exact": whole(), "lexical": whole(),
                "semantic": {"not_run": word, "reason": reason},
            },
        });
        let asked = json!({"query": "blue harbor"});
        assert_eq!(running.answers("ann", &[asked]), [expected]);
        running.end().await;
    }
}

/// A model that breaks ends the semantic way for the question at hand and each later one, and takes nothing from the two
/// others: no list and no place of it stands in a line, also not of the texts that it read ahead of its end. A text that it
/// read is not read again for a later question.
///
/// Fails on a build that shows what was compared up to the break, and on one that sends each text anew for each question.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_model_that_breaks_in_a_run_leaves_the_two_other_ways_whole() {
    let (model, table) = model();
    let running = Running::start_on(private_dir(), model).await;
    let key = running.put("every", "The blue harbor takes ships").await;
    let broken =
        json!([{"source": "host_records", "key": "T-1", "revision": 4, "fields": [BREAKS]}]);
    let questions = [
        json!({"query": "blue harbor"}),
        json!({"query": "moorings"}),
        json!({"query": "blue harbor", "candidates": broken}),
        json!({"query": "blue harbor"}),
    ];
    let answers = running.answers("ann", &questions);
    assert_eq!(answers[0]["results"][0]["semantic"], 1);
    assert_eq!(answers[1]["results"][0]["similarity"], 1.0);
    let found = json!({"exact": 1, "lexical": 1, "not_in": []});
    let found = json!([beside(record("memory", &key, 1), found)]);
    for answer in &answers[2..] {
        assert_eq!(answer["results"], found);
        let semantic = &answer["ways"]["semantic"];
        assert_eq!(semantic["not_run"], "model_failed", "{answer}");
        assert!(semantic["sources"].is_null(), "{answer}");
        let memory = &answer["ways"]["exact"]["sources"][0];
        assert_eq!(*memory, complete("memory", "current"));
    }
    let texts = [
        "The blue harbor takes ships",
        BREAKS,
        "blue harbor",
        "moorings",
    ];
    let once = texts.map(|text| (text.to_owned(), 1));
    assert_eq!(*table.0.lock().unwrap(), once.into());
    running.end().await;
}

/// The model compares at most 4,096 texts of a source with a question. Here one source has 5,120, of 1,024 candidates with
/// five fields each, all different. The semantic report names both numbers, and the two other ways read them all.
///
/// Fails on a build that says nothing of the bound, and on one that gives the two others the semantic way's bound.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_source_past_the_models_bound_is_partial_and_names_how_many_texts_were_compared() {
    let running = Running::start().await;
    let candidate = |at: usize| {
        let fields: Vec<String> = (0..5).map(|row| format!("crate {at} row {row}")).collect();
        json!({"source": "host_records", "key": format!("C-{at}"), "revision": 1, "fields": fields})
    };
    let candidates: Vec<Value> = (0..1_024).map(candidate).collect();
    // The bound ends within the 820th candidate, and the query stands in the last.
    let asked = json!({"query": "crate 1023 row 4", "limit": 1, "candidates": candidates});
    let answer = &running.answers("ann", &[asked])[0];
    let semantic = &answer["ways"]["semantic"]["sources"];
    let partial = json!({
        "source": "host_records", "outcome": "partial", "gap": "scan_bound", "freshness": "unknown",
        "fetched_at_ms": null, "texts_compared": 4_096, "texts": 5_120,
    });
    assert_eq!(
        (&semantic[0], &semantic[2]),
        (&complete("memory", "current"), &partial)
    );
    for way in ["exact", "lexical"] {
        let host = &answer["ways"][way]["sources"][2];
        assert_eq!(host["gap"], "beyond_candidates", "{way}");
        assert!(host["texts"].is_null(), "{way}: {host}");
    }
    let last = record("host_records", "C-1023", 1);
    let found = json!({"exact": 1, "lexical": 1, "not_in": ["semantic"]});
    assert_eq!(answer["results"][0], beside(last, found));
    running.end().await;
}

/// The index of the plugins' search serves, and lacks the newest memory, since what fills it is held. Each way finds that
/// memory all the same and calls its source current.
///
/// Fails on a build that takes the semantic way from the index, whose own answer beside the run is the control.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_index_that_is_behind_keeps_no_memory_out_of_a_way() {
    let root = private_dir();
    let stores = root.path().join("eidnara").join("context");
    drop(KernelStore::open(stores.join("kernel")).unwrap());
    let identity = identity(&kernel_incarnation_id(&stores));
    let lag = [("catchup_lag_commits", 1_000)];
    let manifest = manifest_json_with(&identity, &ProjectionHook::ALL, &lag);
    write_records(root.path(), &manifest, &campaign_json(&identity));
    let running = Running::start_on(root, model().0).await;
    let limits = QueryRouteLimits::production();
    running.core.set_query_route_limits(Some(limits)).unwrap();
    let held = running.put("every", "The blue harbor takes ships").await;

    let client = Client::connect(running.connection_file()).await.unwrap();
    let project = unmapped_root(WORKSPACE);
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let route = client.open_route(target, route_identity(&project, "cli", "index"));
    let route = route.await.unwrap();
    let indexed = async || {
        let asked = json!({
            "method": "retrieval.query", "session_id": "index", "project_root": project,
            "query": "blue harbor", "remaining_ms": 5_000, "destination": "local",
        });
        let answer = request_json(&client, route, asked).await;
        let entries = answer["entries"].as_array().into_iter().flatten();
        let ids = entries.map(|entry| entry["canonical"]["decision_object_id"].clone());
        ids.collect::<HashSet<Value>>()
    };
    let only_held = HashSet::from([json!(held)]);
    let until_it_answers = async || {
        while indexed().await != only_held {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    };
    watchdog(until_it_answers()).await;
    running.core.pause_claim_sources_for_test();
    let newest = running.put("newest", "Bob's own blue harbor").await;
    watchdog(until_it_answers()).await;

    let answer = &running.answers("ann", &[json!({"query": "blue harbor"})])[0];
    let first = json!({"exact": 1, "lexical": 1, "semantic": 1, "similarity": 1.0, "not_in": []});
    assert_eq!(
        answer["results"][0],
        beside(record("memory", &newest, 1), first)
    );
    assert_eq!(answer["ways"]["semantic"], whole());
    assert_eq!(indexed().await, only_held, "the index is still behind");
    client.close().await.unwrap();
    running.end().await;
}

/// A first run can spend minutes on texts that the model has not read. A memory that is written in that time stands in each
/// way of the line all the same.
///
/// Fails on a build that answers from the store as it stood ahead of the model's work and calls it current.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_memory_that_is_written_while_the_model_reads_stands_in_the_line() {
    let (model, table) = model();
    let running = Arc::new(Running::start_on(private_dir(), model).await);
    running.put("held", HELD).await;
    let ((reached, at_held), (go_on, released)) = (mpsc::channel(), mpsc::channel());
    *table.1.lock().unwrap() = Some((reached, released));
    let asked = Arc::clone(&running);
    let run = move || asked.answers("ann", &[json!({"query": "blue harbor"})]);
    let run = tokio::task::spawn_blocking(run);
    let is_held = move || at_held.recv_timeout(Duration::from_secs(20));
    let is_held = tokio::task::spawn_blocking(is_held).await.unwrap();
    is_held.expect("the model reads the text");
    let newest = running.put("newest", "Bob's own blue harbor").await;
    go_on.send(()).unwrap();
    let answers = run.await.unwrap();
    let first = json!({"exact": 1, "lexical": 1, "semantic": 1, "similarity": 1.0, "not_in": []});
    let first = beside(record("memory", &newest, 1), first);
    assert_eq!(answers[0]["results"][0], first);
    Arc::into_inner(running).unwrap().end().await;
}
