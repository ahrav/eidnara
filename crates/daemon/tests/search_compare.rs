//! `eidnara-host search compare` as a process, beside a host in this process whose embedding model is a table of vectors
//! written by hand. Each expected place follows by hand from the words of the memories, from their order and from two rows
//! of [`TABLE`].

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

use std::collections::{BTreeMap, BTreeSet, HashSet};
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
use portable_contract::{BindRequest, MAX_LINE_BYTES, Request, decode_request};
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

/// The begin of each text at which the model says that it is there and then waits, where the test holds it.
const HELD: &str = "a text at which the model waits";

/// The model, with how often it read each text, and the two ends by which a test holds it at each [`HELD`].
#[derive(Default)]
struct Table(Mutex<BTreeMap<String, usize>>, Mutex<Option<Hold>>);

/// How long a test and the model wait for each other. Nothing is measured by it.
const LONG: Duration = Duration::from_secs(120);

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
            if text.starts_with(HELD)
                && let Some((reached, go_on)) = &*self.1.lock().unwrap()
            {
                reached.send(()).unwrap();
                go_on.recv_timeout(LONG).unwrap();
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

fn cut(source: &str, freshness: &str) -> Value {
    beside(
        complete(source, freshness),
        json!({"outcome": "partial", "gap": "read_interrupted"}),
    )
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
/// newer revision under that key; the id of the correction is no key. The text it had, a memory that was retired, and a
/// rejected approach that has expired are found by no way, as no Find finds them. A phrase without a word of two letters is
/// found as it is written alone, and no way calls the references current there. The semantic way shows the two memories that
/// stand and no other, the newer first: the table holds neither and no query, so all lie on one axis.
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
        (second.object_id.as_str(), neither.clone()),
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
            assert_eq!(answer["ways"][way], whole(), "{query}");
        }
    }
    running.end().await;
}

/// The line of one person's question is the same, byte for byte, with and without a memory that is kept for another, which
/// would stand first in each way: no record, no place, no count and no word of it changes. The other person's own run
/// finds that memory in each way, and one that names no person does not.
///
/// Fails on a build whose route names no person or the wrong one, on one that takes rows off behind the cut, on one that
/// answers nothing where no person is named, and on one that takes the semantic way from the search index, which holds no
/// memory of this kind for its own person either.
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
    let first = json!({"exact": 1, "lexical": 1, "semantic": 1, "similarity": 1.0, "not_in": []});
    let own = record("memory", &own.unwrap().object_id, 1);
    assert_eq!(bobs[0]["results"], json!([beside(own, first)]));
    running.end().await;
}

/// The host's own records enter with the question, and each way ranks them beside the memories and beside the references
/// that stand for the person. A report on them is never `complete`: what they say of the host's system ends with the
/// candidates, and its age is the caller's word. The references are `stale`. Without candidates no way speaks of the source.
/// One cut is made of all sources: of a memory and a candidate that hold the phrase the memory goes ahead, and by meaning the
/// candidate does, since the second of its texts is the nearest.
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
    let memory = running.put("every", "The blue harbor takes ships").await;
    let mut ticket = candidate("T-3", "a blue harbor");
    ticket["fields"] = json!(["a blue harbor", "Where the ships dock"]);
    let each_holds = json!({"query": "blue harbor", "limit": 1, "candidates": [ticket]});
    let words = json!({"exact": 1, "lexical": 1, "not_in": ["semantic"]});
    let meaning = json!({"semantic": 1, "similarity": 1.0, "not_in": ["exact", "lexical"]});
    let first = json!([
        beside(record("memory", &memory, 1), words),
        beside(record("host_records", "T-3", 4), meaning),
    ]);
    assert_eq!(running.answers("ann", &[each_holds])[0]["results"], first);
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
/// memory out and says so, and so do the two other ways.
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
    let found = json!({"exact": 1, "lexical": 1, "semantic": 1, "similarity": 0.5, "not_in": []});
    let found = beside(record("memory", &whole_one, 1), found);
    assert_eq!(answer["results"], json!([found]));
    for way in WAYS {
        assert_eq!(
            answer["ways"][way]["sources"][0],
            cut("memory", "current"),
            "{way}"
        );
    }
    running.end().await;
}

/// A memory is corrected again and again while a run asks for it. Each line that calls the memory whole in each way shows it
/// once, at one revision, in all.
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
            if WAYS.map(|way| answer["ways"][way] == whole()) == [true; 3] {
                let found = answer["results"][0].clone();
                let revision = found["revision"].as_u64().unwrap();
                let each = json!({
                    "exact": 1, "lexical": 1, "semantic": 1, "similarity": 1.0, "not_in": [],
                });
                let expected = record("memory", &first.object_id, revision as u32);
                assert_eq!(answer["results"], json!([beside(expected, each)]));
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

/// Where the daemon's build holds no model the line names what is missing and gives the two other ways whole, with status
/// 0. The semantic way then has no list, no count and no `complete`, and no record is said to be missing from it. The same
/// holds where the model is there and does not load, under another word.
///
/// Fails on a build that calls a way that did not run empty, and on one that ends without the two others.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_daemon_without_a_model_says_so_and_gives_the_two_other_ways() {
    let missing = "the daemon's build holds no embedding model; the package @eidnara/host-linux-x64-gnu of each release holds it (gte-modernbert-base-f32, 596 MB) with ONNX Runtime";
    let failed = "the embedding model did not load or gave no answer; the daemon's log names a load that failed";
    for (lane, word, reason) in [
        ("local_embeddings_unsupported", "model_missing", missing),
        ("no lane", "model_failed", failed),
    ] {
        let model = LocalEmbeddingsComponent::unsupported(lane);
        let running = Running::start_on(private_dir(), model).await;
        let key = running.put("every", "The blue harbor takes ships").await;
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

/// A model that gives no answer ends the semantic way for the question at hand, and takes nothing from the two others: no list
/// and no place of it stands in the line, also not of the texts that it read. The next question has its three ways again. A
/// text that one question after the other compares is read once, and one that a question leaves out is let go: the run holds
/// no more than one question needs.
///
/// Fails on a build that shows what was compared up to the break, on one that gives the model up for the rest of the run, on
/// one that sends each text anew for each question, and on one that keeps every text that a long run ever brought.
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
        json!({"query": "moorings"}),
    ];
    let answers = running.answers("ann", &questions);
    let found = json!({"exact": 1, "lexical": 1, "not_in": []});
    let found = beside(record("memory", &key, 1), found);
    let near = beside(found.clone(), json!({"semantic": 1, "similarity": 0.5}));
    for whole_one in [&answers[0], &answers[3]] {
        assert_eq!(whole_one["results"], json!([near]));
        assert_eq!(whole_one["ways"]["semantic"], whole());
    }
    assert_eq!(answers[1]["results"][0]["similarity"], 1.0);
    assert_eq!(answers[2]["results"], json!([found]));
    let semantic = &answers[2]["ways"]["semantic"];
    assert_eq!(semantic["not_run"], "model_failed", "{semantic}");
    assert!(semantic["sources"].is_null(), "{semantic}");
    let memory = &answers[2]["ways"]["exact"]["sources"][0];
    assert_eq!(*memory, complete("memory", "current"));
    let reads = table.0.lock().unwrap().clone();
    let read = |text: &str| reads.get(text).copied();
    assert_eq!(read("The blue harbor takes ships"), Some(1), "{reads:?}");
    assert_eq!(read("moorings"), Some(2), "it was let go: {reads:?}");
    assert!(read("blue harbor") >= Some(2), "it was let go: {reads:?}");
    assert_eq!(read(BREAKS), Some(1), "{reads:?}");
    running.end().await;
}

/// The model compares at most 4,096 texts of a source with a question. Here one source has 5,120, of 1,024 candidates with
/// five fields each, all different. The semantic report names both numbers, the model read that many and the question, and
/// the two other ways read them all: the last text of all is the question itself, which the semantic way does not find.
///
/// Fails on a build that says nothing of the bound, on one that says it and has the model read or rank them all, and on one
/// that gives the two others the semantic way's bound.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_source_past_the_models_bound_is_partial_and_names_how_many_texts_were_compared() {
    let (model, table) = model();
    let running = Running::start_on(private_dir(), model).await;
    let candidate = |at: usize| {
        let mut fields: Vec<String> = (0..5).map(|row| format!("crate {at} row {row}")).collect();
        if at == 1_023 {
            fields[4] = "blue harbor".to_owned();
        }
        json!({"source": "host_records", "key": format!("C-{at}"), "revision": 1, "fields": fields})
    };
    let candidates: Vec<Value> = (0..1_024).map(candidate).collect();
    // The bound ends within the 820th candidate, and the query stands in the last.
    let asked = json!({"query": "blue harbor", "limit": 1, "candidates": candidates});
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
    assert_eq!(answer["results"][1]["similarity"], 0.0);
    assert_eq!(table.0.lock().unwrap().len(), 4_096 + 1);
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

/// A first run can spend minutes on texts that the model has not read. What changes in that time stands in each way as it is
/// behind it, also where the question itself was the one text to read: here a memory is written, another is corrected, a third
/// is retired and a reference is taken back.
///
/// Fails on a build that answers from the store as it stood ahead of the model's work and calls it current, and on one that
/// looks again only where a stored text was new.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn what_changes_while_the_model_reads_stands_in_the_line_as_it_is_behind() {
    let (model, table) = model();
    let running = Arc::new(Running::start_on(private_dir(), model).await);
    let put = async |name: &str, summary: &str| {
        let memory = SeedMemory::tool("FACT", summary);
        running.try_put(WORKSPACE, name, memory).await.unwrap()
    };
    let change = async |statement| {
        let changed = running.seed(WORKSPACE, "seeder", statement, SeedStanding::Unnamed);
        changed.await.unwrap()
    };
    let corrected = put("corrected", "The blue harbor takes ships").await;
    let gone = put("gone", "Where the ships dock").await;
    let mut steps = hold(&table);
    let query = format!("{HELD}, moorings");
    let asked = Arc::clone(&running);
    let run = move || {
        asked.answers(
            "ann",
            &[json!({"query": query}), json!({"query": "moorings"})],
        )
    };
    let run = tokio::task::spawn_blocking(run);
    steps.reached().await;
    let newest = put("newest", "moorings").await;
    change(SeedStatement::Correct {
        predecessor: &corrected,
        memory: SeedMemory::tool("FACT", "Bob's own blue harbor"),
        writer: "seeder",
    })
    .await;
    change(SeedStatement::Retire {
        memory: &gone,
        writer: "seeder",
    })
    .await;
    hand_in(&running).await;
    steps.go_on();
    let answers = run.await.unwrap();
    for answer in &answers {
        let results = answer["results"].as_array().unwrap();
        let shown: BTreeSet<(&str, u64)> = (results.iter())
            .map(|it| {
                (
                    it["key"].as_str().unwrap(),
                    it["revision"].as_u64().unwrap(),
                )
            })
            .collect();
        let stands = [
            (&*newest.object_id, 1),
            (&*corrected.object_id, 2),
            ("D-1", 9),
        ];
        assert_eq!(shown, stands.into(), "{answer}");
        for way in WAYS {
            assert_eq!(answer["ways"][way], whole(), "{way}");
        }
    }
    Arc::into_inner(running).unwrap().end().await;
}

/// A store that changes each time that a question is worked on. By hand: the model waits at a text that is new in each of the
/// three rounds, and a memory is written at each wait. The exact and the semantic way then say that their read was cut, and
/// the next question, under which nothing changes, is whole.
///
/// Fails on a build that works on without an end, and on one that calls such a line whole.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_store_that_does_not_stand_still_is_told() {
    let (model, table) = model();
    let running = Arc::new(Running::start_on(private_dir(), model).await);
    running.put("0", &format!("{HELD} 0")).await;
    let mut steps = hold(&table);
    let asked = Arc::clone(&running);
    let run = move || {
        asked.answers(
            "ann",
            &[json!({"query": "harbor"}), json!({"query": "harbor"})],
        )
    };
    let run = tokio::task::spawn_blocking(run);
    for round in 1..=3 {
        steps.reached().await;
        let (name, summary) = (round.to_string(), format!("{HELD} {round}"));
        running.put(&name, &summary).await;
        steps.go_on();
    }
    // The memory of the last round is new to the next question.
    steps.reached().await;
    steps.go_on();
    let answers = run.await.unwrap();
    let interrupted =
        json!({"sources": [cut("memory", "current"), cut("host_references", "stale")]});
    for way in ["exact", "semantic"] {
        assert_eq!(answers[0]["ways"][way], interrupted, "{way}");
        assert_eq!(answers[1]["ways"][way], whole(), "{way}");
    }
    Arc::into_inner(running).unwrap().end().await;
}

/// The test's side of a model that waits.
struct Steps {
    at_held: Option<mpsc::Receiver<()>>,
    go_on: mpsc::Sender<()>,
}

/// Has the model of `table` wait at each [`HELD`] text from here on.
fn hold(table: &Table) -> Steps {
    let ((reached, at_held), (go_on, released)) = (mpsc::channel(), mpsc::channel());
    *table.1.lock().unwrap() = Some((reached, released));
    Steps {
        at_held: Some(at_held),
        go_on,
    }
}

impl Steps {
    async fn reached(&mut self) {
        let at_held = self.at_held.take().unwrap();
        let waited = move || (at_held.recv_timeout(LONG), at_held);
        let (is_held, at_held) = tokio::task::spawn_blocking(waited).await.unwrap();
        is_held.expect("the model reads the text");
        self.at_held = Some(at_held);
    }

    fn go_on(&self) {
        self.go_on.send(()).unwrap();
    }
}

/// A memory is ranked by the nearer of its two texts, whichever it is, and a capture's record by what was said in it. By hand:
/// the question lies at 1 from the first text of the one memory and from what the other quotes, and at 0 from their other
/// texts; the phrase of the second question stands in the quotation alone, and that of the third in the record's own form.
///
/// Fails on a build that ranks by the first text or by the last, and on one that searches a record as it is stored.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn each_of_a_memorys_two_texts_counts_as_read_answers_it() {
    let running = Running::start().await;
    let put = async |name: &str, summary: &str, rationale: &str| {
        let memory = SeedMemory {
            rationale,
            ..SeedMemory::tool("FACT", summary)
        };
        running
            .try_put(WORKSPACE, name, memory)
            .await
            .unwrap()
            .object_id
    };
    let first = put("first", "Where the ships dock", "as the pilot says").await;
    let said = json!({"source": "memory_capture", "quote": "Bob's own blue harbor"}).to_string();
    let last = put("last", "the yard of a friend", &said).await;
    let asked = ["blue harbor", "own blue harbor", "memory_capture"];
    let answers = running.answers("ann", &asked.map(|query| json!({"query": query})));
    let near = |answer: &Value| {
        let results = answer["results"].as_array().unwrap().clone();
        let of = |it: Value| {
            (
                it["key"].as_str().unwrap().to_owned(),
                it["similarity"].clone(),
            )
        };
        results.into_iter().map(of).collect::<BTreeMap<_, _>>()
    };
    let both = [(first, json!(1.0)), (last.clone(), json!(1.0))];
    assert_eq!(near(&answers[0]), both.into());
    let by_phrase = |answer: &Value| {
        let results = answer["results"].as_array().unwrap().clone();
        let by_phrase = results.into_iter().filter(|it| it["exact"].is_u64());
        by_phrase.map(|it| it["key"].clone()).collect::<Vec<_>>()
    };
    assert_eq!(by_phrase(&answers[1]), [json!(last)]);
    assert_eq!(by_phrase(&answers[2]), [json!(null); 0]);
    running.end().await;
}
