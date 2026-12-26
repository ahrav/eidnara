//! The gateway's tool mode, `gateway --tools`, as a process over the fixture daemon: its listing, what a call can and
//! cannot name, the launches that do not bind, each arm of the protocol, what the log and the results hold, and each
//! answer word beside a plain gateway's answer. A shed call and the refusal of the reserved path, which no process shows
//! at will, run through the library. `portable_gateway_ended.rs` holds the servers that a signal ended.

use std::path::Path;
use std::time::{Duration, Instant};

use portable_contract::{
    KEY_BYTES, LIMIT, MAX_LINE_BYTES, MAX_LIST_ENTRIES, MAX_QUERY_BYTES, MAX_REVISION, WORD_BYTES,
};
use portable_gateway::{Arrival, Gateway, Served, ToolLaunch, serve_tools};
use serde_json::{Value, json};

use super::Daemon;
use super::process::{key_forms, place_marker, run, seeded, started};
use crate::support::gateway_process::{
    GatewayProcess as Process, bind, find, gateway_command, handle_of, put, read, text,
};

const README: &str = include_str!("../../../../README.md");
const CONTRACT: &str = include_str!("../../../../docs/portable-contract.md");

/// `<bind>` for `workspace`: Bind's request as JSON text.
fn launch(workspace: &str) -> String {
    bind("launch", workspace)["bind"].to_string()
}

/// A tool server on `daemon` bound to `workspace`, started once only the test's own connection is held.
async fn server(daemon: &Daemon, workspace: &str) -> Process {
    started(daemon, &["--tools", &launch(workspace)]).await
}

fn request(id: impl Into<Value>, method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id.into(), "method": method, "params": params})
}

/// A call as a line, with `arguments` as the text it is given.
fn call(id: u64, tool: &str, arguments: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":{id},"method":"tools/call","params":{{"name":"{tool}","arguments":{arguments}}}}}"#
    )
}

fn find_call(id: u64, query: &str) -> String {
    let arguments = json!({"query": query, "sources": ["memory"], "limit": 8});
    call(id, "memory_find", &arguments.to_string())
}

fn read_call(id: u64, key: &Value, revision: u64) -> String {
    let arguments = json!({"source": "memory", "key": key, "revision": revision});
    call(id, "memory_read", &arguments.to_string())
}

/// Sends `line` and returns the reply's result.
fn result(server: &mut Process, line: &str) -> Value {
    server.send(line.as_bytes());
    let mut reply = server.answer();
    assert!(reply["error"].is_null(), "{reply}");
    reply["result"].take()
}

/// The lines of `log` as JSON.
fn notes(log: &str) -> Vec<Value> {
    log.lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect()
}

/// The outcome of each `answered` line of `log`, the launch's first.
fn outcomes(log: &str) -> Vec<String> {
    notes(log)
        .iter()
        .filter(|note| note["event"] == "answered")
        .map(|note| note["outcome"].as_str().expect("an outcome").to_owned())
        .collect()
}

/// Sends `lines` to `server`, ends its input, and returns its reply lines as written and its log. The status is 0.
fn session(mut server: Process, lines: &[String]) -> (Vec<String>, String) {
    for line in lines {
        server.send(line.as_bytes());
    }
    let (status, replies, log) = server.finish();
    assert_eq!(status, 0, "{log}");
    (replies, log)
}

/// `tools/list` is the listing that `README.md` holds, member for member, and each bound a description states is the
/// contract crate's constant. A third tool, a drifted schema or a bound written by hand that the constant left behind
/// fails.
#[tokio::test]
async fn the_listing_is_the_readmes_and_states_the_contracts_bounds() {
    let (_, section) = README
        .split_once("\n### The gateway's tool mode\n")
        .expect("the README's subsection");
    let (_, listing) = section.split_once("```text\n").expect("the listing");
    let (listing, _) = listing.split_once("```").expect("the listing's end");
    let listing: Value = serde_json::from_str(listing).expect("the listing is JSON");

    let daemon = Daemon::start().await;
    let mut server = server(&daemon, "ws-listing").await;
    let listed = result(
        &mut server,
        &request(1, "tools/list", json!({})).to_string(),
    );
    assert_eq!(listed, json!({"tools": listing}));
    assert_eq!(server.finish().0, 0);

    let member = |tool: usize, member: &str| {
        let described = &listed["tools"][tool]["inputSchema"]["properties"][member]["description"];
        described
            .as_str()
            .expect("a description")
            .replace("4,096", "4096")
    };
    let range = |(fewest, most): (usize, usize)| format!("{fewest} to {most} bytes");
    for (tool, name, bound) in [
        (0, "query", format!("at most {MAX_QUERY_BYTES} bytes")),
        (
            0,
            "sources",
            format!("1 to {MAX_LIST_ENTRIES} distinct source names"),
        ),
        (0, "sources", range(WORD_BYTES)),
        (0, "limit", format!(", {} to {}.", LIMIT.0, LIMIT.1)),
        (1, "key", range(KEY_BYTES)),
        (1, "revision", format!(", 0 to {MAX_REVISION}.")),
    ] {
        let described = member(tool, name);
        assert!(described.contains(&bound), "{name}: {bound}: {described}");
    }
}

/// A name that is not one of the two is a protocol error that repeats nothing of the call, and the log's one `answered`
/// line is the launch's, so the name reached no decoder. A dispatcher that hands the name on as the operation answers
/// `find` and `bind`.
#[tokio::test]
async fn a_call_of_any_other_name_reaches_no_decoder() {
    let daemon = Daemon::start().await;
    let server = server(&daemon, "ws-names").await;
    let names = [
        "find",
        "read",
        "bind",
        "seed",
        "put",
        "memory_bind",
        "memory_write",
        "Memory_find",
        "memory_find ",
        "",
    ];
    let arguments = json!({"query": "term", "sources": ["memory"], "limit": 8}).to_string();
    let calls: Vec<String> = (0..)
        .zip(names)
        .map(|(id, name)| call(id, name, &arguments))
        .collect();
    let (replies, log) = session(server, &calls);
    assert_eq!(replies.len(), names.len());
    for (id, reply) in replies.iter().enumerate() {
        let reply: Value = serde_json::from_str(reply).expect("a reply");
        let error = json!({"code": -32602, "message": "Unknown tool"});
        assert_eq!(reply, json!({"jsonrpc": "2.0", "id": id, "error": error}));
    }
    assert_eq!(outcomes(&log), ["bound"], "{log}");
}

/// ID6: a call that names an authority, or any member its tool does not define, is refused with `malformed_request` as
/// an error of the result, and so is one that writes a number with a fraction or gives a member twice. The log names the
/// rule that each broke, so none is refused for another's reason: a list of `candidates` in a Find by the mode itself,
/// also one whose entry the decoder would refuse. The Find beside it answers byte for byte as it does beside a good
/// call. The other workspace holds a memory of the query's word, and the deadline and the request id would show in an
/// answer. A type that passes over unknown members, a merge in which the caller's member wins, and a mode that parses
/// the arguments and writes them anew each serve one of these calls.
#[tokio::test]
async fn a_call_that_names_an_authority_is_refused_and_moves_no_answer_beside_it() {
    let daemon = Daemon::start().await;
    place_marker(&daemon);
    let kept = seeded(&daemon, &put("ws-mine", "mine", "a lantern of mine")).await;
    seeded(&daemon, &put("ws-theirs", "theirs", "a lantern of theirs")).await;
    let find = r#""query":"lantern","sources":["memory"],"limit":8"#;
    let read = format!(
        r#""source":"memory","key":{},"revision":1"#,
        kept["object_id"]
    );
    let (repeated, unknown, unserved) = ("repeated_member", "unknown_member", "not_served");
    let mut refused: Vec<(&str, String, &str)> = Vec::new();
    // Each member, and the rule that it breaks in a Find and in a Read.
    #[rustfmt::skip]
    let authorities = [
        (r#""handle":"h""#, repeated, repeated),
        (r#""h\u0061ndle":"h""#, repeated, repeated),
        (r#""workspace":"ws-theirs""#, unknown, unknown),
        (r#""principal":"p-2""#, unknown, unknown),
        (r#""host_session":"s-2""#, unknown, unknown),
        (r#""directory":"/""#, unknown, unknown),
        (r#""harness":"other""#, unknown, unknown),
        (r#""versions":[1]"#, unknown, unknown),
        (r#""request_id":"mine""#, repeated, repeated),
        (r#""deadline_ms":1"#, repeated, repeated),
        (r#""candidates":[]"#, unserved, unknown),
        (r#""candidates":[1]"#, unserved, unknown),
        (r#""candidates":null"#, "wrong_type", unknown),
        (r#""candidates":[{"source":"memory","key":"k","revision":1,"fields":["lantern"]}]"#, unserved, unknown),
        (r#""undefined":true"#, unknown, unknown),
    ];
    for (member, in_find, in_read) in authorities {
        refused.push(("memory_find", format!("{{{find},{member}}}"), in_find));
        refused.push(("memory_find", format!("{{{member},{find}}}"), in_find));
        refused.push(("memory_read", format!("{{{read},{member}}}"), in_read));
    }
    for (from, to, rule) in [
        (r#""limit":8"#, r#""limit":8.0"#, "wrong_type"),
        (r#""limit":8"#, r#""limit":8e0"#, "wrong_type"),
        (r#""limit":8"#, r#""limit":"8""#, "wrong_type"),
        (r#""limit":8"#, r#""limit":8,"limit":8"#, repeated),
        (r#""limit":8"#, r#""limit":0"#, "out_of_range"),
        (r#""limit":8"#, r#""limit":33"#, "out_of_range"),
        (r#","limit":8"#, "", "missing_member"),
        (
            r#""query":"lantern""#,
            r#""query":"x","query":"lantern""#,
            repeated,
        ),
    ] {
        let arguments = find.replace(from, to);
        assert_ne!(arguments, find);
        refused.push(("memory_find", format!("{{{arguments}}}"), rule));
    }
    for (to, rule) in [
        (r#""revision":1.0"#, "wrong_type"),
        (r#""revision":1,"revision":1"#, repeated),
        (r#""revision":9007199254740992"#, "out_of_range"),
    ] {
        let arguments = read.replace(r#""revision":1"#, to);
        refused.push(("memory_read", format!("{{{arguments}}}"), rule));
    }
    refused.push(("memory_find", "{}".to_owned(), "missing_member"));
    refused.push(("memory_find", "{ \t}".to_owned(), "missing_member"));

    // One call at a time, so that none waits behind the others past its deadline.
    let mut mixed = server(&daemon, "ws-mine").await;
    let mut good = Process::start(daemon.fixture.root(), &["--tools", &launch("ws-mine")]);
    let find = format!("{{{find}}}");
    let line = |server: &mut Process, line: String| {
        server.send(line.as_bytes());
        server.answer_line()
    };
    for (id, (tool, arguments, _)) in (0..).step_by(2).zip(&refused) {
        let reply = line(&mut mixed, call(id, tool, arguments));
        let served = line(&mut good, call(id, "memory_find", &find));
        let reply: Value = serde_json::from_str(&reply).expect("a reply");
        let answer = &reply["result"]["structuredContent"];
        assert_eq!(
            answer["refusal"], "malformed_request",
            "{arguments}: {reply}"
        );
        assert_eq!(reply["result"]["isError"], true, "{arguments}: {reply}");
        assert_ne!(answer["request_id"], "mine", "{arguments}");
        let served: Value = serde_json::from_str(&served).expect("a reply");
        let results = &served["result"]["structuredContent"]["results"];
        assert_eq!(results.as_array().expect("results").len(), 1, "{served}");
        assert_eq!(results[0]["key"], kept["object_id"]);
        let [beside, without] =
            [&mut mixed, &mut good].map(|server| line(server, call(id + 1, "memory_find", &find)));
        assert_eq!(beside, without, "the Find beside {arguments}");
    }
    let (_, _, log) = mixed.finish();
    let faults: Vec<Value> = notes(&log)
        .iter()
        .filter(|note| note["outcome"] == "malformed_request")
        .map(|note| note["fault"]["what"].clone())
        .collect();
    let expected: Vec<&str> = refused.iter().map(|(_, _, rule)| *rule).collect();
    assert_eq!(faults, expected);
}

/// The input a client sends at its start.
fn handshake() -> Vec<u8> {
    let offer = json!({"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "c", "version": "1"}});
    let lines = [
        request(1, "initialize", offer),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        request(2, "tools/list", json!({})),
    ];
    lines.map(|line| format!("{line}\n")).concat().into_bytes()
}

/// A launch that does not bind writes nothing on standard output, also where an `initialize` waits in its input, ends
/// with status 3, also while its input stays open as a harness leaves it, and names the refusal's word in its log and
/// no value of the launch: a text that breaks Bind's shape in any way, a version the build does not serve, a directory
/// that does not resolve and a data root with no daemon. A server that stayed up behind the refusal, or that answered
/// ahead of its Bind, fails, and so does one that took the refusal for a usage error. `portable_gateway_ended.rs` has
/// the refusal `daemon_busy`.
#[tokio::test]
async fn a_launch_that_does_not_bind_answers_nothing_and_ends_with_status_3() {
    let daemon = Daemon::start().await;
    let good = bind("launch", "ws-zebrine")["bind"].take();
    let with = |member: &str, value: Value| {
        let mut bind = good.clone();
        bind[member] = value;
        bind
    };
    let mut without = good.clone();
    without
        .as_object_mut()
        .expect("an object")
        .remove("principal");
    let mut directory = with("directory", json!("/zebrine/absent"));
    directory["existing_project"] = json!(true);
    let malformed = [
        "zebrine".to_owned(),
        String::new(),
        "[]".to_owned(),
        "{}".to_owned(),
        json!({"bind": good}).to_string(),
        without.to_string(),
        with("handle", json!("zebrine")).to_string(),
        format!("{good}}}"),
        format!(r#"{good},"find":{{}}"#),
        format!("{good}\n"),
    ];
    let mut launches: Vec<(String, &str)> = malformed
        .into_iter()
        .map(|bind| (bind, "malformed_request"))
        .collect();
    launches.push((
        with("versions", json!([2])).to_string(),
        "unsupported_version",
    ));
    launches.push((directory.to_string(), "directory_unresolved"));
    let elsewhere = super::process::private_dir();
    let refused = |root: &Path, bind: &str, word: &str| {
        let output = run(root, &["--tools", bind], &handshake());
        let log = String::from_utf8(output.stderr).expect("UTF-8 log");
        assert_eq!(output.status.code(), Some(3), "{bind}: {log}");
        assert_eq!(String::from_utf8_lossy(&output.stdout), "", "{bind}");
        assert!(!log.contains("zebrine"), "{bind}: {log}");
        let notes = notes(&log);
        assert_eq!(notes.len(), 1, "{bind}: {log}");
        assert_eq!(notes[0]["outcome"], word, "{bind}: {log}");
        notes[0].clone()
    };
    for (bind, word) in &launches {
        let note = refused(daemon.fixture.root(), bind, word);
        let versions = (*word == "unsupported_version").then(|| json!([1]));
        assert_eq!(note.get("versions"), versions.as_ref(), "{note}");
    }
    let note = refused(elsewhere.path(), &good.to_string(), "daemon_unreachable");
    assert_eq!(note["cause"], "discovery_failed", "{note}");
    let mut open = Process::start(daemon.fixture.root(), &["--tools", "{}"]);
    let status = open.wait_for_exit("the server waited for its input behind the refusal");
    assert_eq!(status.code(), Some(3));
}

/// The launch whose workspace is unmapped while anything stands at the reserved path is refused as every other, through
/// the library, since nothing can stand at that path where `/proc` is the kernel's.
#[tokio::test]
async fn a_launch_beside_the_reserved_path_does_not_bind() {
    let daemon = Daemon::start().await;
    let config = daemon.config().with_reserved_probe(daemon.scratch.path());
    let launch = ToolLaunch {
        bind: launch("ws-reserved"),
        deadline_ms: 5000,
    };
    let arrivals = [arrived(&request(1, "ping", json!({})).to_string(), 0)];
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let mut gateway = Gateway::new(config);
    let served = serve_tools(&mut gateway, &launch, arrivals, &mut output, &mut log).await;
    assert_eq!(served.expect("the log and the output take writes"), None);
    assert!(output.is_empty());
    let log = String::from_utf8(log).expect("UTF-8 log");
    assert_eq!(outcomes(&log), ["reserved_path_present"], "{log}");
}

/// An option that the mode does not take, one without its value, twice, or with a value out of its range is a usage
/// error, status 2, that repeats no value of the launch.
#[test]
fn an_option_the_tool_mode_does_not_take_is_a_usage_error() {
    let root = tempfile::tempdir().expect("a data root");
    let bind = launch("ws-zebrine");
    let bind = bind.as_str();
    for args in [
        &["--tools"][..],
        &["--tools", "--help"],
        &["--tools", "-h"],
        &["--tools", bind, "zebrine"],
        &["--tools", bind, "--zebrine", "1"],
        &["--tools", bind, "--tools", bind],
        &["--tools", bind, "--seed", bind],
        &["--tools", bind, "--deadline-ms"],
        &["--tools", bind, "--deadline-ms", "0"],
        &["--tools", bind, "--deadline-ms", "5001"],
        &["--tools", bind, "--deadline-ms", "zebrine"],
        &["--tools", bind, "--deadline-ms", "1", "--deadline-ms", "1"],
        &["--tools", bind, "--scan-bound"],
        &["--tools", bind, "--scan-bound", "0"],
        &["--deadline-ms", "1"],
        &["--scan-bound", "1", "--tools", bind],
    ] {
        let output = run(root.path(), args, b"");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert!(!stderr.contains("zebrine"), "{args:?}: {stderr}");
        let usage = "gateway --tools <bind> [--deadline-ms <ms>] [--scan-bound <rows>]";
        assert!(stderr.lines().any(|line| line.trim() == usage), "{stderr}");
    }
}

/// `line` as it arrived `ago_ms` milliseconds ago.
fn arrived(line: &str, ago_ms: u64) -> std::io::Result<Arrival> {
    let at = Instant::now().checked_sub(Duration::from_millis(ago_ms));
    Ok(Arrival {
        line: Some(line.as_bytes().to_vec()),
        at: at.expect("an instant ahead of now"),
    })
}

/// The deadline of every call is the launch's, and a call that waited past it and the client's grace is shed as a
/// plain gateway's line is: of two Finds that each waited a second, the one under a deadline of 100 ms answers
/// `unavailable` and the one under 5,000 ms is served.
#[tokio::test]
async fn a_call_that_waited_past_the_launchs_deadline_is_shed() {
    let daemon = Daemon::start().await;
    for (deadline_ms, outcome) in [(100, "unavailable"), (5000, "complete")] {
        let launch = ToolLaunch {
            bind: launch("ws-shed"),
            deadline_ms,
        };
        let arrivals = [arrived(&find_call(1, "term"), 1000)];
        let (mut output, mut log) = (Vec::new(), Vec::new());
        let mut gateway = daemon.gateway();
        let served = serve_tools(&mut gateway, &launch, arrivals, &mut output, &mut log).await;
        gateway.close().await;
        assert_eq!(served.expect("a served session"), Some(Served::Ended));
        let reply: Value = serde_json::from_slice(&output).expect("one reply");
        let sources = &reply["result"]["structuredContent"]["sources"];
        assert_eq!(sources[0]["outcome"], outcome, "{deadline_ms}: {reply}");
        let log = String::from_utf8(log).expect("UTF-8 log");
        assert_eq!(outcomes(&log), ["bound", outcome], "{log}");
        let answered = &notes(&log)[1];
        let micros = |member: &str| answered[member].as_u64().expect("a count");
        assert!(micros("wait_us") >= 1_000_000, "{log}");
        // The shed call reaches no daemon, so its work alone is held to less than its wait.
        let worked = outcome == "complete" || micros("duration_us") < 1_000_000;
        assert!(worked, "{log}");
    }
}

/// An output whose every write fails.
struct Failing;

impl std::io::Write for Failing {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("the output is gone"))
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// A failed read of the input ends the serving with its error behind the calls ahead of it, and no `input_ended` line
/// says otherwise; a failed write of a reply ends it with that error, and the log holds no `answered` line of a call
/// whose reply left no reader anything. A loop that took the failed read for the input's end would exit 0.
#[tokio::test]
async fn a_failed_read_or_write_ends_the_serving_with_its_error() {
    let daemon = Daemon::start().await;
    let launch = ToolLaunch {
        bind: launch("ws-failing"),
        deadline_ms: 5000,
    };
    let arrivals = || {
        let gone = Err(std::io::Error::other("the input is gone"));
        [arrived(&find_call(1, "term"), 0), gone]
    };
    for (written, error, words) in [
        (true, "the input is gone", &["bound", "complete"][..]),
        (false, "the output is gone", &["bound"]),
    ] {
        let (mut replies, mut log) = (Vec::new(), Vec::new());
        let output: &mut dyn std::io::Write = if written { &mut replies } else { &mut Failing };
        let mut gateway = daemon.gateway();
        let served = serve_tools(&mut gateway, &launch, arrivals(), output, &mut log).await;
        gateway.close().await;
        assert_eq!(served.expect_err("a failure").to_string(), error);
        assert_eq!(replies.is_empty(), !written);
        let log = String::from_utf8(log).expect("UTF-8 log");
        assert_eq!(outcomes(&log), words, "{log}");
        assert_eq!(notes(&log).len(), words.len(), "{log}");
    }
}

/// Each arm of the protocol on one server, by the line it gets and the reply it gives, `None` for no reply. The first
/// two lines stand ahead of `initialize`: a client that asks `server/discover` first falls back at the error, and a
/// `ping` is answered at once. A notification gets no reply whatever its method, and a call sent as one is not worked,
/// as the log shows, which also names the revision offered beside the one served.
#[tokio::test]
async fn each_message_gets_the_reply_of_its_arm() {
    let daemon = Daemon::start().await;
    let server = server(&daemon, "ws-arms").await;
    let error = |id: Option<Value>, code: i32, message: &str| {
        let mut reply = json!({"jsonrpc": "2.0", "error": {"code": code, "message": message}});
        if let Some(id) = id {
            reply["id"] = id;
        }
        Some(reply)
    };
    let served =
        |id: Value, result: Value| Some(json!({"jsonrpc": "2.0", "id": id, "result": result}));
    let initialized = json!({"protocolVersion": "2025-11-25", "capabilities": {"tools": {}},
        "serverInfo": {"name": "eidnara", "version": "0.1.0"}});
    let offer = |id: u64, revision: &str| {
        request(
            id,
            "initialize",
            json!({"protocolVersion": revision, "capabilities": {},
            "clientInfo": {"name": "c", "version": "1"}}),
        )
        .to_string()
    };
    let refusal = json!({"request_id": "call-1", "refusal": "malformed_request"});
    let without_arguments = json!({
        "content": [
            {"type": "text", "text": r#"{"request_id":"call-1","refusal":"malformed_request"}"#},
            {"type": "text", "text": sentence("malformed_request")},
        ],
        "structuredContent": refusal,
        "isError": true,
    });
    let (parse, invalid) = ((-32700, "Parse error"), (-32600, "Invalid request"));
    let unreadable = |(code, message): (i32, &str)| error(None, code, message);
    let params = |id: u64| error(Some(json!(id)), -32602, "Invalid params");
    // A `ping` that is JSON to its end, so the line bound alone refuses it.
    let mut over = br#"{"jsonrpc":"2.0","id":30,"method":"ping","params":{"pad":""#.to_vec();
    over.resize(MAX_LINE_BYTES - 3, b'p');
    over.extend_from_slice(br#""}}"#);
    let over = String::from_utf8(over).expect("ASCII");
    let (longest, too_long) = ("9".repeat(32), "9".repeat(33));
    #[rustfmt::skip]
    let arms = [
        (request(1, "server/discover", json!({})).to_string(), error(Some(json!(1)), -32601, "Method not found")),
        (request("p-1", "ping", json!({})).to_string(), served(json!("p-1"), json!({}))),
        (offer(2, "2025-11-25"), served(json!(2), initialized.clone())),
        (offer(3, "2026-07-28"), served(json!(3), initialized.clone())),
        (offer(4, &longest), served(json!(4), initialized.clone())),
        (r#"{"jsonrpc":"2.0","id":21,"method":"initialize","params":["2025-11-25"]}"#.to_owned(), served(json!(21), initialized.clone())),
        (offer(19, &too_long), served(json!(19), initialized.clone())),
        (r#"{"jsonrpc":"2.0","id":5,"method":"initialize"}"#.to_owned(), served(json!(5), initialized)),
        (r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#.to_owned(), None),
        (r#"{"jsonrpc":"2.0","method":"unknown/notification"}"#.to_owned(), None),
        (find_call(0, "term").replace(r#""id":0,"#, ""), None),
        (r#"{"jsonrpc":"2.0","id":-6,"method":"ping"}"#.to_owned(), served(json!(-6), json!({}))),
        (request(7, "resources/list", json!({})).to_string(), error(Some(json!(7)), -32601, "Method not found")),
        ("not json".to_owned(), unreadable(parse)),
        (String::new(), unreadable(parse)),
        (over, unreadable(parse)),
        (r#"{"id":8,"method":"ping"}"#.to_owned(), error(Some(json!(8)), -32600, "Invalid request")),
        (r#"{"jsonrpc":"1.0","id":9,"method":"ping"}"#.to_owned(), error(Some(json!(9)), -32600, "Invalid request")),
        (r#"{"jsonrpc":"2.0","id":null,"method":"ping"}"#.to_owned(), unreadable(invalid)),
        (r#"{"jsonrpc":"2.0","id":{},"method":"ping"}"#.to_owned(), unreadable(invalid)),
        (r#"{"jsonrpc":"2.0","id":{"$serde_json::private::RawValue":"7"},"method":"ping"}"#.to_owned(), unreadable(invalid)),
        (r#"{"jsonrpc":"2.0","id":true,"method":"ping"}"#.to_owned(), unreadable(invalid)),
        (r#"{"jsonrpc":"2.0","id":10,"result":{}}"#.to_owned(), unreadable(invalid)),
        (format!("[{}]", request(11, "ping", json!({}))), unreadable(invalid)),
        (r#"["2.0",12,"ping",null]"#.to_owned(), unreadable(invalid)),
        (r#"{"jsonrpc":"2.0","id":13,"method":"tools/call"}"#.to_owned(), params(13)),
        (request(14, "tools/call", json!(["memory_find", {}])).to_string(), params(14)),
        (request(15, "tools/call", json!({"arguments": {}})).to_string(), params(15)),
        (call(16, "memory_find", "[]"), params(16)),
        (call(17, "memory_find", r#""{}""#), params(17)),
        (request(20, "tools/call", json!({"name": "memory_find"})).to_string(), served(json!(20), without_arguments)),
        (r#"{"jsonrpc":"2.0","id":18,"method":"ping","params":{}}"#.to_owned(), served(json!(18), json!({}))),
    ];
    let lines: Vec<String> = arms.iter().map(|(line, _)| line.clone()).collect();
    let (replies, log) = session(server, &lines);
    let replies: Vec<Value> = replies
        .iter()
        .map(|reply| serde_json::from_str(reply).expect("a reply"))
        .collect();
    let expected: Vec<Value> = arms.into_iter().filter_map(|(_, reply)| reply).collect();
    assert_eq!(replies, expected);
    assert_eq!(outcomes(&log), ["bound", "malformed_request"], "{log}");
    let revisions: Vec<Value> = notes(&log)
        .into_iter()
        .filter(|note| note["event"] == "initialize")
        .collect();
    let named =
        |offered: Value| json!({"event": "initialize", "offered": offered, "served": "2025-11-25"});
    let offered = [
        json!("2025-11-25"),
        json!("2026-07-28"),
        json!(longest),
        Value::Null,
        Value::Null,
        Value::Null,
    ];
    assert_eq!(revisions, offered.map(named));
}

/// Whether `text` holds a run of exactly 64 hexadecimal digits, the form of a handle.
fn holds_a_handle(text: &str) -> bool {
    text.split(|letter: char| !letter.is_ascii_hexdigit())
        .any(|run| run.len() == 64)
}

/// I5: neither the log nor a result, but for an answer's own `content`, holds a handle, the daemon's key, a query, a
/// memory's text, the workspace or the principal, over a session with a Find, a Read, a refused call, a call of another
/// tool and an unread line. The key of the memory stands in a result, as the answer has it, and in no line of the log.
/// The launch's line names the build's version and capabilities. The control is a plain gateway, whose Bind answer
/// holds a handle in the form looked for.
#[tokio::test]
async fn no_log_line_and_no_result_holds_a_handle_a_query_or_a_name() {
    let daemon = Daemon::start().await;
    place_marker(&daemon);
    let (workspace, summary) = ("ws-quiet-pier", "the ferry waits behind the breakwater");
    let kept = seeded(&daemon, &put(workspace, "ferry", summary)).await;
    let mut plain = started(&daemon, &[]).await;
    let bound = plain.exchange(&bind("b-1", workspace));
    assert!(holds_a_handle(&bound.to_string()), "{bound}");
    assert_eq!(plain.finish().0, 0);

    let query = "ferry breakwater";
    let lines = [
        request(1, "initialize", json!({"protocolVersion": "2025-11-25"})).to_string(),
        find_call(2, query),
        read_call(3, &kept["object_id"], 1),
        call(
            4,
            "memory_find",
            &json!({"query": query, "handle": query}).to_string(),
        ),
        call(5, query, &json!({"query": query}).to_string()),
        format!("{{{query}"),
    ];
    let (replies, log) = session(server(&daemon, workspace).await, &lines);
    let mut shown = String::new();
    for reply in &replies {
        let mut reply: Value = serde_json::from_str(reply).expect("a reply");
        let answer = &mut reply["result"]["structuredContent"];
        if answer["outcome"] == "content" {
            assert_eq!(answer["content"]["summary"], summary);
            answer.as_object_mut().expect("an answer").remove("content");
            // The first text block is the same answer, which `each_answer_word_...` holds.
            reply["result"]["content"][0].take();
        }
        shown.push_str(&reply.to_string());
    }
    let key = kept["object_id"].as_str().expect("a key");
    assert!(shown.contains(key));
    let keys = key_forms(&daemon);
    let secrets = keys.iter().map(String::as_str);
    let secrets = secrets.chain([
        query,
        "ferry",
        "breakwater",
        summary,
        workspace,
        "p-1",
        "s-1",
    ]);
    for (position, secret) in secrets.enumerate() {
        // The message names the value by its position alone: the value may be the daemon key.
        assert!(
            !log.contains(secret),
            "the log holds {position} of the list"
        );
        assert!(
            !shown.contains(secret),
            "a result holds {position} of the list"
        );
    }
    assert!(!holds_a_handle(&log) && !holds_a_handle(&shown));
    assert!(!log.contains(key), "{log}");
    let launched = &notes(&log)[0];
    assert_eq!(launched["request_id"], "launch");
    assert_eq!(launched["version"], 1);
    let capabilities = json!([{"source": "memory", "operations": ["find", "read"]}]);
    assert_eq!(launched["capabilities"], capabilities, "{log}");
}

/// ID6: the binding is the launch's alone. The same Find answers the same line from another working directory, with a
/// harness's project variable set and under another client's name.
#[tokio::test]
async fn the_working_directory_the_environment_and_the_client_move_no_answer() {
    let daemon = Daemon::start().await;
    place_marker(&daemon);
    seeded(&daemon, &put("ws-still", "one", "a lantern stands")).await;
    let lines = |client: &str| {
        let offer = json!({"protocolVersion": "2025-11-25", "capabilities": {},
            "clientInfo": {"name": client, "version": "1"}});
        [
            request(1, "initialize", offer).to_string(),
            find_call(2, "lantern"),
        ]
    };
    let (first, _) = session(server(&daemon, "ws-still").await, &lines("one"));
    assert!(first[1].contains(r#"\"complete\""#) && first[1].contains(r#"\"key\""#));
    let elsewhere = tempfile::tempdir().expect("a directory");
    std::fs::create_dir(elsewhere.path().join(".git")).expect("a project");
    daemon.await_live_connections(1).await;
    let mut command = gateway_command(daemon.fixture.root(), &["--tools", &launch("ws-still")]);
    command
        .current_dir(elsewhere.path())
        .env("CLAUDE_PROJECT_DIR", elsewhere.path());
    let (second, _) = session(Process::spawn(command), &lines("another"));
    assert_eq!(first, second);
}

/// The third column of `word`'s row in the contract's table "The caller's action for each word".
fn action(word: &str) -> &'static str {
    let (_, table) = CONTRACT
        .split_once("\n## The caller's action for each word\n")
        .expect("the contract's table");
    let row = table
        .lines()
        .find(|line| line.starts_with(&format!("| `{word}` |")))
        .expect("the word's row");
    row.trim_end_matches(" |")
        .split(" | ")
        .nth(2)
        .expect("the third column")
}

/// The sentence of `word`: its row whole, with the two sentences of `complete` joined to one; of `denied` and
/// `unavailable` the row less what a host does, written by hand here and held to the row's words.
fn sentence(word: &str) -> String {
    let row = action(word);
    match word {
        "complete" => {
            let (first, second) = row.split_once(". Each ").expect("two sentences");
            format!("{first}; each {second}")
        }
        "denied" => {
            let kept = "Do not resend; the binding does not allow the request.";
            assert!(
                row.starts_with(&format!("{kept} Bind this gateway first")),
                "{row}"
            );
            kept.to_owned()
        }
        "unavailable" => {
            let (kept, host) = row
                .split_once(" After the gateway's output ends, ")
                .expect("the host's act");
            assert!(
                host.starts_with("start a new gateway and bind again"),
                "{row}"
            );
            let without = kept.replace(" or on a new gateway,", ",");
            assert_ne!(kept, without);
            without
        }
        _ => row.to_owned(),
    }
}

/// Each answer word: the result's `structuredContent` is the JSON of its first text block and, but for the request
/// id, the answer of a plain gateway to the same request; the second block is the word's sentence; and `isError` stands
/// for `malformed_request` alone. The word of a Find is its `memory` report's, also where another source's report stands
/// first, and `denied` where it asks no `memory`. The last pair of calls stands behind the daemon's end: the server
/// stays up until its next call, answers that one `unavailable` and ends with status 1.
#[tokio::test]
async fn each_answer_word_carries_the_plain_gateways_answer_and_its_sentence() {
    let mut daemon = Daemon::start().await;
    place_marker(&daemon);
    let workspace = "ws-words";
    let kept = seeded(&daemon, &put(workspace, "one", "a lantern stands")).await;
    seeded(&daemon, &put(workspace, "two", "a lantern hangs")).await;
    let single = seeded(&daemon, &put(workspace, "three", "a harbor opens")).await;
    let correct = json!({"workspace": workspace, "write": {"correct": {"predecessor": kept,
        "memory": text("a lantern stands lit")}}});
    let head = seeded(&daemon, &correct.to_string()).await;
    assert_eq!(head["revision"], 2);

    let bound = ["--scan-bound", "1"];
    let mut plain = started(&daemon, &bound).await;
    let handle = handle_of(&plain.exchange(&bind("b-1", workspace)), "b-1");
    let mut server = Process::start(
        daemon.fixture.root(),
        &["--tools", &launch(workspace), "--scan-bound", "1"],
    );
    let of = |mut asked: Value, sources: Value| {
        asked["find"]["sources"] = sources;
        asked
    };
    let key = |written: &Value| written["object_id"].as_str().expect("a key").to_owned();
    let mut other = read("r", &handle, "k", 1);
    other["read"]["source"] = json!("other");
    let asks = [
        ("complete", find("r", &handle, "harbor")),
        (
            "complete",
            of(find("r", &handle, "harbor"), json!(["other", "memory"])),
        ),
        ("partial", find("r", &handle, "lantern")),
        ("denied", of(find("r", &handle, "harbor"), json!(["other"]))),
        (
            "malformed_request",
            of(find("r", &handle, "harbor"), json!([])),
        ),
        ("content", read("r", &handle, &key(&single), 1)),
        ("changed", read("r", &handle, &key(&kept), 1)),
        ("missing", read("r", &handle, "k", 1)),
        ("denied", other),
        ("unavailable", read("r", &handle, "k", 1)),
    ];
    for (word, asked) in asks {
        if word == "unavailable" {
            daemon.fixture.kill();
            let pinged = result(&mut server, &request(0, "ping", json!({})).to_string());
            assert_eq!(pinged, json!({}), "an idle server ended with its daemon");
        }
        let mut plainly = plain.exchange(&asked);
        let (operation, mut arguments) = asked
            .as_object()
            .expect("a request")
            .iter()
            .next()
            .map(|(operation, body)| (operation.clone(), body.clone()))
            .expect("an operation");
        for own in ["request_id", "handle", "deadline_ms"] {
            arguments.as_object_mut().expect("a body").remove(own);
        }
        let called = call(1, &format!("memory_{operation}"), &arguments.to_string());
        let result = result(&mut server, &called);
        let mut answer = result["structuredContent"].clone();
        let blocks = result["content"].as_array().expect("the blocks");
        assert_eq!(blocks.len(), 2, "{result}");
        assert!(
            blocks.iter().all(|block| block["type"] == "text"),
            "{result}"
        );
        let first: Value = serde_json::from_str(blocks[0]["text"].as_str().expect("a text"))
            .expect("the first block is JSON");
        assert_eq!(first, answer, "{word}");
        assert_eq!(blocks[1]["text"], sentence(word), "{word}");
        let is_error = (word == "malformed_request").then_some(&Value::Bool(true));
        assert_eq!(result.get("isError"), is_error, "{word}: {result}");
        for answer in [&mut answer, &mut plainly] {
            let id = answer
                .as_object_mut()
                .expect("an answer")
                .remove("request_id");
            assert!(id.is_some_and(|id| id.is_string()), "{word}: {answer}");
        }
        assert_eq!(answer, plainly, "{word}");
        assert!(plainly.to_string().contains(word), "{word}: {plainly}");
    }
    let status = server.wait_for_exit("the server waited for input behind the loss");
    assert_eq!(status.code(), Some(1));
    let (_, left, log) = server.finish();
    assert!(left.is_empty(), "{left:?}");
    assert_eq!(notes(&log).last().expect("a line")["event"], "daemon_lost");
    assert_eq!(plain.finish().0, 1);
}

/// Two calls that stand in the input together are answered one at a time in their order, each under its own id, and
/// the log holds the second one's wait. The first carries the protocol's own `_meta`, which is no argument.
#[tokio::test]
async fn two_calls_sent_together_are_answered_in_order_under_their_ids() {
    let daemon = Daemon::start().await;
    place_marker(&daemon);
    let kept = seeded(&daemon, &put("ws-two", "one", "a lantern stands")).await;
    let mut server = server(&daemon, "ws-two").await;
    let meta = r#""params":{"_meta":{"progressToken":1},"#;
    let first = find_call(7, "lantern").replace(r#""params":{"#, meta);
    let pair = format!("{first}\n{}", read_call(3, &kept["object_id"], 1));
    server.send(pair.as_bytes());
    let (first, second) = (server.answer(), server.answer());
    assert_eq!((&first["id"], &second["id"]), (&json!(7), &json!(3)));
    let found = &first["result"]["structuredContent"]["results"][0]["key"];
    assert_eq!(found, &kept["object_id"], "{first}");
    let read = &second["result"]["structuredContent"]["outcome"];
    assert_eq!(read, "content", "{second}");
    let (status, left, log) = server.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));
    let waited = notes(&log)[2]["wait_us"].as_u64().expect("a wait");
    assert!(waited > 0, "{log}");
}
