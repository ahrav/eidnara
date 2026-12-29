//! Measurements of the outside seat h291, for no pull request: what a real build of this commit keeps of twenty
//! documents that a host hands over by identifier and metadata alone, by each road of the contract that takes
//! anything, and by the seeding mode. Each line the test prints starts with `h291`; a run with `--nocapture` shows
//! them. The daemon and each gateway are this crate's `eidnara-host` under a data root of the test's own.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

#[allow(dead_code)]
#[path = "support/cargo_build.rs"]
mod cargo_build;
#[allow(dead_code)]
#[path = "support/data_files.rs"]
mod data_files;
#[allow(dead_code)]
#[path = "support/gateway_process.rs"]
mod gateway_process;

use std::collections::BTreeSet;
use std::io::Write as _;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use gateway_process::{GatewayProcess, ended, handle_of, private_dir};
use portable_conformance::{BuildProvider, Launch, Memory, Provider as _, Statement};
use portable_contract::{
    BindBody, BindReply, BindRequest, Candidate, Client, FindBody, FindRequest, FindResult,
    MemoryContent, ReachRequest, ReachSource, ReadBody, ReadRequest, Reply, SourceReport,
};
use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const WAIT: Duration = Duration::from_secs(60);
const WORKSPACE: &str = "ws-h291";

/// A started daemon of this crate's binary over a data root of the test's own. The launcher is the binary itself, so
/// a seeding statement runs the product's own `gateway --seed`.
struct Build {
    /// Ahead of the directory, so that the daemon is stopped while its data root still stands.
    provider: BuildProvider,
    scratch: tempfile::TempDir,
}

impl Build {
    fn started() -> Self {
        let scratch = private_dir();
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's bin directory");
        let mut tool = (std::fs::OpenOptions::new().write(true).create_new(true))
            .mode(0o700)
            .open(payload.join("bin/tool"))
            .expect("a new program");
        tool.write_all(b"#dev-binary-bytes").expect("the program");
        drop(tool);
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the notices");
        (std::fs::DirBuilder::new().mode(0o700))
            .create(scratch.path().join("data"))
            .expect("the data root");
        std::os::unix::fs::symlink(scratch.path().join("data"), scratch.path().join("link"))
            .expect("a link to the data root");
        let launch = Launch {
            launcher: PathBuf::from(BIN),
            start_args: vec!["--payload-dir".into(), payload.into_os_string()],
            env: vec![
                ("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into()),
                ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC".into(), "1".into()),
            ],
        };
        let link = scratch.path().join("link");
        let mut provider = BuildProvider::new(launch, &link).expect("the provider");
        provider.open(None).expect("the build starts");
        let marker = scratch.path().join("data/eidnara/portable-seeding.marker");
        std::fs::File::create_new(marker).expect("the seeding marker");
        Self { provider, scratch }
    }

    /// The data root's real path.
    fn root(&self) -> PathBuf {
        std::fs::canonicalize(self.scratch.path().join("data")).expect("the data root resolves")
    }
}

/// A document of the host's: the store is to hold its identifier, its revision and the metadata, and never the body.
struct Doc {
    id: String,
    revision: u64,
    title: String,
    tags: String,
    body: String,
}

/// The four kinds of marker that a document of a road carries, each in one of its parts alone.
const KINDS: [&str; 4] = ["ident", "title", "tagx", "bodyz"];

fn marker(road: &str, kind: &str, number: usize) -> String {
    format!("h291{kind}{road}{number:02}")
}

fn documents(road: &str) -> Vec<Doc> {
    let document = |number: usize| Doc {
        id: format!("doc/{}", marker(road, "ident", number)),
        revision: 3 + number as u64,
        title: format!(
            "{} harbor ledger of quarter {number}",
            marker(road, "title", number)
        ),
        tags: format!("{} finance", marker(road, "tagx", number)),
        body: format!(
            "The text that the host keeps: {} and its figures.",
            marker(road, "bodyz", number)
        ),
    };
    (0..20).map(document).collect()
}

/// The text as UTF-16LE, which for ASCII is the text with a NUL behind each byte.
fn utf16le(text: &str) -> String {
    text.chars().flat_map(|letter| [letter, '\0']).collect()
}

/// The base64 of the text at each of the three places that a text can take in the groups of three bytes, less the
/// letters that the bytes around it decide.
fn base64_forms(text: &str) -> Vec<String> {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let encoded = |bytes: &[u8]| {
        let mut letters = String::new();
        for group in bytes.chunks(3) {
            let byte = |at: usize| u32::from(*group.get(at).unwrap_or(&0));
            let bits = (byte(0) << 16) | (byte(1) << 8) | byte(2);
            for place in 0..=group.len() {
                letters.push(LETTERS[((bits >> (18 - 6 * place)) & 63) as usize] as char);
            }
        }
        letters
    };
    let form = |ahead: usize| {
        let bytes = [vec![0u8; ahead], text.as_bytes().to_vec()].concat();
        let whole = bytes.len() * 8 / 6;
        encoded(&bytes)[[0, 2, 3][ahead]..whole].to_owned()
    };
    (0..3).map(form).collect()
}

/// The contract's client over a gateway of the build, whose standard error goes to `log`.
fn client(root: &Path, log: &Path) -> Client {
    let mut command = Command::new(BIN);
    let log = std::fs::File::create(log).expect("the gateway's log");
    command
        .arg("gateway")
        .env_clear()
        .env("XDG_DATA_HOME", root)
        .stderr(log);
    Client::spawn(&mut command).expect("the gateway starts")
}

/// A Bind of version 2 through the client: the handle and the capabilities as the answer's JSON.
fn bound(
    client: &mut Client,
    names: [&str; 3],
    sources: &[String],
    operations: &[&str],
) -> (String, String) {
    let [workspace, principal, host_session] = names.map(str::to_owned);
    let request = BindRequest {
        request_id: "bind".to_owned(),
        versions: vec![2],
        workspace,
        principal,
        host_session,
        sources: sources.to_vec(),
        operations: operations.iter().map(|word| (*word).to_owned()).collect(),
        directory: None,
        existing_project: false,
    };
    match client.bind(request, WAIT) {
        BindReply::Answer(answer) => match answer.body {
            BindBody::Bound {
                handle,
                capabilities,
                ..
            } => (
                handle,
                serde_json::to_string(&capabilities).expect("capabilities as JSON"),
            ),
            other => panic!("the Bind was not bound: {other:?}"),
        },
        other => panic!("the Bind had no answer: {other:?}"),
    }
}

/// A Find through the client: its results and its reports.
fn found(
    client: &mut Client,
    handle: &str,
    query: &str,
    sources: &[&str],
    candidates: Option<Vec<Candidate>>,
) -> (Vec<FindResult>, Vec<SourceReport>) {
    let request = FindRequest {
        request_id: "find".to_owned(),
        handle: handle.to_owned(),
        query: query.to_owned(),
        sources: sources.iter().map(|source| (*source).to_owned()).collect(),
        limit: 32,
        deadline_ms: 5_000,
        candidates,
    };
    match client.find(request) {
        Reply::Answer(answer) => match answer.body {
            FindBody::Found { results, sources } => (results, sources),
            other => panic!("the Find was refused: {other:?}"),
        },
        Reply::Unavailable => panic!("the client answered the Find by itself"),
    }
}

/// The candidates that hand the documents over: the identifier, the revision and the metadata, and with `snippet`
/// a piece of the body as a careless host would add it.
fn candidates(documents: &[Doc], snippet: bool) -> Vec<Candidate> {
    let candidate = |document: &Doc| Candidate {
        source: "host_records".to_owned(),
        key: document.id.clone(),
        revision: document.revision,
        fields: [
            Some(&document.title),
            Some(&document.tags),
            snippet.then_some(&document.body),
        ]
        .into_iter()
        .flatten()
        .cloned()
        .collect(),
    };
    documents.iter().map(candidate).collect()
}

fn json<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string(value).expect("a value as JSON")
}

/// The word an answer line holds: its outcome or its refusal.
fn word(answer: &Value) -> String {
    let word = answer.get("outcome").or_else(|| answer.get("refusal"));
    word.map_or_else(|| answer.to_string(), Value::to_string)
}

/// A path below the data root with each name of hexadecimal digits alone written as `*`.
fn place(file: &str) -> String {
    let hex = |name: &str| name.len() >= 2 && name.bytes().all(|byte| byte.is_ascii_hexdigit());
    let names = file
        .split('/')
        .map(|name| if hex(name) { "*" } else { name });
    names.collect::<Vec<_>>().join("/")
}

/// Prints, for each road and each kind of marker, of how many of the road's twenty documents the marker stands under
/// the data root in each of three forms and in which files, and in how many of the gateways' log lines.
fn print_scan(root: &Path, roads: &[&str], logs: &str) {
    let forms = ["UTF-8", "UTF-16LE", "base64"];
    let (mut needles, mut meaning) = (Vec::new(), Vec::new());
    for (road, kind, number) in roads.iter().flat_map(|road| {
        KINDS
            .iter()
            .flat_map(move |kind| (0..20).map(move |number| (*road, *kind, number)))
    }) {
        let text = marker(road, kind, number);
        let texts = [
            vec![text.clone()],
            vec![utf16le(&text)],
            base64_forms(&text),
        ];
        for (form, texts) in texts.into_iter().enumerate() {
            for text in texts {
                needles.push(text);
                meaning.push((road, kind, number, form));
            }
        }
    }
    let borrowed: Vec<&str> = needles.iter().map(String::as_str).collect();
    let held = data_files::holding(root, &borrowed);
    for road in roads {
        for kind in KINDS {
            let mut counts = [BTreeSet::new(), BTreeSet::new(), BTreeSet::new()];
            let mut files = BTreeSet::new();
            for (at, files_of) in held.iter().enumerate() {
                let (its_road, its_kind, number, form) = meaning[at];
                if its_road == *road && its_kind == kind && !files_of.is_empty() {
                    counts[form].insert(number);
                    files.extend(files_of.iter().map(|file| place(file)));
                }
            }
            let in_logs = (0..20)
                .filter(|number| logs.contains(&marker(road, kind, *number)))
                .count();
            let counted: Vec<String> = (forms.iter().zip(&counts))
                .map(|(form, numbers)| format!("{form} {}/20", numbers.len()))
                .collect();
            println!(
                "h291 scan road {road} {kind}: {}; gateway logs {in_logs}/20; files {files:?}",
                counted.join(", ")
            );
        }
    }
}

/// The files and bytes below `directory`.
fn weight(directory: &Path) -> (u64, u64) {
    let mut sum = (0, 0);
    for entry in std::fs::read_dir(directory).expect("a directory").flatten() {
        let kind = entry.file_type().expect("a file type");
        if kind.is_dir() {
            let below = weight(&entry.path());
            sum = (sum.0 + below.0, sum.1 + below.1);
        } else if kind.is_file() {
            sum = (sum.0 + 1, sum.1 + entry.metadata().expect("metadata").len());
        }
    }
    sum
}

/// The raw gateway's answers to one line for each document of a road, as the distinct words they hold.
fn words(
    raw: &mut GatewayProcess,
    documents: &[Doc],
    line: impl Fn(usize, &Doc) -> Value,
) -> BTreeSet<String> {
    let answers = documents.iter().enumerate();
    answers
        .map(|(number, document)| word(&raw.exchange(&line(number, document))))
        .collect()
}

#[test]
fn the_roads_of_the_tip_by_what_they_store() {
    let mut build = Build::started();
    let root = build.root();
    let logs = build.scratch.path().join("logs");
    std::fs::create_dir(&logs).expect("a directory for the gateways' logs");

    // Road b: the strings of a Bind, a gateway for each document.
    for (number, document) in documents("b").iter().enumerate() {
        let mut host = client(&root, &logs.join(format!("bind-{number:02}.log")));
        let workspace = format!("ws {}", document.title);
        let names = [
            workspace.as_str(),
            document.id.as_str(),
            document.tags.as_str(),
        ];
        let _ = bound(&mut host, names, &["memory".to_owned()], &["find", "read"]);
        let _ = host.close(WAIT);
    }
    println!(
        "h291 road b (20 Binds: workspace of the title, principal of the identifier, host session of the tags): each bound"
    );

    let aliases: Vec<String> = (0..14).map(|number| marker("r", "ident", number)).collect();
    let mut sources = vec!["memory".to_owned(), "host_records".to_owned()];
    sources.extend(aliases.iter().cloned());
    let mut host = client(&root, &logs.join("host.log"));
    let operations = ["find", "read", "reach", "end", "write", "capture"];
    let (handle, capabilities) = bound(
        &mut host,
        [WORKSPACE, "reader-1", "session-1"],
        &sources,
        &operations,
    );
    println!("h291 the capabilities of a version 2 binding: {capabilities}");

    // Road r: a `reach` whose aliases are named for identifiers and whose workspaces for titles.
    let mapped = |(number, alias): (usize, &String)| ReachSource {
        source: alias.clone(),
        workspace: format!("ws {}", marker("r", "title", number)),
        directory: None,
        existing_project: false,
    };
    let reach = ReachRequest {
        request_id: "reach".to_owned(),
        handle: handle.clone(),
        sources: aliases.iter().enumerate().map(mapped).collect(),
    };
    println!(
        "h291 road r (a `reach` of 14 aliases): {:?}",
        host.reach(reach, WAIT)
    );

    // Road q: the query of a Find.
    let mut results = 0;
    for document in &documents("q") {
        let query = format!("{} {} {}", document.id, document.title, document.tags);
        results += found(&mut host, &handle, &query, &["memory"], None).0.len();
    }
    println!(
        "h291 road q (20 Finds of `memory` whose query holds identifier, title and tags): {results} results"
    );

    // Roads c and s: candidates of `host_records`, and the same with a piece of the body among the fields.
    let sent = Some(candidates(&documents("c"), false));
    let (results, reports) = found(&mut host, &handle, "harbor ledger", &["host_records"], sent);
    println!(
        "h291 road c (a Find with 20 candidates): {} results, the first {}, reports {}",
        results.len(),
        json(&results[0]),
        json(&reports)
    );
    let sent = Some(candidates(&documents("s"), true));
    let (results, _) = found(&mut host, &handle, "figures", &["host_records"], sent);
    println!(
        "h291 road s (20 candidates with a piece of the body): {} results",
        results.len()
    );

    // Roads w, h, k and p: lines that the client has no call for, sent as they are.
    let mut raw = GatewayProcess::start(&root, &[]);
    let bind = json!({"bind": {"request_id": "b", "versions": [2], "workspace": WORKSPACE, "principal": "reader-1",
        "host_session": "session-2", "sources": ["memory", "host_records", "docs"],
        "operations": ["find", "read", "write", "capture"]}});
    let raw_handle = handle_of(&raw.exchange(&bind), "b");
    let content = |document: &Doc| {
        json!({"category": "REFERENCE", "rationale": document.tags,
        "summary": format!("{} revision {} {}", document.id, document.revision, document.title)})
    };
    let write = |source: &str, number: usize, form: &str, body: Value| {
        json!({"write": {"request_id": "w",
        "handle": raw_handle, "source": source, "write_id": format!("{source}-{form}-{number}"), "deadline_ms": 5000,
        form: body}})
    };
    let put = |source: &'static str| {
        move |number: usize, document: &Doc| {
            write(source, number, "put", json!({"content": content(document)}))
        }
    };
    println!(
        "h291 road w (20 `write` puts to `memory`): {:?}",
        words(&mut raw, &documents("w"), put("memory"))
    );
    let other = documents("h");
    println!(
        "h291 road h (10 puts to `host_records`): {:?}",
        words(&mut raw, &other[..10], put("host_records"))
    );
    println!(
        "h291 road h (10 puts to an alias): {:?}",
        words(&mut raw, &other[10..], put("docs"))
    );
    let pairs = documents("k");
    let correct = |number: usize, document: &Doc| {
        let body = json!({"key": document.id, "revision": document.revision, "content": content(document)});
        write("memory", number, "correct", body)
    };
    println!(
        "h291 road k (10 `correct` under the host's key): {:?}",
        words(&mut raw, &pairs[..10], correct)
    );
    let retire = |number: usize, document: &Doc| {
        write(
            "memory",
            number,
            "retire",
            json!({"key": document.id, "revision": document.revision}),
        )
    };
    println!(
        "h291 road k (10 `retire` under the host's key): {:?}",
        words(&mut raw, &pairs[10..], retire)
    );
    let offer = |number: usize, document: &Doc| {
        json!({"capture": {"request_id": "c", "handle": raw_handle,
        "deadline_ms": 5000, "offer": {"parts": [{"id": format!("part-{number}"), "by": "tool",
        "text": format!("{} {} {}", document.id, document.title, document.tags)}]}}})
    };
    println!(
        "h291 road p (20 `capture` offers of a tool's part): {:?}",
        words(&mut raw, &documents("p"), offer)
    );

    // Road d: the seeding mode, the one road of this build that writes: the metadata as a memory's text, the
    // identifier and the revision in its lineage. Road o: the same with a kind of writer of the host's own.
    let stated = Statement::Workspace {
        workspace: WORKSPACE.to_owned(),
        directory: None,
        existing_project: false,
        resolves: true,
    };
    build
        .provider
        .seed(&stated)
        .expect("the workspace is stated");
    let kept = documents("d");
    let mut last = None;
    for document in &kept {
        let content = MemoryContent {
            category: "REFERENCE".to_owned(),
            summary: format!("{} {}", document.title, document.tags),
            rationale: String::new(),
        };
        let memory = Memory {
            content,
            writer: "assistant".to_owned(),
            lineage: format!("{}@{}", document.id, document.revision),
            author: None,
            own: false,
        };
        let put = Statement::Put {
            workspace: WORKSPACE.to_owned(),
            memory,
        };
        let stored = build.provider.seed(&put).expect("the reference is seeded");
        last = stored.or(last);
    }
    println!(
        "h291 road d (20 seeding puts: title and tags as the summary, identifier@revision as the lineage): each written"
    );
    // A caution on one of them, as a case of the conformance suite states one: this launcher is the product's own
    // seeding mode, which may know no such statement.
    let last = last.expect("a seeded pair");
    let caution = Statement::Caution {
        key: last.key,
        revision: last.revision,
        caution: portable_conformance::Caution::Disputed,
    };
    println!(
        "h291 a caution stated on a seeded row through the product's seeding mode: {:?}",
        build.provider.seed(&caution)
    );
    let foreign = &documents("o")[0];
    let statement = json!({"workspace": WORKSPACE, "write": {"put": {"name": "other-kind", "memory": {
        "category": "REFERENCE", "summary": foreign.title, "rationale": "", "source_kind": "host_reference",
        "lineage": foreign.id}}}});
    let mut seeding = Command::new(BIN);
    seeding
        .args(["gateway", "--seed", &statement.to_string()])
        .env_clear()
        .env("XDG_DATA_HOME", &root);
    println!(
        "h291 road o (a seeding put of the source kind `host_reference`): {:?}",
        ended(seeding)
    );
    // A put with no text at all: the title as the category, the identifier as the lineage, and an empty summary.
    let empty = &documents("o")[1];
    let statement = json!({"workspace": WORKSPACE, "write": {"put": {"name": "no-text", "memory": {
        "category": empty.title, "summary": "", "rationale": "", "source_kind": "assistant",
        "lineage": empty.id}}}});
    let mut seeding = Command::new(BIN);
    seeding
        .args(["gateway", "--seed", &statement.to_string()])
        .env_clear()
        .env("XDG_DATA_HOME", &root);
    let (status, printed, said) = ended(seeding);
    println!(
        "h291 road o (a seeding put with an empty summary, the title as its category): status {status}, {printed:?}, {said:?}"
    );
    let by_title = found(
        &mut host,
        &handle,
        &marker("o", "title", 1),
        &["memory"],
        None,
    )
    .0;
    println!("h291 a Find for that title's marker: {}", json(&by_title));
    if let Ok(written) = serde_json::from_str::<Value>(printed.trim()) {
        let read = ReadRequest {
            request_id: "read".to_owned(),
            handle: handle.clone(),
            source: "memory".to_owned(),
            key: written["object_id"].as_str().unwrap_or_default().to_owned(),
            revision: written["revision"].as_u64().unwrap_or_default(),
            deadline_ms: 5_000,
        };
        println!(
            "h291 the Read of the pair it printed: {:?}",
            host.read(read)
        );
    }

    // The tool mode of this build, bound with both of its sources: what it says beside a tool caller's Find of
    // `host_records` alone, which no candidates can come with there, and beside one of `memory` and `host_records`.
    let launch = json!({"request_id": "launch", "versions": [2], "workspace": WORKSPACE, "principal": "reader-1",
        "host_session": "tools-1", "sources": ["memory", "host_records"], "operations": ["find", "read"]});
    let mut tools = GatewayProcess::start(&root, &["--tools", &launch.to_string()]);
    let offer = json!({"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "h291", "version": "1"}});
    let _ = tools
        .exchange(&json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": offer}));
    tools.send(
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
            .to_string()
            .as_bytes(),
    );
    for (id, sources) in [
        (2, json!(["host_records"])),
        (3, json!(["memory", "host_records"])),
    ] {
        let arguments = json!({"query": marker("d", "title", 7), "sources": sources, "limit": 8});
        let call = json!({"jsonrpc": "2.0", "id": id, "method": "tools/call",
            "params": {"name": "memory_find", "arguments": arguments}});
        let reply = tools.exchange(&call);
        println!(
            "h291 the tool mode at a Find of {sources}: answer {}; sentence {}",
            reply["result"]["content"][0]["text"], reply["result"]["content"][1]["text"]
        );
    }
    let _ = tools.finish();

    // What a reader is given of a seeded reference: a Find for one title's marker, and the Read of its pair.
    let (results, reports) = found(
        &mut host,
        &handle,
        &marker("d", "title", 7),
        &["memory"],
        None,
    );
    println!(
        "h291 a Find for the title's marker of document 7 of road d: {}, reports {}",
        json(&results),
        json(&reports)
    );
    let read = ReadRequest {
        request_id: "read".to_owned(),
        handle: handle.clone(),
        source: "memory".to_owned(),
        key: results[0].key.clone(),
        revision: results[0].revision,
        deadline_ms: 5_000,
    };
    match host.read(read) {
        Reply::Answer(answer) => match answer.body {
            ReadBody::Answered(outcome) => {
                println!("h291 the Read of that pair: {}", json(&outcome))
            }
            other => println!("h291 the Read of that pair: {other:?}"),
        },
        Reply::Unavailable => println!("h291 the Read of that pair: the client's own unavailable"),
    }
    let by_identifier = found(
        &mut host,
        &handle,
        &marker("d", "ident", 7),
        &["memory"],
        None,
    )
    .0;
    println!(
        "h291 a Find for the identifier's marker of that document: {} results",
        by_identifier.len()
    );

    // The end: every gateway closed, the daemon stopped, then the scan of the data root and of the gateways' logs.
    let _ = host.close(WAIT);
    let (_, _, mut log) = raw.finish();
    for entry in std::fs::read_dir(&logs).expect("the logs").flatten() {
        log.push_str(&std::fs::read_to_string(entry.path()).expect("a log in UTF-8"));
    }
    build.provider.stop().expect("the daemon stops");
    let (files, bytes) = weight(&root);
    println!(
        "h291 the data root behind the stop: {files} files, {bytes} bytes; the gateways' logs: {} bytes",
        log.len()
    );
    print_scan(
        &root,
        &["b", "r", "q", "c", "s", "w", "h", "k", "p", "d", "o"],
        &log,
    );
    let summary = format!("{} {}", kept[7].title, kept[7].tags);
    for needle in [marker("d", "title", 7), marker("d", "ident", 7)] {
        for place in data_files::scan(&root, &needle, &[&summary]) {
            println!("h291 place of {needle}: {place}");
        }
    }
    // The roads that keep no marker, asked for the SHA-256 of the whole strings that carried one: Bind's workspace,
    // principal and host session of document 7, a `reach`'s alias and workspace, a candidate's key and fields, and
    // the texts of a refused `write` and `capture`.
    let bound = &documents("b")[7];
    let workspace = format!("ws {}", bound.title);
    let mapped = format!("ws {}", marker("r", "title", 7));
    let (sent, written, offered) = (&documents("c")[7], &documents("w")[7], &documents("p")[7]);
    let summary = format!(
        "{} revision {} {}",
        written.id, written.revision, written.title
    );
    let part = format!("{} {} {}", offered.id, offered.title, offered.tags);
    let digests = [
        (
            "b",
            marker("b", "title", 7),
            vec![workspace.as_str(), bound.id.as_str(), bound.tags.as_str()],
        ),
        ("r", marker("r", "title", 7), vec![mapped.as_str()]),
        ("r", marker("r", "ident", 7), vec![]),
        (
            "c",
            marker("c", "ident", 7),
            vec![sent.id.as_str(), sent.title.as_str(), sent.tags.as_str()],
        ),
        (
            "w",
            marker("w", "ident", 7),
            vec![written.id.as_str(), summary.as_str(), written.tags.as_str()],
        ),
        ("p", marker("p", "ident", 7), vec![part.as_str()]),
    ];
    for (road, needle, texts) in digests {
        let places = data_files::scan(&root, &needle, &texts);
        println!(
            "h291 digests of road {road}: places that hold {needle} or the SHA-256 of it or of {} strings that carried it: {places:?}",
            texts.len()
        );
    }
}

// The prototype's half: a gateway that keeps references (the launch switch `EIDNARA_PROTOTYPE_HOST_REFERENCES=1`), and a
// host stub that owns the documents, checks a reader's access at each fetch and fetches the current revision.

const KEEPS: &str = "EIDNARA_PROTOTYPE_HOST_REFERENCES";
const NOUNS: [&str; 20] = [
    "anchor",
    "beacon",
    "cargo",
    "dredger",
    "estuary",
    "ferry",
    "gantry",
    "hawser",
    "inlet",
    "jetty",
    "keel",
    "lantern",
    "mooring",
    "nautilus",
    "outrigger",
    "pilot",
    "quay",
    "rudder",
    "sextant",
    "tiller",
];
const TOOLS: [&str; 20] = [
    "anvil",
    "bellows",
    "chisel",
    "drawknife",
    "epoxy",
    "froe",
    "gimlet",
    "hacksaw",
    "inshave",
    "jointer",
    "kerf",
    "lathe",
    "mallet",
    "nailset",
    "oilstone",
    "plane",
    "quoin",
    "rasp",
    "spokeshave",
    "trammel",
];

/// A document as the host holds it: its current revision, the metadata it permits a provider to keep, its body, and
/// the readers that may read it now.
struct Held {
    revision: u64,
    title: String,
    tags: String,
    body: String,
    readers: BTreeSet<String>,
}

/// What the host's fetch gave a reader that held `revision` of a key: the answers of a cache's revalidation.
#[derive(Debug, PartialEq, Eq)]
enum Fetched {
    /// The revision is current: the body at it.
    Same(String),
    /// The document changed: the current revision and the body at it.
    Changed(u64, String),
    /// The reader's access ended: nothing of the document.
    Denied,
    /// The document was deleted: nothing.
    Gone,
}

/// The host's own document system. It is the one place that holds a body, and the one that knows who may read.
#[derive(Default)]
struct Desk {
    documents: std::collections::BTreeMap<String, Held>,
    /// The fetches that gave a reader a body, each with the reader, the key and the revision given.
    given: Vec<(String, String, u64)>,
}

impl Desk {
    /// Twenty documents that `reader` may read: document `n` has the title's marker and noun `n`, the tag's marker
    /// and a tool's name in its body alone.
    fn stocked(reader: &str) -> Self {
        let mut desk = Self::default();
        for number in 0..20 {
            let held = Held {
                revision: 3 + number as u64,
                title: format!(
                    "{} {} survey of pier {number}",
                    marker("p", "title", number),
                    NOUNS[number]
                ),
                tags: format!("{} harbor office", marker("p", "tagx", number)),
                body: format!(
                    "The surveyor's {} report {} stays with the host.",
                    TOOLS[number],
                    marker("p", "bodyz", number)
                ),
                readers: BTreeSet::from([reader.to_owned()]),
            };
            desk.documents
                .insert(format!("doc/{}", marker("p", "ident", number)), held);
        }
        desk
    }

    /// The fetch: the access is checked first, at the fetch and against the readers as they are now; then the current
    /// revision is compared with the one the caller holds.
    fn fetch(&mut self, reader: &str, key: &str, revision: u64) -> Fetched {
        let Some(held) = self.documents.get(key) else {
            return Fetched::Gone;
        };
        if !held.readers.contains(reader) {
            return Fetched::Denied;
        }
        self.given
            .push((reader.to_owned(), key.to_owned(), held.revision));
        if held.revision == revision {
            Fetched::Same(held.body.clone())
        } else {
            Fetched::Changed(held.revision, held.body.clone())
        }
    }

    fn key(number: usize) -> String {
        format!("doc/{}", marker("p", "ident", number))
    }
}

/// A gateway of the build bound for one principal under version 2, driven by lines.
struct Session {
    gateway: GatewayProcess,
    handle: String,
    capabilities: String,
    name: String,
    sent: u64,
}

impl Session {
    /// With `keeps`, the gateway is one of the prototype, which keeps references.
    fn open(root: &Path, principal: &str, name: &str, keeps: bool) -> Self {
        Self::leased(root, principal, name, keeps, None)
    }

    /// [`Session::open`], with a lease of `lease_ms` on each reference where one is given.
    fn leased(
        root: &Path,
        principal: &str,
        name: &str,
        keeps: bool,
        lease_ms: Option<u64>,
    ) -> Self {
        let lease =
            lease_ms.map(|lease_ms| ("EIDNARA_PROTOTYPE_REFERENCE_LEASE_MS", lease_ms.to_string()));
        Self::launched(root, principal, name, keeps, lease.as_slice())
    }

    /// [`Session::open`] of a gateway that keeps references and in whose index the host's revision orders the writes,
    /// with a lease of `lease_ms` on each reference where one is given.
    fn ordered(root: &Path, principal: &str, name: &str, lease_ms: Option<u64>) -> Self {
        let mut variables = vec![("EIDNARA_PROTOTYPE_REFERENCE_ORDER", "revision".to_owned())];
        if let Some(lease_ms) = lease_ms {
            variables.push(("EIDNARA_PROTOTYPE_REFERENCE_LEASE_MS", lease_ms.to_string()));
        }
        Self::launched(root, principal, name, true, &variables)
    }

    fn launched(
        root: &Path,
        principal: &str,
        name: &str,
        keeps: bool,
        variables: &[(&str, String)],
    ) -> Self {
        let mut command = gateway_process::gateway_command(root, &[]);
        for (name, value) in variables {
            command.env(name, value);
        }
        if keeps {
            command.env(KEEPS, "1");
        }
        let mut gateway = GatewayProcess::spawn(command);
        let bind = json!({"bind": {"request_id": "b", "versions": [2], "workspace": WORKSPACE, "principal": principal,
            "host_session": name, "sources": ["memory", "host_records", "host_references"],
            "operations": ["find", "read", "write"]}});
        let answer = gateway.exchange(&bind);
        let handle = handle_of(&answer, "b");
        let capabilities = answer["capabilities"].to_string();
        Self {
            gateway,
            handle,
            capabilities,
            name: name.to_owned(),
            sent: 0,
        }
    }

    fn write(&mut self, form: &str, body: Value) -> Value {
        self.sent += 1;
        let write_id = format!("{}-{}", self.name, self.sent);
        self.write_as(&write_id, form, body)
    }

    /// A `write` under a `write_id` that the caller names, so that one can be sent again.
    fn write_as(&mut self, write_id: &str, form: &str, body: Value) -> Value {
        let line = json!({"write": {"request_id": "w", "handle": self.handle, "source": "host_references",
            "write_id": write_id, "deadline_ms": 5000, form: body}});
        self.gateway.exchange(&line)
    }

    /// Hands a reference in: the host's key, its revision and the permitted metadata.
    fn refer(&mut self, key: &str, revision: u64, fields: &[&str]) -> String {
        word(&self.write(
            "refer",
            json!({"key": key, "revision": revision, "fields": fields}),
        ))
    }

    /// Takes a reference back by the pair that the store holds.
    fn retire(&mut self, key: &str, revision: u64) -> String {
        word(&self.write("retire", json!({"key": key, "revision": revision})))
    }

    /// A Find of `sources` with `candidates`: the whole answer.
    fn find(
        &mut self,
        query: &str,
        sources: &[&str],
        limit: u32,
        candidates: Option<Value>,
    ) -> Value {
        let mut line = json!({"find": {"request_id": "f", "handle": self.handle, "query": query, "sources": sources,
            "limit": limit, "deadline_ms": 5000}});
        if let Some(candidates) = candidates {
            line["find"]["candidates"] = candidates;
        }
        self.gateway.exchange(&line)
    }

    /// The results of a Find of the references alone.
    fn referred(&mut self, query: &str, limit: u32) -> Vec<Value> {
        let answer = self.find(query, &["host_references"], limit, None);
        answer["results"]
            .as_array()
            .unwrap_or_else(|| panic!("no results in {answer}"))
            .clone()
    }
}

/// What the host gives `reader` for a query: the Find of the references under the reader's binding, and for each
/// result, which the label asks it to fetch and recheck, what the desk's fetch gave. Each line is a result as the Find
/// answered it and what the reader was given for it.
fn served(desk: &mut Desk, session: &mut Session, reader: &str, query: &str) -> Vec<String> {
    let results = session.referred(query, 32);
    let line = |result: &Value| {
        let (key, revision) = (
            result["key"].as_str().expect("a key"),
            result["revision"].as_u64().expect("a revision"),
        );
        let given = match desk.fetch(reader, key, revision) {
            Fetched::Same(body) => {
                format!("the body at {revision}, current ({} bytes)", body.len())
            }
            Fetched::Changed(current, body) => format!(
                "the body at {current}, the current revision ({} bytes)",
                body.len()
            ),
            Fetched::Denied => "nothing: the host refused the reader".to_owned(),
            Fetched::Gone => "nothing: the document is gone".to_owned(),
        };
        format!("{key}@{revision} label {} -> {given}", result["label"])
    };
    results.iter().map(line).collect()
}

/// The report of the references' source in a Find for `query`: its outcome and its freshness.
fn reported(session: &mut Session, query: &str) -> String {
    let answer = session.find(query, &["host_references"], 32, None);
    let report = &answer["sources"][0];
    format!("{} {}", report["outcome"], report["freshness"])
}

/// The host tells the store what its document is now, for the reader whose binding `session` is: a `refer` of the
/// current pair and metadata where the reader may read it, else a `retire` of the pair that the store holds.
fn told(desk: &Desk, session: &mut Session, reader: &str, key: &str, stored: u64) -> String {
    match desk
        .documents
        .get(key)
        .filter(|held| held.readers.contains(reader))
    {
        Some(held) => format!(
            "refer {}",
            session.refer(key, held.revision, &[&held.title, &held.tags])
        ),
        None => format!("retire {}", session.retire(key, stored)),
    }
}

/// The host's loop with repair, as a replicated store repairs at a read: a Find, the fetch of each result, and a
/// `retire` of each reference whose fetch gave the reader nothing, again until a Find holds no such result. The
/// Finds sent, the references retired and the bodies that the last Find's results gave.
fn repaired(
    desk: &mut Desk,
    session: &mut Session,
    reader: &str,
    query: &str,
) -> (usize, usize, usize) {
    let (mut finds, mut retired) = (0, 0);
    loop {
        finds += 1;
        let (mut dead, mut bodies) = (0, 0);
        for result in session.referred(query, 32) {
            let (key, revision) = (
                result["key"].as_str().expect("a key"),
                result["revision"].as_u64().expect("a revision"),
            );
            if matches!(
                desk.fetch(reader, key, revision),
                Fetched::Denied | Fetched::Gone
            ) {
                assert_eq!(session.retire(key, revision), "\"written\"");
                dead += 1;
            } else {
                bodies += 1;
            }
        }
        retired += dead;
        if dead == 0 {
            return (finds, retired, bodies);
        }
    }
}

/// The repository's own paraphrase set, read from the end-to-end test that holds it: sixty memories of one web
/// service, and twenty-four questions in other words with the number of the memory that answers each.
fn paraphrase_set() -> (Vec<String>, Vec<(String, usize)>) {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packages/e2e-tests/tests/fixture-production-search.test.ts");
    let text = std::fs::read_to_string(file).expect("the end-to-end test's text");
    let block = |opening: &'static str| -> Vec<String> {
        let lines = text
            .lines()
            .skip_while(move |line| !line.starts_with(opening))
            .skip(1);
        let lines = lines.take_while(|line| *line != "];");
        lines
            .map(|line| line.trim().trim_end_matches(',').to_owned())
            .collect()
    };
    let memories = block("const MEMORIES");
    let memories = memories
        .iter()
        .map(|line| serde_json::from_str(line).expect("a memory's string"));
    let questions = block("const QUESTIONS");
    let questions = questions
        .iter()
        .map(|line| serde_json::from_str(line).expect("a question and a number"));
    (memories.collect(), questions.collect())
}

/// Of the questions, for how many the wanted key is the first result and for how many it is among the results.
fn hits(answers: &[(Vec<Value>, String)]) -> (usize, usize) {
    let first = answers
        .iter()
        .filter(|(results, wanted)| results.first().is_some_and(|it| it["key"] == **wanted));
    let among = answers
        .iter()
        .filter(|(results, wanted)| results.iter().any(|it| it["key"] == **wanted));
    (first.count(), among.count())
}

#[test]
fn a_reference_source_and_a_host_that_rechecks() {
    let mut build = Build::started();
    let root = build.root();
    let reader = "ada";
    let mut desk = Desk::stocked(reader);
    let title = |number: usize| marker("p", "title", number);
    let mut logs = String::new();

    let mut plain = Session::open(&root, reader, "ada-plain", false);
    let refused = plain.write(
        "refer",
        json!({"key": "doc/x", "revision": 1, "fields": ["x"]}),
    );
    println!(
        "h291 proto a gateway without the switch: capabilities {}; a `refer` answers {refused}",
        plain.capabilities
    );
    logs.push_str(&plain.gateway.finish().2);

    let mut ada = Session::open(&root, reader, "ada-1", true);
    println!(
        "h291 proto capabilities of a version 2 binding of a gateway that keeps references: {}",
        ada.capabilities
    );
    let mut handed = BTreeSet::new();
    for (key, held) in &desk.documents {
        handed.insert(ada.refer(key, held.revision, &[&held.title, &held.tags]));
    }
    println!(
        "h291 proto 20 references handed in for {reader}, each a `refer` of key, revision, title and tags: {handed:?}"
    );
    let whole = ada.find(&title(3), &["host_references"], 32, None);
    println!("h291 proto a Find of the references for one title's marker, word for word: {whole}");
    let read = json!({"read": {"request_id": "r", "handle": ada.handle, "source": "host_references",
        "key": Desk::key(3), "revision": 6, "deadline_ms": 5000}});
    println!(
        "h291 proto a Read of that pair: {}",
        ada.gateway.exchange(&read)
    );

    // The contract's client reads the label as a word of its own.
    let log = build.scratch.path().join("typed.log");
    let mut command = Command::new(BIN);
    let file = std::fs::File::create(&log).expect("the gateway's log");
    command
        .arg("gateway")
        .env_clear()
        .env("XDG_DATA_HOME", &root)
        .env(KEEPS, "1")
        .stderr(file);
    let mut typed = Client::spawn(&mut command).expect("the gateway starts");
    let sources = ["memory".to_owned(), "host_references".to_owned()];
    let (handle, _) = bound(
        &mut typed,
        [WORKSPACE, reader, "ada-typed"],
        &sources,
        &["find", "read"],
    );
    let (results, reports) = found(&mut typed, &handle, &title(3), &["host_references"], None);
    println!("h291 proto the same Find through the contract's client: {results:?}, {reports:?}");
    println!(
        "h291 proto the contract's client holds content beside that result: {}",
        typed.held(&results[0]).is_some()
    );
    let _ = typed.close(WAIT);
    logs.push_str(&std::fs::read_to_string(&log).expect("a log in UTF-8"));

    // The tool mode of the same build: a tool caller's Find of the references, and what the mode says beside it.
    let launch = json!({"request_id": "launch", "versions": [2], "workspace": WORKSPACE, "principal": reader,
        "host_session": "ada-tools", "sources": ["memory", "host_references"], "operations": ["find", "read"]});
    let mut command = gateway_process::gateway_command(&root, &["--tools", &launch.to_string()]);
    command.env(KEEPS, "1");
    let mut tools = GatewayProcess::spawn(command);
    let offer = json!({"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "h291", "version": "1"}});
    let _ = tools
        .exchange(&json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": offer}));
    let started = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
    tools.send(started.to_string().as_bytes());
    let arguments = json!({"query": title(3), "sources": ["host_references"], "limit": 8});
    let call = json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call",
        "params": {"name": "memory_find", "arguments": arguments}});
    println!(
        "h291 proto the tool mode's reply to a tool caller's Find of the references: {}",
        tools.exchange(&call)["result"]
    );
    logs.push_str(&tools.finish().2);

    // What the ranked search can do with metadata alone: twenty questions of each kind, five results each.
    let keyed = |results: Vec<Value>, number: usize| (results, Desk::key(number));
    let by_title: Vec<_> = (0..20)
        .map(|number| keyed(ada.referred(NOUNS[number], 5), number))
        .collect();
    let by_tags: Vec<_> = (0..20)
        .map(|number| keyed(ada.referred(&marker("p", "tagx", number), 5), number))
        .collect();
    let by_body: Vec<_> = (0..20)
        .map(|number| keyed(ada.referred(TOOLS[number], 5), number))
        .collect();
    let candidate = |(key, held): (&String, &Held)| {
        json!({"source": "host_records", "key": key,
        "revision": held.revision, "fields": [held.title, held.tags, held.body]})
    };
    let sent: Vec<Value> = desk.documents.iter().map(candidate).collect();
    let results_of = |answer: Value| answer["results"].as_array().expect("results").clone();
    let by_body_sent: Vec<_> = (0..20)
        .map(|number| {
            keyed(
                results_of(ada.find(TOOLS[number], &["host_records"], 5, Some(json!(sent)))),
                number,
            )
        })
        .collect();
    println!(
        "h291 rank, 20 questions a kind, (first, among 5): over the references by a title's word {:?}, by a tag's word {:?}, by a word of the body alone {:?}; over candidates that carry the body by that word {:?}",
        hits(&by_title),
        hits(&by_tags),
        hits(&by_body),
        hits(&by_body_sent)
    );

    // Case A: nothing changed.
    println!(
        "h291 case A unchanged: {:?}",
        served(&mut desk, &mut ada, reader, &title(3))
    );

    // Case B: the body changed and with it the revision; the metadata is as it was.
    let key = Desk::key(4);
    let held = desk.documents.get_mut(&key).expect("document 4");
    (held.revision, held.body) = (held.revision + 1, format!("{} Amended.", held.body));
    println!(
        "h291 case B the body changed, the store not told: {:?}",
        served(&mut desk, &mut ada, reader, &title(4))
    );
    println!(
        "h291 report of the references, the store not told, case B: {}",
        reported(&mut ada, &title(4))
    );
    println!(
        "h291 case B the host tells the store: {}",
        told(&desk, &mut ada, reader, &key, 7)
    );
    println!(
        "h291 case B the body changed, the store told: {:?}",
        served(&mut desk, &mut ada, reader, &title(4))
    );

    // Case C: the title changed.
    let key = Desk::key(5);
    let held = desk.documents.get_mut(&key).expect("document 5");
    (held.revision, held.title) = (
        held.revision + 1,
        "h291renamp05 windlass survey of pier 5".to_owned(),
    );
    println!(
        "h291 case C renamed, not told, asked by the old title's word: {:?}",
        served(&mut desk, &mut ada, reader, &title(5))
    );
    println!(
        "h291 case C renamed, not told, asked by the new title's word: {:?}",
        served(&mut desk, &mut ada, reader, "h291renamp05")
    );
    println!(
        "h291 report of the references, the store not told, case C: {}",
        reported(&mut ada, &title(5))
    );
    println!(
        "h291 case C the host tells the store: {}",
        told(&desk, &mut ada, reader, &key, 8)
    );
    println!(
        "h291 case C renamed, told, asked by the old title's word: {:?}",
        served(&mut desk, &mut ada, reader, &title(5))
    );
    println!(
        "h291 case C renamed, told, asked by the new title's word: {:?}",
        served(&mut desk, &mut ada, reader, "h291renamp05")
    );

    // Case D: the reader's access ended. The probes are words of the title, of the tags and of the body, and one of none.
    let key = Desk::key(6);
    desk.documents
        .get_mut(&key)
        .expect("document 6")
        .readers
        .clear();
    println!(
        "h291 case D access ended, the store not told: {:?}",
        served(&mut desk, &mut ada, reader, &title(6))
    );
    let probes = [
        title(6),
        NOUNS[6].to_owned(),
        "pier 6".to_owned(),
        marker("p", "tagx", 6),
        TOOLS[6].to_owned(),
        "zebra".to_owned(),
    ];
    let named = |session: &mut Session| -> Vec<String> {
        let names = |probe: &&String| {
            session
                .referred(probe, 32)
                .iter()
                .any(|result| result["key"] == key.as_str())
        };
        probes.iter().filter(names).cloned().collect()
    };
    println!(
        "h291 case D the probes by which a Find still names the document to that reader: {:?} of {probes:?}",
        named(&mut ada)
    );
    println!(
        "h291 report of the references, the store not told, case D: {}",
        reported(&mut ada, &title(6))
    );
    println!(
        "h291 case D the host tells the store: {}",
        told(&desk, &mut ada, reader, &key, 9)
    );
    println!(
        "h291 case D access ended, the store told: {:?}; probes that name it: {:?}",
        served(&mut desk, &mut ada, reader, &title(6)),
        named(&mut ada)
    );

    // Case E: the document was deleted.
    let key = Desk::key(7);
    desk.documents.remove(&key);
    println!(
        "h291 case E deleted, the store not told: {:?}",
        served(&mut desk, &mut ada, reader, &title(7))
    );
    println!(
        "h291 report of the references, the store not told, case E: {}",
        reported(&mut ada, &title(7))
    );
    println!(
        "h291 case E the host tells the store: {}",
        told(&desk, &mut ada, reader, &key, 10)
    );
    println!(
        "h291 case E deleted, the store told: {:?}",
        served(&mut desk, &mut ada, reader, &title(7))
    );

    // Case F: a principal that was handed nothing.
    let mut ben = Session::open(&root, "ben", "ben-1", true);
    println!(
        "h291 case F another principal's Find for a title that the first one finds: {}",
        ben.find(&title(3), &["host_references"], 32, None)
    );
    logs.push_str(&ben.gateway.finish().2);

    // Case G: forty references that hold one word; the reader's access to the thirty-two lowest keys ended.
    for number in 0..40 {
        let held = Held {
            revision: 1,
            title: format!("ledgerbulk item {number}"),
            tags: "bulk".to_owned(),
            body: format!("bulk body {number}"),
            readers: BTreeSet::from([reader.to_owned()]),
        };
        assert_eq!(
            ada.refer(&format!("bulk/{number:02}"), 1, &[&held.title, &held.tags]),
            "\"written\""
        );
        desk.documents.insert(format!("bulk/{number:02}"), held);
    }
    for number in 0..32 {
        desk.documents
            .get_mut(&format!("bulk/{number:02}"))
            .expect("a bulk document")
            .readers
            .clear();
    }
    let bodies = |lines: &[String]| {
        lines
            .iter()
            .filter(|line| line.contains("the body at"))
            .count()
    };
    let lines = served(&mut desk, &mut ada, reader, "ledgerbulk");
    println!(
        "h291 case G 40 references of one word, 32 ended, limit 32, the store not told: {} results, {} bodies given, 8 readable",
        lines.len(),
        bodies(&lines)
    );
    println!(
        "h291 report of the references, the store not told, case G: {}",
        reported(&mut ada, "ledgerbulk")
    );
    println!(
        "h291 case G the host's loop with repair (Finds, references retired, bodies given): {:?}",
        repaired(&mut desk, &mut ada, reader, "ledgerbulk")
    );
    let lines = served(&mut desk, &mut ada, reader, "ledgerbulk");
    println!(
        "h291 case G the same Find behind the repair: {} results, {} bodies given, 8 readable",
        lines.len(),
        bodies(&lines)
    );
    for number in 0..108 {
        let readers = if number < 100 {
            BTreeSet::new()
        } else {
            BTreeSet::from([reader.to_owned()])
        };
        let held = Held {
            revision: 1,
            title: format!("ledgerwide item {number}"),
            tags: "wide".to_owned(),
            body: format!("wide body {number}"),
            readers,
        };
        assert_eq!(
            ada.refer(&format!("wide/{number:03}"), 1, &[&held.title, &held.tags]),
            "\"written\""
        );
        desk.documents.insert(format!("wide/{number:03}"), held);
    }
    println!(
        "h291 case G 108 references of one word, 100 ended, the host's loop with repair (Finds, references retired, bodies given): {:?}",
        repaired(&mut desk, &mut ada, reader, "ledgerwide")
    );

    // The repository's paraphrase set under a principal of its own: the first five words of a memory as its metadata,
    // against the whole text sent as candidates.
    let (memories, questions) = paraphrase_set();
    let mut cat = Session::open(&root, "cat", "cat-1", true);
    let name = |number: usize| format!("mem/{number:02}");
    for (number, memory) in memories.iter().enumerate() {
        let opening = memory
            .split_whitespace()
            .take(5)
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(cat.refer(&name(number), 1, &[&opening]), "\"written\"");
    }
    let sent: Vec<Value> = (memories.iter().enumerate())
        .map(|(number, memory)| json!({"source": "host_records", "key": name(number), "revision": 1, "fields": [memory]}))
        .collect();
    let over_metadata: Vec<_> = questions
        .iter()
        .map(|(question, target)| (cat.referred(question, 10), name(*target)))
        .collect();
    let over_text: Vec<_> = (questions.iter())
        .map(|(question, target)| {
            (
                results_of(cat.find(question, &["host_records"], 10, Some(json!(sent)))),
                name(*target),
            )
        })
        .collect();
    println!(
        "h291 rank on the repository's paraphrase set, {} memories and {} questions, limit 10, (first, among 10): over references of the first five words {:?}; over candidates of the whole text {:?}",
        memories.len(),
        questions.len(),
        hits(&over_metadata),
        hits(&over_text)
    );
    logs.push_str(&cat.gateway.finish().2);

    // Case H: the gateway ended and the daemon restarted; the index is what the next gateway reads.
    logs.push_str(&ada.gateway.finish().2);
    let restarted = build
        .provider
        .set_store(&portable_conformance::StoreState::Restarted);
    restarted.expect("the daemon restarts");
    let mut ada = Session::open(&root, reader, "ada-2", true);
    println!(
        "h291 case H behind a restart of gateway and daemon: {:?}",
        served(&mut desk, &mut ada, reader, &title(3))
    );
    println!(
        "h291 case H the report of that Find: {}",
        ada.find(&title(3), &["host_references"], 32, None)["sources"]
    );

    // The two counts of the bet, from the desk's own record of what it gave: a body at a revision that was not the
    // document's current one, and a body to a reader that the document does not list.
    let stale = |(_, key, revision): &&(String, String, u64)| {
        desk.documents
            .get(key)
            .is_none_or(|held| held.revision != *revision)
    };
    println!(
        "h291 count: {} fetches gave a body; of them {} at a revision that is not the document's current one now",
        desk.given.len(),
        desk.given.iter().filter(stale).count()
    );

    // The scan with the daemon up and the gateways idle: every file under the data root for the markers of the twenty
    // documents, and for the SHA-256 of each body.
    print_scan(&root, &["p"], &logs);
    let mut digests = 0;
    for number in [0, 1, 2, 3, 8, 9, 19] {
        let body = &desk.documents[&Desk::key(number)].body;
        digests += data_files::scan(&root, &marker("p", "bodyz", number), &[body]).len();
    }
    println!(
        "h291 scan: places that hold a body's marker or the SHA-256 of a body, of 7 documents: {digests}"
    );
    let index = root.join("eidnara/portable-references");
    for entry in std::fs::read_dir(&index)
        .expect("the index's directory")
        .flatten()
    {
        let name = entry.file_name().to_string_lossy().into_owned();
        let bytes = std::fs::read(entry.path()).expect("an index file");
        let members = |list: &str| -> BTreeSet<String> {
            let parsed: Value = serde_json::from_slice(&bytes).unwrap_or_default();
            let entries = parsed[list].as_array().cloned().unwrap_or_default();
            entries
                .iter()
                .filter_map(Value::as_object)
                .flat_map(|object| object.keys().cloned())
                .collect()
        };
        let count = |list: &str| -> usize {
            let parsed: Value = serde_json::from_slice(&bytes).unwrap_or_default();
            parsed[list].as_array().map_or(0, Vec::len)
        };
        println!(
            "h291 index file {}: {} bytes; {} references with the members {:?}; {} receipts with the members {:?}",
            place(&name),
            bytes.len(),
            count("references"),
            members("references"),
            count("effects"),
            members("effects")
        );
        // What the index holds of the two references that the host retired, of documents 6 and 7, and how the file's
        // bytes divide between the references and the receipts.
        let parsed: Value = serde_json::from_slice(&bytes).unwrap_or_default();
        let weigh = |list: &str| serde_json::to_vec(&parsed[list]).map_or(0, |list| list.len());
        let naming = |list: &str, key: &str| -> usize {
            let entries = parsed[list].as_array().cloned().unwrap_or_default();
            entries.iter().filter(|entry| entry["key"] == key).count()
        };
        if parsed.is_object() {
            let retired = [Desk::key(6), Desk::key(7)];
            println!(
                "h291 index file: {} bytes of references, {} bytes of receipts; the retired keys of documents 6 and 7 stand in {:?} references and in {:?} receipts",
                weigh("references"),
                weigh("effects"),
                retired
                    .iter()
                    .map(|key| naming("references", key))
                    .collect::<Vec<_>>(),
                retired
                    .iter()
                    .map(|key| naming("effects", key))
                    .collect::<Vec<_>>()
            );
        }
    }

    // The paraphrase set again with more and fewer words of a memory as its metadata, a principal for each, and the
    // bytes of the texts that the metadata holds. It stands behind the index's weighing, which it would change.
    let whole_bytes: usize = memories.iter().map(String::len).sum();
    for words in [3, 5, 8, 12, 1000] {
        let principal = format!("cat-{words}");
        let mut other = Session::open(&root, &principal, &principal, true);
        let mut kept = 0;
        for (number, memory) in memories.iter().enumerate() {
            let opening = memory
                .split_whitespace()
                .take(words)
                .collect::<Vec<_>>()
                .join(" ");
            kept += opening.len();
            assert_eq!(other.refer(&name(number), 1, &[&opening]), "\"written\"");
        }
        let answers: Vec<_> = questions
            .iter()
            .map(|(question, target)| (other.referred(question, 10), name(*target)))
            .collect();
        println!(
            "h291 rank on the paraphrase set over references of the first {words} words, (first, among 10): {:?}; {kept} of {whole_bytes} bytes of the texts kept",
            hits(&answers)
        );
        logs.push_str(&other.gateway.finish().2);
    }

    // Case I: a careless host hands a piece of the body in among the metadata; the provider cannot tell.
    let held = &desk.documents[&Desk::key(19)];
    println!(
        "h291 case I a `refer` whose third field is the body: {}",
        ada.refer(
            &Desk::key(19),
            held.revision,
            &[&held.title, &held.tags, &held.body]
        )
    );
    let places = data_files::scan(&root, &marker("p", "bodyz", 19), &[&held.body]);
    println!(
        "h291 case I places of that body's marker: {:?}",
        places.iter().map(|line| place(line)).collect::<Vec<_>>()
    );
    // The most of a body that one reference can carry: the bound on the fields of a `refer`, which is a candidate's.
    let most = portable_contract::MAX_CANDIDATE_FIELDS_TOTAL_BYTES;
    let long = |bytes: usize| "b".repeat(bytes);
    println!(
        "h291 case I a `refer` whose one field holds {most} bytes: {}; one byte more: {}",
        ada.refer("doc/long", 1, &[&long(most)]),
        ada.refer("doc/longer", 1, &[&long(most + 1)])
    );
    logs.push_str(&ada.gateway.finish().2);
    build.provider.stop().expect("the daemon stops");
}

const LEASE_MS: u64 = 1_500;

/// The references and the receipts that the workspace's index holds, and its bytes.
fn index_counts(root: &Path) -> (usize, usize, usize) {
    let mut counts = (0, 0, 0);
    for entry in std::fs::read_dir(root.join("eidnara/portable-references"))
        .expect("the index's directory")
        .flatten()
    {
        let bytes = std::fs::read(entry.path()).expect("an index file");
        let parsed: Value = serde_json::from_slice(&bytes).unwrap_or_default();
        if parsed.is_object() {
            let count = |list: &str| parsed[list].as_array().map_or(0, Vec::len);
            counts = (count("references"), count("effects"), bytes.len());
        }
    }
    counts
}

/// A lease on a reference, after the leases of a distributed file cache: a gateway whose launch names a lease passes
/// over a reference that was handed in longer ago, so an access that ended in the host's system ends in the Find's
/// answers within one lease though the host told the store nothing. The control is a gateway without a lease over the
/// same index. The price is printed too: behind the lease a readable document is found no longer until the host hands
/// it in again, and each renewal is a `write` with its receipt.
#[test]
fn a_lease_bounds_how_long_a_find_names_what_the_host_no_longer_shows() {
    let mut build = Build::started();
    let root = build.root();
    let reader = "ada";
    let mut desk = Desk::stocked(reader);
    let title = |number: usize| marker("p", "title", number);
    let mut leased = Session::leased(&root, reader, "ada-leased", true, Some(LEASE_MS));
    let mut plain = Session::open(&root, reader, "ada-plain", true);
    let handed = std::time::Instant::now();
    for (key, held) in &desk.documents {
        assert_eq!(
            leased.refer(key, held.revision, &[&held.title, &held.tags]),
            "\"written\""
        );
    }
    // The reader's access to document 6 ends in the host's system, and the host tells the store nothing, now or later.
    let key = Desk::key(6);
    desk.documents
        .get_mut(&key)
        .expect("document 6")
        .readers
        .clear();
    let probes = [title(6), NOUNS[6].to_owned(), marker("p", "tagx", 6)];
    let named = |session: &mut Session| {
        let names = |probe: &&String| {
            session
                .referred(probe, 32)
                .iter()
                .any(|result| result["key"] == key.as_str())
        };
        probes.iter().filter(names).count()
    };
    let state = |leased: &mut Session, plain: &mut Session| {
        format!(
            "probes that name the closed document, of 3: with the lease {}, without {}; results for a readable document's title: with {}, without {}",
            named(leased),
            named(plain),
            leased.referred(&title(3), 32).len(),
            plain.referred(&title(3), 32).len()
        )
    };
    println!(
        "h291 lease of {LEASE_MS} ms, {} ms behind the hand-in: {}",
        handed.elapsed().as_millis(),
        state(&mut leased, &mut plain)
    );
    std::thread::sleep(Duration::from_millis(LEASE_MS + 300).saturating_sub(handed.elapsed()));
    println!(
        "h291 lease of {LEASE_MS} ms, {} ms behind the hand-in: {}",
        handed.elapsed().as_millis(),
        state(&mut leased, &mut plain)
    );
    println!(
        "h291 lease: the index behind the first hand-in (references, receipts, bytes): {:?}",
        index_counts(&root)
    );

    // The host renews: it hands in again what the reader may read now. It needs no list of what ended.
    let mut renewed = 0;
    for (key, held) in desk
        .documents
        .iter()
        .filter(|(_, held)| held.readers.contains(reader))
    {
        assert_eq!(
            leased.refer(key, held.revision, &[&held.title, &held.tags]),
            "\"written\""
        );
        renewed += 1;
    }
    println!(
        "h291 lease: the host handed in again the {renewed} documents that the reader may read; then: {}",
        state(&mut leased, &mut plain)
    );
    println!(
        "h291 lease: what the reader is given for the closed document's title: with the lease {:?}, without {:?}",
        served(&mut desk, &mut leased, reader, &title(6)),
        served(&mut desk, &mut plain, reader, &title(6))
    );
    println!(
        "h291 lease: the index behind one renewal (references, receipts, bytes): {:?}",
        index_counts(&root)
    );
    let _ = (leased.gateway.finish(), plain.gateway.finish());

    // The lease under the order by revision, for a principal of its own: a renewal is a `refer` of the same pair, which
    // the order takes as written, and which starts the lease anew and leaves no receipt.
    let mut both = Session::ordered(&root, "eve", "eve-leased", Some(LEASE_MS));
    let handed = std::time::Instant::now();
    for (key, held) in &desk.documents {
        assert_eq!(
            both.refer(key, held.revision, &[&held.title, &held.tags]),
            "\"written\""
        );
    }
    std::thread::sleep(Duration::from_millis(LEASE_MS + 300).saturating_sub(handed.elapsed()));
    let behind = both.referred(&title(3), 32).len();
    let mut renewals = BTreeSet::new();
    for (key, held) in desk
        .documents
        .iter()
        .filter(|(_, held)| held.readers.contains(reader))
    {
        renewals.insert(both.refer(key, held.revision, &[&held.title, &held.tags]));
    }
    println!(
        "h291 lease under the order by revision: results for a readable document's title behind the lease {behind}; a renewal of the same pair answers {renewals:?}; results behind the renewal {}, and for the closed document {}; the principal's entries (references, receipts, tombstones, bytes, entries of document 7's key): {:?}",
        both.referred(&title(3), 32).len(),
        both.referred(&title(6), 32).len(),
        held_for(&root, "eve", &Desk::key(7))
    );
    let _ = both.gateway.finish();

    // A workspace's delete by a command whose launch has the switch takes the index too: the outside seat h224's hunk.
    let operator = ["--workspace", WORKSPACE, "--operator", "op-1"];
    let mut delete = gateway_process::delete_command(&root, &operator);
    delete.env(KEEPS, "1");
    println!(
        "h291 delete-memory of the workspace by a command with the switch: {:?}; the index then (references, receipts, bytes): {:?}",
        ended(delete),
        index_counts(&root)
    );
    build.provider.stop().expect("the daemon stops");
}

const INDEX_LISTS: [&str; 3] = ["references", "effects", "tombstones"];

/// What the workspace's index holds for one principal: its references, its receipts and its tombstones, the bytes of
/// those entries, and how many of them hold `key` as their key.
fn held_for(root: &Path, principal: &str, key: &str) -> (usize, usize, usize, usize, usize) {
    let mut held = (0, 0, 0, 0, 0);
    let index = root.join("eidnara/portable-references");
    for entry in std::fs::read_dir(index)
        .expect("the index's directory")
        .flatten()
    {
        let bytes = std::fs::read(entry.path()).expect("an index file");
        let parsed: Value = serde_json::from_slice(&bytes).unwrap_or_default();
        for (at, list) in INDEX_LISTS.iter().enumerate() {
            let entries = parsed[*list].as_array().cloned().unwrap_or_default();
            for entry in entries
                .iter()
                .filter(|entry| entry["principal"] == principal)
            {
                match at {
                    0 => held.0 += 1,
                    1 => held.1 += 1,
                    _ => held.2 += 1,
                }
                held.3 += entry.to_string().len();
                held.4 += usize::from(entry["key"] == key);
            }
        }
    }
    held
}

/// One sequence of writes for the principal of `session`, with a write that arrives late at three places, and what
/// each was answered: the lines of the comparison between an index of receipts and one that the revision orders.
fn out_of_order(root: &Path, session: &mut Session, desk: &Desk, principal: &str) -> Vec<String> {
    let refer = |number: usize, revision: u64| {
        let held = &desk.documents[&Desk::key(number)];
        json!({"key": Desk::key(number), "revision": revision, "fields": [held.title, held.tags]})
    };
    let retire =
        |number: usize, revision: u64| json!({"key": Desk::key(number), "revision": revision});
    for number in 0..20 {
        session.write("refer", refer(number, 3 + number as u64));
    }
    let mut said = Vec::new();
    let sent = word(&session.write_as("again", "refer", refer(3, 6)));
    let again = word(&session.write_as("again", "refer", refer(3, 6)));
    said.push(format!(
        "a `refer`, and the same sent again under its `write_id`: {sent}, {again}"
    ));
    let newer = word(&session.write("refer", refer(4, 8)));
    let late = session.write("refer", refer(4, 7));
    let named = session.referred(&marker("p", "title", 4), 32);
    said.push(format!(
        "revision 8 of a document handed in ({newer}), then revision 7 arriving late under a `write_id` of its own: {late}; a Find then names revision {}",
        named[0]["revision"]
    ));
    let sent = word(&session.write_as("gone", "retire", retire(6, 9)));
    let again = word(&session.write_as("gone", "retire", retire(6, 9)));
    said.push(format!(
        "a `retire`, and the same sent again under its `write_id`: {sent}, {again}"
    ));
    let late = word(&session.write("refer", refer(6, 9)));
    let found = session.referred(&marker("p", "title", 6), 32).len();
    said.push(format!(
        "a `refer` of the retired pair arriving late under a `write_id` of its own: {late}; results of a Find for its title then: {found}"
    ));
    let back = word(&session.write("refer", refer(6, 10)));
    said.push(format!(
        "a `refer` of that key at a newer revision, the document having come back: {back}"
    ));
    session.write("retire", retire(7, 10));
    for _ in 0..3 {
        for number in (0..20).filter(|number| *number != 7) {
            let revision = match number {
                4 => 8,
                6 => 10,
                _ => 3 + number as u64,
            };
            session.write("refer", refer(number, revision));
        }
    }
    said.push(format!(
        "behind a `retire` of document 7 and three renewals of the nineteen others (references, receipts, tombstones, bytes of them, entries that hold document 7's key): {:?}",
        held_for(root, principal, &Desk::key(7))
    ));
    said
}

/// The index of receipts against one in which the host's revision orders the writes of a key, after a conditional
/// write: one sequence for a principal of each, over one workspace's index, with a write that arrives late.
#[test]
fn the_hosts_revision_orders_the_writes_of_a_reference_where_receipts_do_not() {
    let mut build = Build::started();
    let root = build.root();
    let desk = Desk::stocked("ada");
    let mut kept = Session::open(&root, "ada", "ada-receipts", true);
    let mut ordered = Session::ordered(&root, "eve", "eve-ordered", None);
    for (mode, session, principal) in [
        ("receipts", &mut kept, "ada"),
        ("revision", &mut ordered, "eve"),
    ] {
        for line in out_of_order(&root, session, &desk, principal) {
            println!("h291 order by {mode}: {line}");
        }
    }
    let _ = (kept.gateway.finish(), ordered.gateway.finish());
    build.provider.stop().expect("the daemon stops");
}

/// The user's switch that turns a project's memory off, beside the prototype's index, as the outside seat h224 laid
/// it at an earlier base: a project whose own file sets `memory.enabled` to `false` is bound by a gateway that keeps
/// references, and a project with no such file is the control. The contract says of a binding made while memory is
/// turned off that it writes nothing and that a `write` under it answers `denied`.
#[test]
fn a_reference_under_a_binding_made_while_memory_is_off() {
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
        // A memory of the project through the seeding mode, which shows whether the project's memory is on.
        let statement = json!({"workspace": format!("ws-{name}"), "directory": project, "existing_project": true,
            "write": {"put": {"name": "memory-1", "memory": {"category": "FACT", "summary": "the harbor ledger",
            "rationale": "", "source_kind": "assistant", "lineage": "eidnara_memory"}}}});
        let mut seeding = Command::new(BIN);
        seeding
            .args(["gateway", "--seed", &statement.to_string()])
            .env_clear()
            .env("XDG_DATA_HOME", &root);
        let (status, _, said) = ended(seeding);
        println!("h291 memory {name}: the seeding mode's put ends with status {status}, {said:?}");
        let mut command = gateway_process::gateway_command(&root, &[]);
        command.env(KEEPS, "1");
        let mut gateway = GatewayProcess::spawn(command);
        let bind = json!({"bind": {"request_id": "b", "versions": [2], "workspace": format!("ws-{name}"),
            "principal": "ada", "host_session": "s-1", "sources": ["memory", "host_references"],
            "operations": ["find", "read", "write"], "directory": project, "existing_project": true}});
        let handle = handle_of(&gateway.exchange(&bind), "b");
        let refer = json!({"write": {"request_id": "w", "handle": handle, "source": "host_references",
            "write_id": "w-1", "deadline_ms": 5000,
            "refer": {"key": format!("doc/{name}"), "revision": 1, "fields": [format!("h291memory{name} ledger")]}}});
        let handed = gateway.exchange(&refer);
        let find = |sources: Value, query: &str| {
            json!({"find": {"request_id": "f", "handle": handle, "query": query,
            "sources": sources, "limit": 8, "deadline_ms": 5000}})
        };
        let of_references = gateway.exchange(&find(
            json!(["host_references"]),
            &format!("h291memory{name}"),
        ));
        let of_memory = gateway.exchange(&find(json!(["memory"]), "ledger"));
        println!(
            "h291 memory {name}: a `refer` answers {handed}; a Find of the references answers {of_references}; a Find of `memory` answers {of_memory}"
        );
        let _ = gateway.finish();
    }
    build.provider.stop().expect("the daemon stops");
}
