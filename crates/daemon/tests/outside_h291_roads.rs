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
        build.provider.seed(&put).expect("the reference is seeded");
    }
    println!(
        "h291 road d (20 seeding puts: title and tags as the summary, identifier@revision as the lineage): each written"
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
}
