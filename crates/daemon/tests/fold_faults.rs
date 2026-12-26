//! One fold of the History Summarizer with what it depends on faulted: a model child that is ended,
//! stalled, answers late, twice or cut short, the daemon ended and started again on the same data
//! root, and a store write refused between two steps of a firing. Each test starts the direct-host
//! fixture's daemon process on a data root of its own with a model child of its own
//! (`EIDNARA_FIXTURE_SUMMARIZER_COMMAND`), drives a Pi session through `transform` passes and holds
//! every answer to the bound of D78 in `docs/DECISIONS.md`: "a message that the model had before is
//! in the request behind it, or under a summary".
//!
//! The daemon runs on the real clock, so a failed run rests for its sixty seconds here as well.
#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use host_runtime::{
    CallError, Client, ClientRoute, RequestOptions, RouteTarget, SendOutcome, TargetKind,
};
use serde_json::{Value, json};
use support::direct_host::{FixtureProcess, Launch, identity, request_json, wait_for_store};

/// The model child. It reads the fixture's `{"system", "prompt", "max_output_tokens"}` on its
/// standard input and answers by the first line of `$FOLD_FAULTS_CHILD_DIR/mode`:
/// `good` one segment over the presented ordinals; `twice` that document two times; `cut` its
/// first half; `garbage` a text that is no document; `empty` nothing; `fail` half a document and
/// exit status 1; `die` SIGKILL to itself; `stall` no answer; `late N` the document behind N
/// seconds; `hold` the document once `$FOLD_FAULTS_CHILD_DIR/release` stands. A child that waits ends by itself with exit
/// status 1 once its directory is gone, and behind `$FOLD_FAULTS_CHILD_SECONDS`, or 20 minutes: a daemon that is killed
/// ends no child, and neither does a test that is. Each call is one line of
/// `$FOLD_FAULTS_CHILD_DIR/calls`: its number, the mode, the first and last presented ordinal and the
/// bytes of the prompt.
const MODEL_CHILD: &str = r#"#!/bin/bash
dir="$FOLD_FAULTS_CHILD_DIR"
request=$(cat)
read -r mode argument < "$dir/mode" 2>/dev/null || mode=good
prompt=$(jq -r .prompt <<<"$request")
presented=$(awk '/<new_messages>/{inside=1;next} /<\/new_messages>/{exit} inside' <<<"$prompt" | grep -oE '^\[[0-9]+(-[0-9]+)?\] [UA]:' | grep -oE '[0-9]+(-[0-9]+)?')
first=$(head -1 <<<"$presented" | cut -d- -f1)
last=$(tail -1 <<<"$presented" | grep -oE '[0-9]+$')
(
  flock 9
  number=$(( $(wc -l < "$dir/calls" 2>/dev/null || echo 0) + 1 ))
  echo "$number $mode $first $last ${#prompt} $(date +%s) $$" >> "$dir/calls"
) 9> "$dir/calls.lock"
middle=$(( (first + last) / 2 ))
turns=$(awk '/<new_messages>/{inside=1;next} /<\/new_messages>/{exit} inside' <<<"$prompt" | grep -oE 'Turn [0-9]+:' | grep -oE '[0-9]+' | tr '\n' ' ')
segment() {
  printf '<history_segment start="%s" end="%s" title="messages %s to %s" episode_type="feature" importance="50"><p1>Messages %s to %s, turns=[%s]</p1><p2>Messages %s to %s, turns=[%s]</p2><p3>turns=[%s]</p3><p4 /></history_segment>' "$1" "$2" "$1" "$2" "$1" "$2" "$turns" "$1" "$2" "$turns" "$turns"
}
segments() {
  printf '<output><history_segments>'
  for range in "$@"; do segment "${range%%:*}" "${range##*:}"; done
  printf '</history_segments>'
}
meta() {
  printf '<meta><unprocessed_from>%s</unprocessed_from></meta></output>' "$1"
}
waits_for() {
  while [ ! -e "$dir/$1" ]; do
    { [ -d "$dir" ] && (( SECONDS < ${FOLD_FAULTS_CHILD_SECONDS:-1200} )); } || exit 1
    sleep 0.05
  done
}
document="$(segments "$first:$last")$(meta $((last + 1)))"
case "$mode" in
  good) printf '%s' "$document" ;;
  twice) printf '%s%s' "$document" "$document" ;;
  cut) printf '%s' "${document:0:$(( ${#document} / 2 ))}" ;;
  garbage) printf 'I am sorry, I cannot help with that.' ;;
  empty) ;;
  fail) printf '%s' "${document:0:$(( ${#document} / 2 ))}"; exit 1 ;;
  die) kill -9 $$ ;;
  stall) waits_for ever ;;
  late) sleep "$argument"; printf '%s' "$document" ;;
  hold) waits_for release; printf '%s' "$document" ;;
  holdbad) waits_for release; printf 'I am sorry, I cannot help with that.' ;;
  beyond) printf '%s' "$(segments "$first:$((last + 6))")$(meta $((last + 7)))" ;;
  before) printf '%s' "$(segments "$((first > 3 ? first - 3 : 0)):$last")$(meta $((last + 1)))" ;;
  gap) printf '%s' "$(segments "$first:$((middle - 1))" "$((middle + 2)):$last")$(meta $((last + 1)))" ;;
  overlap) printf '%s' "$(segments "$first:$middle" "$middle:$last")$(meta $((last + 1)))" ;;
  reversed) printf '%s' "$(segments "$((middle + 1)):$last" "$first:$middle")$(meta $((last + 1)))" ;;
  short) printf '%s' "$(segments "$first:$middle")$(meta $((last + 1)))" ;;
  early) printf '%s' "$(segments "$first:$last")$(meta $((middle + 1)))" ;;
  past) printf '%s' "$(segments "$first:$last")$(meta 1000000)" ;;
  nothing) printf '%s' "$(segments)$(meta $((last + 1)))" ;;
  nometa) printf '<output><history_segments>%s</history_segments></output>' "$(segment "$first" "$last")" ;;
  inside) printf '%s' "$(segments "$((first + 4)):$last")$(meta $((last + 1)))" ;;
  backward) printf '%s' "$(segments "$last:$first")$(meta $((last + 1)))" ;;
  fenced) printf '```xml\n%s\n```\n' "$document" ;;
  preamble) printf 'Here is the summary of the messages:\n\n%s' "$document" ;;
  trailing) printf '%s\n\nLet me know if you need anything else.' "$document" ;;
  thinking) printf '<thinking>The messages cover handler updates.</thinking>\n%s' "$document" ;;
  huge) printf '<output><history_segments><history_segment start="%s" end="%s" title="t" episode_type="feature" importance="50"><p1>' "$first" "$last"; head -c "${argument:-8000000}" /dev/zero | tr '\0' 'a'; printf '</p1><p2>s</p2><p3>s</p3><p4 /></history_segment></history_segments>%s' "$(meta $((last + 1)))" ;;
  each) printf '<output><history_segments>'; for line in $presented; do segment "${line%%-*}" "${line##*-}"; done; printf '</history_segments>%s' "$(meta $((last + 1)))" ;;
  control) printf '%s' "$(segments "$first:$last" | tr 'M' '\001')$(meta $((last + 1)))" ;;
  *) printf '%s' "$document" ;;
esac
"#;

fn assistant(id: String, content: Value, stop_reason: &str, timestamp: u64) -> Value {
    json!({
        "id": id,
        "message": {
            "role": "assistant",
            "content": content,
            "api": "fixture",
            "provider": "fixture",
            "model": "deterministic",
            "usage": {
                "input": 1000, "output": 50, "cacheRead": 0, "cacheWrite": 0, "totalTokens": 1050,
                "cost": {"input": 0, "output": 0, "cacheRead": 0, "cacheWrite": 0, "total": 0}
            },
            "stopReason": stop_reason,
            "timestamp": timestamp,
        }
    })
}

/// The four rows of one turn of a Pi session: a prompt, a tool call, its result and an answer.
fn turn_rows(turn: usize) -> Vec<Value> {
    let stamp = 1_700_000_000_000_u64 + (turn as u64) * 1_000;
    let call = format!("call-{turn}");
    let path = format!("src/module/file_{turn}.rs");
    vec![
        json!({
            "id": format!("t{turn}-user"),
            "message": {
                "role": "user",
                "content": format!("Turn {turn}: update the handler in {path} and keep its interface."),
                "timestamp": stamp,
            }
        }),
        assistant(
            format!("t{turn}-call"),
            json!([
                {"type": "text", "text": format!("Reading {path} before the edit.")},
                {"type": "toolCall", "id": call, "name": "read", "arguments": {"path": path}}
            ]),
            "toolUse",
            stamp + 1,
        ),
        json!({
            "id": format!("t{turn}-result"),
            "message": {
                "role": "toolResult",
                "toolCallId": call,
                "toolName": "read",
                "content": [{"type": "text", "text": format!("fn handler_{turn}() {{}}\n").repeat(240)}],
                "isError": false,
                "timestamp": stamp + 2,
            }
        }),
        assistant(
            format!("t{turn}-reply"),
            json!([{"type": "text", "text": format!("Updated handler_{turn}; the interface of {path} is unchanged.")}]),
            "stop",
            stamp + 3,
        ),
    ]
}

fn session_rows(turns: usize) -> Vec<Value> {
    (0..turns).flat_map(turn_rows).collect()
}

/// One data root with its model child's directory. The daemon on it can be ended and started again.
struct Root {
    dir: tempfile::TempDir,
}

impl Root {
    fn new() -> Self {
        // Under `FOLD_FAULTS_ROOTS` where that is set, so a run that is ended from outside leaves its roots in one place.
        let base =
            std::env::var_os("FOLD_FAULTS_ROOTS").map_or_else(std::env::temp_dir, PathBuf::from);
        let dir = tempfile::Builder::new()
            .prefix("fold-faults-")
            .tempdir_in(base)
            .expect("state root");
        std::fs::create_dir_all(dir.path().join("project")).expect("project root");
        let child = dir.path().join("child");
        std::fs::create_dir_all(&child).expect("model child directory");
        let script = child.join("model-child.sh");
        std::fs::write(&script, MODEL_CHILD).expect("model child script");
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).expect("mode");
        std::fs::write(child.join("calls"), "").expect("calls file");
        let config = dir.path().join("config-home").join("eidnara");
        std::fs::create_dir_all(&config).expect("user tier directory");
        std::fs::write(
            config.join("eidnara.jsonc"),
            r#"{ "history_summarizer": { "model": "test/model" } }"#,
        )
        .expect("user tier");
        let root = Self { dir };
        root.mode("good");
        root
    }

    fn child(&self) -> PathBuf {
        self.dir.path().join("child")
    }

    /// What the model child does from its next call on.
    fn mode(&self, mode: &str) {
        let staged = self.child().join("mode.next");
        std::fs::write(&staged, format!("{mode}\n")).expect("mode file");
        std::fs::rename(staged, self.child().join("mode")).expect("mode file in place");
    }

    /// The model child's calls so far, one line each.
    fn calls(&self) -> Vec<String> {
        std::fs::read_to_string(self.child().join("calls"))
            .expect("calls file")
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn start(&self) -> FixtureProcess {
        let child = self.child();
        Launch::at(self.dir.path().to_path_buf())
            .config_home(&self.dir.path().join("config-home"))
            .env(
                "EIDNARA_FIXTURE_SUMMARIZER_COMMAND",
                child.join("model-child.sh").to_str().expect("path"),
            )
            .env("FOLD_FAULTS_CHILD_DIR", child.to_str().expect("path"))
            .start()
    }

    fn store_path(&self) -> PathBuf {
        let descriptor = daemon::managed_store_descriptor(self.dir.path()).expect("descriptor");
        let storage::StorageBackend::Sqlite { path } = &descriptor.backend else {
            panic!("the fixture store is SQLite");
        };
        path.clone().into()
    }
}

const SESSION: &str = "fold-faults";
const LIMIT: u64 = 200_000;

/// A client of one daemon process for the session.
struct Seat {
    client: Client,
    route: ClientRoute,
    passes: usize,
}

impl Seat {
    async fn open(fixture: &FixtureProcess) -> Self {
        let client = fixture.client().await;
        let route = fixture
            .open_route(&client, "context", TargetKind::ToolProvider, SESSION)
            .await;
        wait_for_store(&client, route, SESSION).await;
        Self {
            client,
            route,
            passes: 0,
        }
    }

    /// One pass over `rows` at `percent` of the model's window. It names no earlier output, so
    /// every `keep` of the answer addresses `rows`.
    async fn pass(&mut self, rows: &[Value], percent: u64) -> Value {
        self.passes += 1;
        let body = json!({
            "kind": "transform",
            "boundary": null,
            "base_revision": format!("fold-faults-{}", self.passes),
            "session_id": SESSION,
            "serializer_profile": "pi",
            "render_config": "fold-faults-config",
            "native_messages": rows,
            "usage": {
                "current_total_input_tokens": LIMIT * percent / 100,
                "context_limit_tokens": LIMIT,
            },
        });
        let response = request_json(&self.client, self.route, body).await;
        assert_eq!(response["status"], "ok", "{}", brief(&response));
        response
    }

    async fn status(&self) -> Value {
        request_json(
            &self.client,
            self.route,
            json!({"kind": "status", "session_id": SESSION}),
        )
        .await
    }

    /// Whether the daemon follows a run of the session, by `session.status`, which begins no pass.
    async fn run_alive(&self) -> Value {
        let status = request_json(
            &self.client,
            self.route,
            json!({"method": "session.status", "session_id": SESSION}),
        )
        .await;
        status["history_summarizer"]["run_alive"].clone()
    }

    /// Waits until the daemon follows no run of the session, for `within` at most.
    async fn run_ended(&self, within: Duration) -> bool {
        let deadline = Instant::now() + within;
        loop {
            if self.run_alive().await == false {
                return true;
            }
            if Instant::now() > deadline {
                return false;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    async fn close(self) {
        self.client.close().await.expect("client closes");
    }
}

fn brief(value: &Value) -> String {
    let mut value = value.clone();
    if value.get("operations").is_some() {
        value["operations"] = json!("...");
    }
    if value.get("timings").is_some() {
        value["timings"] = json!("...");
    }
    value.to_string().chars().take(1500).collect()
}

/// The summarizer's stored state as the route's `status` tells it, in the members that a fault moves.
fn summarizer(status: &Value) -> String {
    let state = &status["history_summarizer"];
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_millis() as i64;
    let rests = state["failure_backoff_at_ms"]
        .as_i64()
        .map(|at| format!("{}s", (at - now_ms) / 1000));
    let failure: Option<String> = state["last_failure"]
        .as_str()
        .map(|text| text.chars().take(140).collect());
    format!(
        "{} seq={} range={} retry={} refusals={} rests={:?} firings={} published={} rejected={} failure={:?}",
        state["state"].as_str().unwrap_or("?"),
        state["firing_seq"],
        state["chunk_range"],
        state["chunk_retry"],
        state["consecutive_refusals"],
        rests,
        state["counters"]["firings"],
        state["counters"]["published"],
        state["counters"]["validation_rejected"],
        failure,
    )
}

/// What one answer serves: the ordinals that its summaries stand for and the rows it keeps.
#[derive(Debug)]
struct Served {
    /// The ranges of the summaries, in the order of the text.
    summarized: Vec<(u64, u64)>,
    /// The ranges that a note says were not summarized.
    noted: Vec<(u64, u64)>,
    /// The turns whose prompts the model child was shown for the summaries, as it wrote them down.
    turns: BTreeSet<u64>,
    /// The ids of the session's rows in the answer.
    rows: BTreeSet<String>,
}

fn ranges_behind<'a>(text: &'a str, opens: &'a str) -> impl Iterator<Item = (u64, u64)> + 'a {
    text.match_indices(opens).filter_map(move |(at, _)| {
        let rest = &text[at + opens.len()..];
        let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '-'))?;
        let (start, last) = rest[..end]
            .split_once('-')
            .unwrap_or((&rest[..end], &rest[..end]));
        Some((start.parse().ok()?, last.parse().ok()?))
    })
}

fn served(rows: &[Value], response: &Value) -> Served {
    let mut served = Served {
        summarized: Vec::new(),
        noted: Vec::new(),
        turns: BTreeSet::new(),
        rows: BTreeSet::new(),
    };
    for operation in response["operations"].as_array().expect("operations") {
        match operation["op"].as_str().expect("op") {
            "keep" => {
                assert_eq!(operation["source"], "input", "{operation}");
                let start = operation["start"].as_u64().expect("start") as usize;
                let count = operation["count"].as_u64().expect("count") as usize;
                for row in &rows[start..start + count] {
                    served
                        .rows
                        .insert(row["id"].as_str().expect("id").to_owned());
                }
            }
            "insert" => {
                for value in operation["values"].as_array().expect("values") {
                    let id = value["id"].as_str().expect("id");
                    if id.starts_with("eidnara:synthetic") {
                        let text = value["message"].to_string();
                        served.summarized.extend(ranges_behind(&text, "## "));
                        served.noted.extend(
                            ranges_behind(&text, "Messages ")
                                .filter(|_| text.contains("were not summarized")),
                        );
                        for (at, _) in text.match_indices("turns=[") {
                            let list = &text[at + 7..];
                            let list = &list[..list.find(']').unwrap_or(0)];
                            served.turns.extend(
                                list.split_whitespace()
                                    .filter_map(|turn| turn.parse::<u64>().ok()),
                            );
                        }
                    } else {
                        served.rows.insert(id.to_owned());
                    }
                }
            }
            other => panic!("an operation of another kind: {other}"),
        }
    }
    served
}

/// The prompts and the answers of the session that the answer neither keeps nor has under a
/// summary, by their ordinal: the bound of D78. A row's ordinal is its place in the session,
/// counted from one. A tool's result is left out of the count: the daemon drops old tool output by
/// a rule of its own, with the call, and keeps the text of the message that called.
fn lost(rows: &[Value], served: &Served) -> Vec<u64> {
    (1..=rows.len() as u64)
        .filter(|ordinal| {
            let row = &rows[*ordinal as usize - 1];
            let id = row["id"].as_str().expect("id");
            row["message"]["role"] != "toolResult"
                && !served.rows.contains(id)
                && !served
                    .summarized
                    .iter()
                    .any(|(start, end)| (*start..=*end).contains(ordinal))
        })
        .collect()
}

/// A line of the test's record, on its output and in `$FOLD_FAULTS_RECORD_DIR/<test>.log` where that is set.
fn record(test: &str, started: Instant, line: &str) {
    let line = format!("[{test} +{:>4}s] {line}", started.elapsed().as_secs());
    println!("{line}");
    if let Some(dir) = std::env::var_os("FOLD_FAULTS_RECORD_DIR") {
        use std::io::Write;
        let path = Path::new(&dir).join(format!("{test}.log"));
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .expect("record file");
        writeln!(file, "{line}").expect("record line");
    }
}

/// One pass, held to the bound, with a line of the record.
async fn held_pass(
    test: &str,
    started: Instant,
    root: &Root,
    seat: &mut Seat,
    rows: &[Value],
    percent: u64,
) -> Served {
    let response = seat.pass(rows, percent).await;
    let served = served(rows, &response);
    let status = seat.status().await;
    record(
        test,
        started,
        &format!(
            "pass {} rows={} fired={} started={} no_fire={} summarized={:?} noted={:?} kept_rows={} model_calls={} state={}",
            seat.passes,
            rows.len(),
            response["history_summarizer"]["fired"],
            response["history_summarizer"]["started"],
            response["history_summarizer"]["no_fire"],
            served.summarized,
            served.noted,
            served.rows.len(),
            root.calls().len(),
            summarizer(&status),
        ),
    );
    let lost = lost(rows, &served);
    assert!(
        lost.is_empty(),
        "{test}: the answer of pass {} neither keeps nor summarizes the messages {lost:?}",
        seat.passes
    );
    served
}

/// Waits for the run of the session to end and records how it stands.
async fn settled(test: &str, started: Instant, root: &Root, seat: &Seat, within: Duration) {
    let ended = seat.run_ended(within).await;
    let status = seat.status().await;
    record(
        test,
        started,
        &format!(
            "run ended={ended} model_calls={} state={}",
            root.calls().len(),
            summarizer(&status)
        ),
    );
}

const REST: Duration = Duration::from_secs(62);

/// The control: a model child that answers folds the session to its protected tail, and no pass
/// loses a message.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_model_child_that_answers_folds_the_session() {
    let (test, started) = ("healthy", Instant::now());
    let root = Root::new();
    let fixture = root.start();
    let mut seat = Seat::open(&fixture).await;
    let rows = session_rows(30);
    let mut last = None;
    for _ in 0..6 {
        let served = held_pass(test, started, &root, &mut seat, &rows, 70).await;
        settled(test, started, &root, &seat, Duration::from_secs(20)).await;
        last = Some(served);
    }
    let last = last.expect("a pass");
    assert!(
        !last.summarized.is_empty(),
        "the session was folded: {last:?}"
    );
    assert!(last.noted.is_empty(), "no note stands: {last:?}");
    record(test, started, &format!("calls: {:?}", root.calls()));
    seat.close().await;
    fixture.shutdown();
}

fn env_count(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

/// Passes at 70 percent of the model's window, or at `FOLD_FAULTS_PERCENT`, one behind each rest of a failed
/// run, until `rounds` are made or a note stands. Returns what the last pass served.
async fn passes_behind_rests(
    test: &str,
    started: Instant,
    root: &Root,
    seat: &mut Seat,
    rows: &[Value],
    rounds: usize,
    until_note: bool,
) -> Served {
    let mut last = None;
    for round in 0..rounds {
        let percent = env_count("FOLD_FAULTS_PERCENT", 70) as u64;
        let served = held_pass(test, started, root, seat, rows, percent).await;
        settled(test, started, root, seat, Duration::from_secs(30)).await;
        let noted = !served.noted.is_empty();
        last = Some(served);
        if (until_note && noted) || round + 1 == rounds {
            break;
        }
        tokio::time::sleep(REST).await;
    }
    last.expect("a pass")
}

/// A model child whose answer is no document that the daemon can read: each run is a failure of
/// the chunk, and behind eight the note stands. The record tells how many calls of the model it
/// took, what each was sent and what the note stands over, and what a model child that answers
/// again makes of the rest.
async fn unusable_answers(mode: &str) {
    let (test, started) = (format!("unusable-{mode}"), Instant::now());
    let test = test.as_str();
    let root = Root::new();
    let fixture = root.start();
    let mut seat = Seat::open(&fixture).await;
    let rows = session_rows(40);
    root.mode(mode);
    let rounds = env_count("FOLD_FAULTS_UNUSABLE_ROUNDS", 11);
    let faulted = passes_behind_rests(test, started, &root, &mut seat, &rows, rounds, true).await;
    record(test, started, &format!("under the fault: {faulted:?}"));
    record(
        test,
        started,
        &format!("calls under the fault: {:?}", root.calls()),
    );
    root.mode("good");
    tokio::time::sleep(REST).await;
    let healed = passes_behind_rests(test, started, &root, &mut seat, &rows, 4, false).await;
    record(
        test,
        started,
        &format!(
            "behind the fault: summarized={:?} noted={:?}",
            healed.summarized, healed.noted
        ),
    );
    record(test, started, &format!("calls: {:?}", root.calls()));
    seat.close().await;
    fixture.shutdown();
    assert!(
        !healed.summarized.is_empty(),
        "{test}: the model child that answers again folds the session: {healed:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "fourteen minutes: nine runs, each behind the rest of a failed one"]
async fn a_document_that_stands_twice_in_the_answer() {
    unusable_answers("twice").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "fourteen minutes: nine runs, each behind the rest of a failed one"]
async fn a_document_that_is_cut_in_its_middle() {
    unusable_answers("cut").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "fourteen minutes: nine runs, each behind the rest of a failed one"]
async fn an_answer_that_is_no_document() {
    unusable_answers("garbage").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "fourteen minutes: nine runs, each behind the rest of a failed one"]
async fn an_answer_of_no_text() {
    unusable_answers("empty").await;
}

/// A model child that is ended: with exit status 1 behind half a document, or by SIGKILL.
async fn ended_child(mode: &str) {
    let (test, started) = (format!("ended-{mode}"), Instant::now());
    let test = test.as_str();
    let root = Root::new();
    let fixture = root.start();
    let mut seat = Seat::open(&fixture).await;
    let rows = session_rows(40);
    root.mode(mode);
    let rounds = env_count("FOLD_FAULTS_ENDED_ROUNDS", 5);
    let faulted = passes_behind_rests(test, started, &root, &mut seat, &rows, rounds, true).await;
    record(test, started, &format!("under the fault: {faulted:?}"));
    assert!(!root.calls().is_empty(), "{test}: a child was ended");
    root.mode("good");
    tokio::time::sleep(REST).await;
    let healed = passes_behind_rests(test, started, &root, &mut seat, &rows, 3, false).await;
    record(
        test,
        started,
        &format!(
            "behind the fault: summarized={:?} noted={:?}",
            healed.summarized, healed.noted
        ),
    );
    record(test, started, &format!("calls: {:?}", root.calls()));
    assert!(
        healed.noted.is_empty(),
        "{test}: a note stands for a child that was ended: {healed:?}"
    );
    assert!(
        !healed.summarized.is_empty(),
        "{test}: the session folds again: {healed:?}"
    );
    seat.close().await;
    fixture.shutdown();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "eight minutes: five runs, each behind the rest of a failed one"]
async fn a_model_child_that_exits_with_a_failure_behind_half_an_answer() {
    ended_child("fail").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "eight minutes: five runs, each behind the rest of a failed one"]
async fn a_model_child_that_is_killed() {
    ended_child("die").await;
}

/// Waits until the model child has been called `calls` times.
async fn child_called(root: &Root, calls: usize) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while root.calls().len() < calls {
        assert!(Instant::now() < deadline, "the model child was not called");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// A model child that waits, with no daemon that could end it: it ends by itself once its directory is gone, or behind
/// its time, and says nothing that could pass for an answer. Its release still gets the answer.
#[test]
fn a_model_child_that_waits_outlives_neither_its_test_nor_its_time() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum End {
        Release,
        Gone,
        Time,
    }
    for mode in ["hold", "holdbad", "stall"] {
        for end in [End::Release, End::Gone, End::Time] {
            if (mode, end) == ("stall", End::Release) {
                continue;
            }
            let root = Root::new();
            root.mode(mode);
            let directory = root.child();
            // The script stands elsewhere, since bash reads it as it goes.
            let scripts = tempfile::tempdir().expect("script directory");
            let script = scripts.path().join("model-child.sh");
            std::fs::copy(directory.join("model-child.sh"), &script).expect("the script");
            let mut child = std::process::Command::new("bash")
                .arg(&script)
                .env("FOLD_FAULTS_CHILD_DIR", &directory)
                .env(
                    "FOLD_FAULTS_CHILD_SECONDS",
                    if end == End::Time { "1" } else { "600" },
                )
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .spawn()
                .expect("the model child starts");
            let request =
                json!({"prompt": "<new_messages>\n[1-4] U: Turn 0: go on.\n</new_messages>"});
            std::io::Write::write_all(
                &mut child.stdin.take().expect("its standard input"),
                request.to_string().as_bytes(),
            )
            .expect("the request");
            let deadline = Instant::now() + Duration::from_secs(30);
            while root.calls().is_empty() {
                assert!(Instant::now() < deadline, "{mode}: the child has begun");
                std::thread::sleep(Duration::from_millis(20));
            }
            if end != End::Time {
                std::thread::sleep(Duration::from_millis(200));
                assert!(child.try_wait().expect("its state").is_none(), "{mode}");
            }
            match end {
                End::Release => std::fs::write(directory.join("release"), "").expect("release"),
                End::Gone => std::fs::remove_dir_all(&directory).expect("the directory goes"),
                End::Time => {}
            }
            while child.try_wait().expect("its state").is_none() {
                if Instant::now() > deadline {
                    let _ = child.kill();
                    panic!("{mode}: the child still waits behind {end:?}");
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            let output = child.wait_with_output().expect("its output");
            assert_eq!(
                output.status.success(),
                end == End::Release,
                "{mode}, {end:?}"
            );
            assert_eq!(
                output.stdout.is_empty(),
                end != End::Release,
                "{mode}, {end:?}"
            );
        }
    }
}

fn alive(pid: &str) -> bool {
    Path::new("/proc").join(pid).exists()
}

/// A model child that never answers. Each run ends at its time limit of ten minutes; the record
/// tells what the next one is sent and whether the child of the run that ended is gone.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "twelve minutes a run: the time limit of a run is ten minutes and its second look one more"]
async fn a_model_child_that_never_answers() {
    let (test, started) = ("stall", Instant::now());
    let root = Root::new();
    let fixture = root.start();
    let mut seat = Seat::open(&fixture).await;
    let rows = session_rows(40);
    root.mode("stall");
    let runs = env_count("FOLD_FAULTS_STALL_RUNS", 2);
    for run in 1..=runs {
        held_pass(test, started, &root, &mut seat, &rows, 70).await;
        child_called(&root, run).await;
        let call = root.calls().pop().expect("a call");
        let pid = call.rsplit(' ').next().expect("pid").to_owned();
        record(
            test,
            started,
            &format!("run {run} call: {call} child_alive={}", alive(&pid)),
        );
        // The user works on: a pass a minute while the run is alive.
        let limit = Instant::now() + Duration::from_secs(800);
        while seat.run_alive().await != false {
            assert!(
                Instant::now() < limit,
                "the run outlived its time limit by far"
            );
            tokio::time::sleep(Duration::from_secs(60)).await;
            if seat.run_alive().await != false {
                held_pass(test, started, &root, &mut seat, &rows, 70).await;
            }
        }
        settled(test, started, &root, &seat, Duration::from_secs(5)).await;
        record(
            test,
            started,
            &format!("run {run} ended: child_alive={}", alive(&pid)),
        );
        tokio::time::sleep(REST).await;
    }
    root.mode("good");
    let healed = passes_behind_rests(test, started, &root, &mut seat, &rows, 3, false).await;
    record(
        test,
        started,
        &format!(
            "behind the fault: summarized={:?} noted={:?}",
            healed.summarized, healed.noted
        ),
    );
    record(test, started, &format!("calls: {:?}", root.calls()));
    assert!(
        !healed.summarized.is_empty(),
        "the session folds behind the stall: {healed:?}"
    );
    assert!(
        healed.noted.is_empty(),
        "a note stands for a child that never answered: {healed:?}"
    );
    seat.close().await;
    fixture.shutdown();
}

/// The daemon is ended (SIGKILL) while the model child of a run works, and started again on the
/// same data root.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "six minutes: a run behind each restart rests for one"]
async fn the_daemon_is_ended_while_the_model_child_works() {
    let (test, started) = ("daemon-ended", Instant::now());
    let root = Root::new();
    let rows = session_rows(40);
    let kills = env_count("FOLD_FAULTS_DAEMON_KILLS", 3);
    for kill in 1..=kills {
        root.mode("hold");
        let mut fixture = root.start();
        let mut seat = Seat::open(&fixture).await;
        let mut called = root.calls().len();
        // Behind a restart the run of the daemon before rests first.
        for _ in 0..4 {
            held_pass(test, started, &root, &mut seat, &rows, 70).await;
            tokio::time::sleep(Duration::from_secs(2)).await;
            if root.calls().len() > called {
                break;
            }
            settled(test, started, &root, &seat, Duration::from_secs(5)).await;
            tokio::time::sleep(REST).await;
        }
        called += 1;
        assert_eq!(
            root.calls().len(),
            called,
            "kill {kill}: the model child works"
        );
        let status = seat.status().await;
        record(
            test,
            started,
            &format!(
                "kill {kill}: the child works, state={}",
                summarizer(&status)
            ),
        );
        fixture.kill();
        drop(seat);
        drop(fixture);
        record(test, started, &format!("kill {kill}: the daemon is ended"));
    }
    std::fs::write(root.child().join("release"), "").expect("release");
    root.mode("good");
    let fixture = root.start();
    let mut seat = Seat::open(&fixture).await;
    let healed = passes_behind_rests(test, started, &root, &mut seat, &rows, 4, false).await;
    record(
        test,
        started,
        &format!(
            "behind the fault: summarized={:?} noted={:?}",
            healed.summarized, healed.noted
        ),
    );
    record(test, started, &format!("calls: {:?}", root.calls()));
    assert!(
        !healed.summarized.is_empty(),
        "the session folds again: {healed:?}"
    );
    seat.close().await;
    fixture.shutdown();
}

/// Another connection holds the store's write lock while the model child answers, so the write of
/// the firing's next state is refused (`SQLITE_BUSY` behind the store's five seconds). `mode` is
/// `hold` for an answer that is a document and `holdbad` for one that is none.
async fn store_refuses_the_write_behind_the_answer(mode: &str) {
    let (test, started) = (format!("store-locked-{mode}"), Instant::now());
    let test = test.as_str();
    let root = Root::new();
    let fixture = root.start();
    let mut seat = Seat::open(&fixture).await;
    let rows = session_rows(40);
    let rounds = env_count("FOLD_FAULTS_LOCK_ROUNDS", 3);
    for round in 1..=rounds {
        let _ = std::fs::remove_file(root.child().join("release"));
        root.mode(mode);
        let called = root.calls().len();
        for _ in 0..3 {
            held_pass(test, started, &root, &mut seat, &rows, 70).await;
            tokio::time::sleep(Duration::from_secs(2)).await;
            if root.calls().len() > called {
                break;
            }
            settled(test, started, &root, &seat, Duration::from_secs(5)).await;
            tokio::time::sleep(REST).await;
        }
        if root.calls().len() == called {
            record(
                test,
                started,
                &format!("round {round}: nothing is left to fold"),
            );
            break;
        }
        let lock = rusqlite::Connection::open(root.store_path()).expect("store opens");
        lock.execute_batch("BEGIN IMMEDIATE")
            .expect("the write lock");
        std::fs::write(root.child().join("release"), "").expect("release");
        tokio::time::sleep(Duration::from_secs(9)).await;
        let status = seat.status().await;
        record(
            test,
            started,
            &format!(
                "round {round}: behind the refused write run_alive={} state={}",
                seat.run_alive().await,
                summarizer(&status)
            ),
        );
        lock.execute_batch("ROLLBACK")
            .expect("the lock is given up");
        drop(lock);
        held_pass(test, started, &root, &mut seat, &rows, 70).await;
        settled(test, started, &root, &seat, Duration::from_secs(30)).await;
        tokio::time::sleep(REST).await;
    }
    root.mode("good");
    let healed = passes_behind_rests(test, started, &root, &mut seat, &rows, 4, false).await;
    record(
        test,
        started,
        &format!(
            "behind the fault: summarized={:?} noted={:?}",
            healed.summarized, healed.noted
        ),
    );
    record(test, started, &format!("calls: {:?}", root.calls()));
    seat.close().await;
    let output = fixture.shutdown();
    for line in output
        .stderr
        .lines()
        .filter(|line| line.contains("history_summarizer"))
    {
        record(
            test,
            started,
            &format!("daemon: {}", line.chars().take(400).collect::<String>()),
        );
    }
    assert!(
        !healed.summarized.is_empty(),
        "{test}: the session folds behind the lock: {healed:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "five minutes"]
async fn the_store_refuses_the_write_behind_a_document() {
    store_refuses_the_write_behind_the_answer("hold").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "five minutes"]
async fn the_store_refuses_the_write_behind_an_answer_that_is_no_document() {
    store_refuses_the_write_behind_the_answer("holdbad").await;
}

/// A model child that answers behind `seconds` while the session goes on: a pass each second, each
/// with one turn more.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "two minutes"]
async fn an_answer_that_comes_late_into_a_session_that_grew() {
    let (test, started) = ("late-grown", Instant::now());
    let root = Root::new();
    let fixture = root.start();
    let mut seat = Seat::open(&fixture).await;
    let mut turns = 40;
    root.mode("late 6");
    for round in 1..=env_count("FOLD_FAULTS_LATE_ROUNDS", 3) {
        held_pass(test, started, &root, &mut seat, &session_rows(turns), 70).await;
        for _ in 0..8 {
            tokio::time::sleep(Duration::from_secs(1)).await;
            turns += 1;
            held_pass(test, started, &root, &mut seat, &session_rows(turns), 70).await;
        }
        settled(test, started, &root, &seat, Duration::from_secs(30)).await;
        record(
            test,
            started,
            &format!("round {round} calls: {:?}", root.calls()),
        );
    }
    root.mode("good");
    let rows = session_rows(turns);
    let healed = passes_behind_rests(test, started, &root, &mut seat, &rows, 3, false).await;
    record(
        test,
        started,
        &format!(
            "behind the fault: summarized={:?} noted={:?}",
            healed.summarized, healed.noted
        ),
    );
    record(test, started, &format!("calls: {:?}", root.calls()));
    assert!(
        !healed.summarized.is_empty(),
        "the session is folded: {healed:?}"
    );
    seat.close().await;
    fixture.shutdown();
}

/// A model child that answers behind six seconds, while the user goes back to an early turn of the
/// session and on from there (a cut), in each round anew. Each answer stands over messages that
/// are gone.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "eighteen minutes: the rest behind each further refusal doubles"]
async fn an_answer_that_comes_late_into_a_session_that_was_cut() {
    let mut walk = begun_walk("late-cut", 40).await;
    walk.root.mode("late 6");
    for round in 1..=env_count("FOLD_FAULTS_CUT_ROUNDS", 6) {
        let called = walk.root.calls().len();
        for _ in 0..12 {
            walk.pass(70).await.expect("an answer");
            tokio::time::sleep(Duration::from_secs(2)).await;
            if walk.root.calls().len() > called {
                break;
            }
            let seat = walk.seat.as_ref().expect("a client");
            seat.run_ended(Duration::from_secs(5)).await;
            tokio::time::sleep(Duration::from_secs(30)).await;
        }
        walk.note(&format!(
            "round {round}: model_calls={} (was {called})",
            walk.root.calls().len()
        ));
        walk.cut_to_branch(3, round, 40);
        walk.pass_and_run(70).await;
    }
    walk.root.mode("good");
    for _ in 0..3 {
        tokio::time::sleep(REST).await;
        walk.pass_and_run(70).await;
    }
    walk.note(&format!("calls: {:?}", walk.root.calls()));
    let broken = walk.end().await;
    assert!(broken.is_empty(), "{broken:#?}");
}

/// A model child whose document names other messages than it was shown: more, fewer, the same
/// twice, or in another order. The first chunk of the session is folded by a document that fits;
/// the second run gets the document of `mode`. The record tells whether the daemon stored it, and
/// every pass is held to the bound.
async fn wrong_ranges(mode: &str) -> (bool, Vec<(u64, u64)>, Vec<String>, Option<String>) {
    let (test, started) = (format!("ranges-{mode}"), Instant::now());
    let test = test.as_str();
    let root = Root::new();
    let fixture = root.start();
    let mut seat = Seat::open(&fixture).await;
    let rows = session_rows(40);
    held_pass(test, started, &root, &mut seat, &rows, 70).await;
    settled(test, started, &root, &seat, Duration::from_secs(30)).await;
    root.mode(mode);
    held_pass(test, started, &root, &mut seat, &rows, 70).await;
    settled(test, started, &root, &seat, Duration::from_secs(30)).await;
    let status = seat.status().await;
    let stored = status["history_summarizer"]["counters"]["published"] == 2;
    let failure = status["history_summarizer"]["last_failure"]
        .as_str()
        .map(str::to_owned);
    root.mode("good");
    let served = held_pass(test, started, &root, &mut seat, &rows, 50).await;
    let calls = root.calls();
    record(
        test,
        started,
        &format!(
            "stored={stored} summarized={:?} calls={calls:?}",
            served.summarized
        ),
    );
    seat.close().await;
    fixture.shutdown();
    let segments = stored_ranges(&root);
    record(test, started, &format!("stored segments: {segments:?}"));
    (stored, segments, calls, failure)
}

/// The ranges of the summaries in the store of a daemon that has ended, in the order of their sequence.
fn stored_ranges(root: &Root) -> Vec<(u64, u64)> {
    let descriptor = daemon::managed_store_descriptor(root.dir.path()).expect("descriptor");
    memory_store::MemoryStore::open(&descriptor)
        .expect("the store opens")
        .load_history_segments(SESSION)
        .expect("segments")
        .iter()
        .map(|segment| (segment.start_message as u64, segment.end_message as u64))
        .collect()
}

/// The ordinals that the second call of the model child was shown.
fn shown(calls: &[String]) -> (u64, u64) {
    let mut fields = calls[1].split(' ').skip(2);
    let first = fields.next().expect("first").parse().expect("ordinal");
    let last = fields.next().expect("last").parse().expect("ordinal");
    (first, last)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_document_over_other_messages_than_the_child_was_shown_is_not_stored() {
    let mut stored = Vec::new();
    for mode in [
        "beyond", "before", "gap", "overlap", "reversed", "short", "early", "past", "nothing",
        "nometa", "inside", "backward",
    ] {
        let (was_stored, segments, calls, _) = wrong_ranges(mode).await;
        let (first, last) = shown(&calls);
        // What the stored summaries stand for behind the first chunk.
        let behind: Vec<(u64, u64)> = segments
            .iter()
            .copied()
            .filter(|(start, _)| *start >= first)
            .collect();
        let whole = behind.first().is_some_and(|(start, _)| *start == first)
            && behind.windows(2).all(|pair| pair[0].1 + 1 == pair[1].0)
            && behind.last().is_some_and(|(_, end)| *end <= last);
        println!(
            "RANGES {mode}: shown {first}-{last} stored={was_stored} behind={behind:?} whole={whole}"
        );
        if was_stored && !whole {
            stored.push(format!("{mode}: shown {first}-{last}, served {behind:?}"));
        }
    }
    assert!(
        stored.is_empty(),
        "summaries stand for messages that the model child was not shown, or leave some out: {stored:#?}"
    );
}

/// The turn of a prompt's row, by its id `t<turn>-user`.
fn prompt_turn(row: &Value) -> Option<u64> {
    row["id"]
        .as_str()?
        .strip_prefix('t')?
        .strip_suffix("-user")?
        .parse()
        .ok()
}

/// The turns whose prompt the answer neither keeps nor has under a summary of a model child that
/// was shown it, nor under a note. The summaries are read by what the model child wrote down, so a
/// summary of other messages at the same ordinals does not count.
fn lost_turns(rows: &[Value], served: &Served) -> Vec<u64> {
    rows.iter()
        .enumerate()
        .filter_map(|(index, row)| {
            let turn = prompt_turn(row)?;
            let ordinal = index as u64 + 1;
            let noted = served
                .noted
                .iter()
                .any(|(start, end)| (*start..=*end).contains(&ordinal));
            let kept = served.rows.contains(row["id"].as_str()?);
            (!kept && !noted && !served.turns.contains(&turn)).then_some(turn)
        })
        .collect()
}

/// The turns under the answer's summaries that the session does not hold: messages that a cut
/// took away.
fn gone_turns(rows: &[Value], served: &Served) -> Vec<u64> {
    let held: BTreeSet<u64> = rows.iter().filter_map(prompt_turn).collect();
    served.turns.difference(&held).copied().collect()
}

/// A small generator of its own, so a seed tells the whole run.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % sides
    }
}

/// The session of a walk: its turns in their order, and the daemon with a client of it.
struct Walk {
    test: String,
    started: Instant,
    root: Root,
    fixture: Option<FixtureProcess>,
    seat: Option<Seat>,
    turns: Vec<usize>,
    branch: usize,
    next_turn: usize,
    /// The boundary that the daemon's last answer named, as a plugin keeps it: `None` while it is not known.
    boundary: Option<Value>,
    /// Whether no pass has been answered behind the last cut: that pass may serve the summaries as they stood.
    behind_a_cut: bool,
    /// Behind an answer that did: the summary that it declared, which is the newest one to stay.
    reverts_to: Option<Value>,
    /// Whether the window ends at the cap of 800 blocks, as a plugin's does, with the rest behind it.
    capped: bool,
    /// A row that Pi's tree view wrote behind the turn of this place: the summary of the branch that was left.
    branch_summary: Option<(usize, Value)>,
    violations: Vec<String>,
}

impl Walk {
    fn rows(&self) -> Vec<Value> {
        let mut rows = Vec::new();
        for (place, turn) in self.turns.iter().copied().enumerate() {
            if let Some((behind, summary)) = &self.branch_summary
                && *behind == place
            {
                rows.push(summary.clone());
            }
            rows.extend(turn_rows(turn));
        }
        if let Some((behind, summary)) = &self.branch_summary
            && *behind >= self.turns.len()
        {
            rows.push(summary.clone());
        }
        rows
    }

    fn grow(&mut self, turns: u64) {
        for _ in 0..turns {
            self.turns.push(self.branch * 1000 + self.next_turn);
            self.next_turn += 1;
        }
    }

    fn note(&self, line: &str) {
        record(&self.test, self.started, line);
    }

    /// The newest history segment whose end message the session holds, with that message's place,
    /// as a plugin finds it by `transform.boundary` (section 7.10.2 of the wire protocol); `null`
    /// and the session's first message where it holds none. `None` where the daemon declines.
    async fn discover(&self, rows: &[Value]) -> Option<(Value, usize)> {
        let seat = self.seat.as_ref().expect("a client");
        let body = json!({"method": "transform.boundary", "session_id": SESSION});
        let page = support::direct_host::try_request_json(&seat.client, seat.route, body)
            .await
            .ok()?;
        for anchor in page["anchors"].as_array()? {
            let held = rows.iter().position(|row| row["id"] == anchor["mid"]);
            if let Some(index) = held {
                return Some((anchor.clone(), index));
            }
        }
        Some((Value::Null, 0))
    }

    /// One pass at `percent`, sent as a plugin sends it: the window starts at the boundary that the
    /// last answer named, or at one that a discovery finds where that is not known or its message is
    /// gone, and a `boundary_unknown` gets one discovery and one more try. An answer is held to the
    /// bound by what the model child wrote into its summaries; a pass that the daemon refuses is
    /// recorded and breaks nothing.
    async fn pass(&mut self, percent: u64) -> Option<Value> {
        let rows = self.rows();
        let place = |anchor: &Value| rows.iter().position(|row| row["id"] == anchor["mid"]);
        let mut declared = match self.boundary.clone() {
            Some(Value::Null) => (Value::Null, 0),
            Some(anchor) => match place(&anchor) {
                Some(index) => (anchor, index),
                None => self.discover(&rows).await?,
            },
            None => self.discover(&rows).await?,
        };
        let mut answer = None;
        let mut end = if self.capped {
            capped_end(&rows, declared.1)
        } else {
            rows.len()
        };
        for attempt in 0..2 {
            let seat = self.seat.as_mut().expect("a client");
            seat.passes += 1;
            let mut body = json!({
                "kind": "transform",
                "boundary": declared.0,
                "base_revision": format!("walk-{}", seat.passes),
                "session_id": SESSION,
                "serializer_profile": "pi",
                "render_config": "fold-faults-config",
                "native_messages": rows[declared.1..end],
                "usage": {"current_total_input_tokens": LIMIT * percent / 100, "context_limit_tokens": LIMIT},
            });
            if end < rows.len() {
                body["suffix_follows"] = json!(true);
            }
            let tried =
                support::direct_host::try_request_json(&seat.client, seat.route, body).await;
            match tried {
                Ok(response) if response["status"] == "boundary_unknown" && attempt == 0 => {
                    self.note(&format!(
                        "pass at {percent}: boundary_unknown for {}",
                        declared.0
                    ));
                    declared = self.discover(&rows).await?;
                    // The second try goes to the end of the session (section 7.10.4).
                    end = rows.len();
                }
                tried => {
                    answer = Some(tried);
                    break;
                }
            }
        }
        let window = &rows[declared.1..end];
        let response = match answer.expect("an answer") {
            Ok(response) if response["status"] == "ok" => response,
            Ok(response) => {
                self.note(&format!("pass at {percent}: answered {}", brief(&response)));
                return None;
            }
            Err(error) => {
                self.note(&format!("pass at {percent}: refused: {error}"));
                return None;
            }
        };
        self.boundary = response.get("boundary").cloned();
        let mut served = served(window, &response);
        // What stands behind a window that ends early stays in the request as the harness made it.
        for row in &rows[end..] {
            served
                .rows
                .insert(row["id"].as_str().expect("id").to_owned());
        }
        let (lost, gone) = (lost_turns(&rows, &served), gone_turns(&rows, &served));
        let status = self.seat.as_ref().expect("a client").status().await;
        self.note(&format!(
            "pass at {percent}: boundary={} window_from={} action={} reconcile_pending={} names={} turns={} fired={} no_fire={} summarized={:?} noted={:?} under_summaries={} kept_rows={} model_calls={} state={}",
            declared.0,
            declared.1,
            response["action"],
            response["reconcile_pending"],
            response["boundary"],
            self.turns.len(),
            response["history_summarizer"]["fired"],
            response["history_summarizer"]["no_fire"],
            served.summarized,
            served.noted,
            served.turns.len(),
            served.rows.len(),
            self.root.calls().len(),
            summarizer(&status),
        ));
        // The pass that answers a cut as a revert defers: section 7.10.4 lets it serve the summaries once more. The next
        // one removes each summary behind the declared one.
        let is_pending = response["reconcile_pending"] == true;
        let defers = std::mem::take(&mut self.behind_a_cut) && is_pending;
        let kept = self.reverts_to.take();
        if !lost.is_empty() {
            self.violation(format!(
                "lost: the answer neither keeps nor summarizes the prompts of the turns {lost:?}"
            ));
        }
        if !gone.is_empty() && !defers {
            self.violation(format!(
                "gone: summaries of the answer stand for the turns {gone:?}, which the session does not hold"
            ));
        }
        if is_pending && !defers {
            self.violation("pending: the answer leaves the removal to a later one".to_owned());
        }
        // A request at 95 percent waits for a run, whose summary it can name already.
        if let Some(kept) = kept
            && !is_pending
            && percent < 95
            && response["boundary"] != kept
        {
            self.violation(format!(
                "kept: the answer names {} as the newest summary, and not {kept}",
                response["boundary"]
            ));
        }
        self.reverts_to = (is_pending && !declared.0.is_null()).then_some(declared.0);
        Some(response)
    }

    fn violation(&mut self, what: String) {
        let line = format!("VIOLATION {what}");
        self.note(&line);
        self.violations.push(line);
    }

    async fn restart(&mut self) {
        if let Some(mut fixture) = self.fixture.take() {
            fixture.kill();
        }
        self.seat = None;
        let fixture = self.root.start();
        self.seat = Some(Seat::open(&fixture).await);
        self.fixture = Some(fixture);
    }
}

const WALK_MODES: [&str; 12] = [
    "good", "good", "good", "good", "late 3", "late 8", "garbage", "fail", "twice", "hold", "cut",
    "die",
];

/// A walk of `seed` for `budget`: passes over a session that grows and is cut, a model child that
/// changes its way, the daemon ended and started again, the store's write lock held. Then the
/// faults end, and the session has to fold again. Returns what broke.
async fn walk(seed: u64, budget: Duration, cuts: usize) -> Vec<String> {
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let root = Root::new();
    let fixture = root.start();
    let seat = Seat::open(&fixture).await;
    let mut walk = Walk {
        test: format!("walk-{seed}"),
        started: Instant::now(),
        root,
        fixture: Some(fixture),
        seat: Some(seat),
        turns: Vec::new(),
        branch: 0,
        next_turn: 0,
        boundary: None,
        behind_a_cut: false,
        reverts_to: None,
        capped: false,
        branch_summary: None,
        violations: Vec::new(),
    };
    walk.grow(30 + dice.roll(20));
    let release = walk.root.child().join("release");
    while walk.started.elapsed() < budget {
        match dice.roll(20) {
            0..=6 => {
                walk.grow(dice.roll(3));
                walk.pass(70).await;
            }
            7 | 8 => {
                walk.pass(96).await;
            }
            9 | 10 => {
                let mode = WALK_MODES[dice.roll(WALK_MODES.len() as u64) as usize];
                walk.root.mode(mode);
                walk.note(&format!("the model child: {mode}"));
            }
            11 if cuts == 0 => {}
            11 => {
                let kept = 1 + dice.roll(walk.turns.len() as u64) as usize;
                let turns = 1 + dice.roll(30);
                walk.cut_to_branch(kept, walk.branch + 1, turns);
                if cuts == 2 {
                    // Two passes below the summarizer's threshold: the second removes what the cut took away.
                    walk.pass(50).await;
                    walk.pass(50).await;
                }
            }
            12 => {
                walk.note("the daemon is ended and started again");
                walk.restart().await;
            }
            13 => {
                let seconds = 6 + dice.roll(3);
                let lock = rusqlite::Connection::open(walk.root.store_path()).expect("store opens");
                if lock.execute_batch("BEGIN IMMEDIATE").is_ok() {
                    walk.note(&format!("the store's write lock is held for {seconds} s"));
                    if dice.roll(2) == 0 {
                        walk.pass(70).await;
                    }
                    tokio::time::sleep(Duration::from_secs(seconds)).await;
                    let _ = lock.execute_batch("ROLLBACK");
                }
            }
            14..=16 => tokio::time::sleep(Duration::from_millis(200 + dice.roll(3000))).await,
            17 => {
                walk.note("a rest of 61 s");
                tokio::time::sleep(Duration::from_secs(61)).await;
            }
            _ => {
                if release.exists() {
                    let _ = std::fs::remove_file(&release);
                } else {
                    std::fs::write(&release, "").expect("release");
                }
            }
        }
    }
    // The faults end.
    std::fs::write(&release, "").expect("release");
    walk.root.mode("good");
    walk.note("the faults end");
    let mut folded = false;
    for _ in 0..12 {
        let Some(response) = walk.pass(70).await else {
            tokio::time::sleep(Duration::from_secs(5)).await;
            continue;
        };
        let seat = walk.seat.as_ref().expect("a client");
        seat.run_ended(Duration::from_secs(30)).await;
        let no_fire = response["history_summarizer"]["no_fire"]
            .as_str()
            .unwrap_or("");
        if no_fire.starts_with("trigger_false") {
            folded = true;
            break;
        }
        if response["history_summarizer"]["fired"] != true {
            tokio::time::sleep(REST).await;
        }
    }
    walk.pass(70).await;
    if !folded {
        walk.violation(
            "stuck: behind the faults the session does not fold to its end in twelve passes"
                .to_owned(),
        );
    }
    walk.note(&format!("calls: {}", walk.root.calls().len()));
    if let Some(seat) = walk.seat.take() {
        let _ = seat.client.close().await;
    }
    if let Some(fixture) = walk.fixture.take() {
        let output = fixture.shutdown();
        for line in output
            .stderr
            .lines()
            .filter(|line| line.contains("panicked"))
        {
            walk.violation(format!(
                "panic: {}",
                line.chars().take(300).collect::<String>()
            ));
        }
    }
    walk.violations
}

/// The walks of `FOLD_FAULTS_WALK_SEEDS` seeds from `FOLD_FAULTS_WALK_FIRST_SEED` on, each for `FOLD_FAULTS_WALK_SECONDS`.
/// `FOLD_FAULTS_WALK_CUTS` is 0 for a session that is never cut, 1 for cuts as they come, and 2 for cuts with
/// two passes below the summarizer's threshold behind each.
#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
#[ignore = "as long as FOLD_FAULTS_WALK_SECONDS says, and the rests behind it"]
async fn walks_of_faults_lose_no_message_and_end_in_a_folded_session() {
    let first = env_count("FOLD_FAULTS_WALK_FIRST_SEED", 1) as u64;
    let seeds = env_count("FOLD_FAULTS_WALK_SEEDS", 2) as u64;
    let budget = Duration::from_secs(env_count("FOLD_FAULTS_WALK_SECONDS", 60) as u64);
    let cuts = env_count("FOLD_FAULTS_WALK_CUTS", 1);
    let walks: Vec<_> = (first..first + seeds)
        .map(|seed| tokio::spawn(async move { (seed, walk(seed, budget, cuts).await) }))
        .collect();
    let mut broken = Vec::new();
    for walk in walks {
        let (seed, violations) = walk.await.expect("the walk ends");
        if !violations.is_empty() {
            broken.push(format!("seed {seed}: {violations:#?}"));
        }
    }
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

/// A document with words around it, as a model writes one that was asked for a document alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_document_with_words_around_it() {
    for mode in ["fenced", "preamble", "trailing", "thinking"] {
        let (stored, segments, calls, _) = wrong_ranges(mode).await;
        assert!(stored, "{mode}: the document is stored");
        assert_eq!(segments.last().copied(), Some(shown(&calls)), "{mode}");
    }
}

/// A model child that answers with no text for `FOLD_FAULTS_HOUR_ROUNDS` passes, one behind each rest. The
/// record tells the calls of the model and the notes by the minute.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "a minute a pass, as many as FOLD_FAULTS_HOUR_ROUNDS says"]
async fn passes_under_answers_of_no_text() {
    let (test, started) = ("hour-empty", Instant::now());
    let root = Root::new();
    let fixture = root.start();
    let mut seat = Seat::open(&fixture).await;
    let rows = session_rows(env_count("FOLD_FAULTS_HOUR_TURNS", 120));
    root.mode("empty");
    let rounds = env_count("FOLD_FAULTS_HOUR_ROUNDS", 2);
    let faulted = passes_behind_rests(test, started, &root, &mut seat, &rows, rounds, false).await;
    record(
        test,
        started,
        &format!(
            "under the fault for {} s: model_calls={} noted={:?} summarized={:?}",
            started.elapsed().as_secs(),
            root.calls().len(),
            faulted.noted,
            faulted.summarized
        ),
    );
    record(test, started, &format!("calls: {:?}", root.calls()));
    seat.close().await;
    fixture.shutdown();
    record(
        test,
        started,
        &format!("stored segments: {:?}", stored_ranges(&root)),
    );
}

/// Threads that keep the processors busy, as a build beside the daemon does. They end with this value, behind a panic too.
struct Load {
    done: std::sync::Arc<std::sync::atomic::AtomicBool>,
    threads: Vec<std::thread::JoinHandle<()>>,
}

impl Load {
    fn of(threads: usize) -> Self {
        let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let threads = (0..threads)
            .map(|_| {
                let done = std::sync::Arc::clone(&done);
                std::thread::spawn(move || {
                    while !done.load(std::sync::atomic::Ordering::Relaxed) {
                        std::hint::spin_loop();
                    }
                })
            })
            .collect();
        Self { done, threads }
    }
}

impl Drop for Load {
    fn drop(&mut self) {
        self.done.store(true, std::sync::atomic::Ordering::Relaxed);
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

/// The daemon's own client, on a real host, waits for a run that the model never answers. A wait of the producer has two
/// timers of one length, that of the client's request and one around it. Two things are asked here:
///
/// - The client's timer alone ends a request with `deadline_expired`, and not as an answer of the host. By these two the
///   producer knows it, and its own test (`an_attempt_whose_own_request_expires_first_reports_timed_out`) gives it such an
///   end in the place of a client.
/// - A wait of the producer that meets its limit, and the second look behind it, are told as an overrun. Which of the two
///   timers ended them does not show here. With `FOLD_FAULTS_LIMIT_BUSY` threads that spin and more
///   `FOLD_FAULTS_LIMIT_ROUNDS` either comes first now and then.
///
/// What the daemon stores of such an end is asked in `history_summarizer.rs`
/// (`a_run_that_met_its_limit_is_counted_where_the_second_look_fails`), and how much less text the next run is sent in
/// `history_summarizer_chunk.rs`. The limit is a tenth of a second in the place of ten minutes, and of the one minute of
/// the second look.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_wait_that_meets_its_limit_is_told_as_an_overrun_on_a_real_host() {
    use daemon::history_summarizer::{ChunkFault, chunk_fault};
    use daemon::history_summarizer_producer::{
        HistorySummarizerProducer, HistorySummarizerProducerConfig, HistorySummarizerProducerError,
        OwnConnection,
    };

    let root = Root::new();
    let fixture = root.start();
    let limit = Duration::from_millis(env_count("FOLD_FAULTS_LIMIT_MS", 100) as u64);
    let rounds = env_count("FOLD_FAULTS_LIMIT_ROUNDS", 3);
    let _load = Load::of(env_count("FOLD_FAULTS_LIMIT_BUSY", 0));
    let mut others = Vec::new();
    for round in 0..rounds {
        assert_eq!(
            fixture.control(round as u64 + 1, "block-next-call")["ok"],
            true
        );
        let config = HistorySummarizerProducerConfig {
            await_timeout: limit,
            ..HistorySummarizerProducerConfig::new(root.dir.path().join("project"), "pi")
        };
        let runner = config.module_id.clone();
        let own = OwnConnection::new(fixture.connection_file());
        let mut producer = HistorySummarizerProducer::connect_over(config, own)
            .await
            .expect("the producer connects");
        let session = format!("eidnara-history_summarizer:time-limit:{round}");
        let run = producer
            .start(
                &session,
                "system",
                "a prompt that no model answers",
                "test/model",
            )
            .await
            .expect("the run starts");
        if round == 0 {
            let expired = expired_subscription(&fixture, &root, runner, &session, limit).await;
            assert_eq!(expired.code(), "deadline_expired", "{expired}");
            assert_ne!(expired.outcome(), SendOutcome::Terminal, "{expired}");
        }
        let first = producer
            .await_output(&run.run_id)
            .await
            .expect_err("the model never answers");
        let (ended, fault) = match first {
            HistorySummarizerProducerError::TimedOut => {
                let second = producer
                    .redrain_output_with_timeout(&run.run_id, limit)
                    .await
                    .expect_err("the model never answers");
                (format!("TimedOut, then: {second}"), chunk_fault(&second))
            }
            first => (format!("{first}"), chunk_fault(&first)),
        };
        let _ = producer.cancel(&run.run_id).await;
        let _ = producer.close().await;
        println!("LIMIT round {round}: fault={fault:?} ended by: {ended}");
        if fault != Some(ChunkFault::Overran) {
            others.push(format!("round {round}: {fault:?} for: {ended}"));
        }
    }
    fixture.shutdown();
    assert!(
        others.is_empty(),
        "{} of {rounds} waits that met their limit are told as something else than an overrun: {others:#?}",
        others.len()
    );
}

/// How the client ends a subscription to the running `session` that no answer ends within `limit`, with no other timer
/// around it.
async fn expired_subscription(
    fixture: &FixtureProcess,
    root: &Root,
    runner: String,
    session: &str,
    limit: Duration,
) -> CallError {
    let client = fixture.client().await;
    let target = RouteTarget {
        module_id: runner,
        kind: TargetKind::ManagementSurface,
    };
    let route = client
        .open_route(target, identity(root.dir.path(), "pi", session))
        .await
        .expect("the route opens");
    let body = json!({"method": "session.subscribe", "params": {"from": "start"}});
    let options = RequestOptions {
        timeout: limit,
        ..RequestOptions::default()
    };
    let mut stream = client
        .request_stream(route, body.to_string().into_bytes(), options)
        .await
        .expect("the request is sent");
    let expired = loop {
        match stream.next().await {
            Ok(Some(_)) => {}
            Ok(None) => panic!("the run goes on, and its subscription ended"),
            Err(error) => break error,
        }
    };
    drop(stream);
    client.close().await.expect("client closes");
    expired
}

/// A walk that begins with a session of `turns` turns and a model child that answers.
async fn begun_walk(test: &str, turns: u64) -> Walk {
    let root = Root::new();
    let fixture = root.start();
    let seat = Seat::open(&fixture).await;
    let mut walk = Walk {
        test: test.to_owned(),
        started: Instant::now(),
        root,
        fixture: Some(fixture),
        seat: Some(seat),
        turns: Vec::new(),
        branch: 0,
        next_turn: 0,
        boundary: None,
        behind_a_cut: false,
        reverts_to: None,
        capped: false,
        branch_summary: None,
        violations: Vec::new(),
    };
    walk.grow(turns);
    walk
}

impl Walk {
    /// One pass at `percent`, and the end of the run that it began.
    async fn pass_and_run(&mut self, percent: u64) -> Value {
        let response = self.pass(percent).await.expect("an answer");
        let seat = self.seat.as_ref().expect("a client");
        assert!(
            seat.run_ended(Duration::from_secs(30)).await,
            "{}: the run does not end",
            self.test
        );
        response
    }

    /// Passes at `percent` until nothing is left to fold, each behind the end of the run before it. The last answer names
    /// the summary that is in use then.
    async fn fold_to_the_end(&mut self, percent: u64) {
        let mut no_fire = Value::Null;
        for _ in 0..48 {
            let response = self.pass_and_run(percent).await;
            no_fire = response["history_summarizer"]["no_fire"].clone();
            if no_fire
                .as_str()
                .is_some_and(|reason| reason.starts_with("trigger_false"))
            {
                assert!(
                    response["boundary"]["mid"].is_string(),
                    "{}: no summary is in use: {}",
                    self.test,
                    brief(&response)
                );
                return;
            }
        }
        panic!(
            "{}: the session does not fold to its end: {no_fire}",
            self.test
        );
    }

    /// `turns` turns that the user works on with, each with its pass at `percent`.
    async fn work_on(&mut self, turns: usize, percent: u64) {
        for _ in 0..turns {
            self.grow(1);
            self.pass_and_run(percent).await;
        }
    }

    /// Puts the session on another branch, which holds `turns`; what the user writes from here on is of `branch`. The next
    /// answer may defer.
    fn switch(&mut self, turns: Vec<usize>, branch: usize) {
        self.turns = turns;
        self.branch = branch;
        self.next_turn = 0;
        self.behind_a_cut = true;
        self.reverts_to = None;
    }

    /// The cut: the first `kept` turns stay, and `turns` turns of the branch `branch` follow them.
    fn cut_to_branch(&mut self, kept: usize, branch: usize, turns: u64) {
        self.switch(self.turns[..kept].to_vec(), branch);
        self.grow(turns);
        self.note(&format!(
            "cut: {kept} turns kept, {turns} turns of branch {branch} behind them"
        ));
    }

    /// Asserts that a switch left something to remove: the summary that the last answer named ends on a message that the
    /// session no longer holds. An older one that ends on a message of both branches stands where `is_shared` says so.
    async fn assert_left_a_summary(&self, is_shared: bool) {
        let rows = self.rows();
        let newest = self.boundary.clone().unwrap_or_default();
        assert!(
            newest["mid"].is_string() && rows.iter().all(|row| row["id"] != newest["mid"]),
            "{}: the switch left no summary behind: {newest}",
            self.test
        );
        let (shared, _) = self.discover(&rows).await.expect("a page of summaries");
        assert_eq!(!shared.is_null(), is_shared, "{}: {shared}", self.test);
    }

    async fn end(mut self) -> Vec<String> {
        if let Some(seat) = self.seat.take() {
            let _ = seat.client.close().await;
        }
        if let Some(fixture) = self.fixture.take() {
            fixture.shutdown();
        }
        self.violations
    }
}

/// The user goes back into the folded part of a session and the session goes on from there with
/// more messages than its newest summary stood for, as when a return to a long branch follows an
/// edit of an early prompt, or as when the daemon was away while the user worked on. The plugin
/// finds its boundary gone and declares the newest summary whose end message it still holds
/// (section 7.10.2); the daemon answers that pass as a revert and is to remove the history behind
/// that summary in a later pass (section 7.10.4). No model is at fault here: the model child
/// answers each run at once.
async fn cut_inside_summaries(test: &str, percent: u64) -> Vec<String> {
    let mut walk = begun_walk(test, 40).await;
    walk.fold_to_the_end(70).await;
    walk.cut_to_branch(30, 1, 20);
    walk.assert_left_a_summary(true).await;
    for _ in 0..4 {
        walk.pass_and_run(percent).await;
    }
    walk.end().await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_session_that_was_cut_inside_its_summaries_and_went_on_loses_no_prompt() {
    // The pass behind the cut begins no run. The next one removes the summaries of what is gone, and begins one where
    // the session stands above the summarizer's threshold.
    for (test, percent) in [
        ("cut-inside-summaries-quiet", 50),
        ("cut-inside-summaries", 70),
    ] {
        let broken = cut_inside_summaries(test, percent).await;
        assert!(
            broken.is_empty(),
            "{test}, at {percent} percent: {broken:#?}"
        );
    }
}

/// The flow that D78 names, pass by pass: a session of 60 turns is folded, the user edits the prompt
/// of its turn 20 and works on from there for 30 turns, each with a pass, so that branch is folded
/// too, and then returns to the first branch. The plugin's boundary is a message of the branch that
/// the user left, so it declares the newest summary whose end message the first branch holds.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_edit_of_an_early_prompt_and_a_return_lose_no_prompt() {
    let mut walk = begun_walk("edit-and-return", 60).await;
    walk.fold_to_the_end(70).await;
    let first_branch = walk.turns.clone();
    walk.cut_to_branch(20, 1, 0);
    walk.assert_left_a_summary(true).await;
    walk.work_on(30, 70).await;
    walk.fold_to_the_end(70).await;
    walk.switch(first_branch, 2);
    walk.note("the return to the first branch");
    walk.assert_left_a_summary(true).await;
    for _ in 0..4 {
        walk.pass_and_run(70).await;
    }
    let broken = walk.end().await;
    assert!(
        broken.is_empty(),
        "behind an edit or the return from it the session's requests leave prompts out or hold summaries of the branch that the user left: {broken:#?}"
    );
}

/// Between the pass that answers a cut as a revert and the pass that removes the summaries of what
/// is gone, the daemon is ended and started again, the store refuses a pass, or the user cuts once
/// more. Each pass is below the summarizer's threshold, so no run begins behind the cut.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_fault_between_the_two_passes_behind_a_cut_loses_no_prompt() {
    // The daemon is ended behind the deferring pass.
    let mut walk = begun_walk("cut-then-daemon-ended", 40).await;
    walk.fold_to_the_end(70).await;
    walk.cut_to_branch(30, 1, 20);
    walk.assert_left_a_summary(true).await;
    walk.pass(50).await.expect("an answer");
    walk.restart().await;
    for _ in 0..3 {
        walk.pass(50).await.expect("an answer");
    }
    let broken = walk.end().await;
    assert!(
        broken.is_empty(),
        "the daemon ended between the two passes: {broken:#?}"
    );

    // The store refuses the pass that is to remove the summaries.
    let mut walk = begun_walk("cut-then-store-locked", 40).await;
    walk.fold_to_the_end(70).await;
    walk.cut_to_branch(30, 1, 20);
    walk.assert_left_a_summary(true).await;
    walk.pass(50).await.expect("an answer");
    let lock = rusqlite::Connection::open(walk.root.store_path()).expect("store opens");
    lock.execute_batch("BEGIN IMMEDIATE")
        .expect("the write lock");
    let answer = walk.pass(50).await;
    lock.execute_batch("ROLLBACK")
        .expect("the lock is given up");
    drop(lock);
    assert!(answer.is_none(), "the pass under the lock was answered");
    for _ in 0..3 {
        walk.pass(50).await.expect("an answer");
    }
    let broken = walk.end().await;
    assert!(
        broken.is_empty(),
        "the store refused the pass between the two: {broken:#?}"
    );

    // The user cuts once more, further back, behind the deferring pass.
    let mut walk = begun_walk("cut-then-cut", 40).await;
    walk.fold_to_the_end(70).await;
    walk.cut_to_branch(30, 1, 20);
    walk.assert_left_a_summary(true).await;
    walk.pass(50).await.expect("an answer");
    walk.cut_to_branch(10, 2, 25);
    for _ in 0..4 {
        walk.pass(50).await.expect("an answer");
    }
    let broken = walk.end().await;
    assert!(
        broken.is_empty(),
        "a second cut between the two passes: {broken:#?}"
    );
}

/// The cut comes behind a summary that is stored and that no pass has served yet: the run that
/// wrote it ended, and the user went back before the next request.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cut_inside_a_summary_that_no_pass_has_served_loses_no_prompt() {
    let mut walk = begun_walk("cut-inside-unserved-summary", 40).await;
    // Two passes: the first begins the run for the messages 1-69, the second serves its summary
    // and begins the run for 70-133, whose summary is stored and served by no pass.
    for _ in 0..2 {
        let response = walk.pass_and_run(70).await;
        assert_eq!(
            response["history_summarizer"]["fired"],
            true,
            "{}",
            brief(&response)
        );
    }
    walk.cut_to_branch(30, 1, 20);
    for _ in 0..4 {
        walk.pass_and_run(70).await;
    }
    let broken = walk.end().await;
    assert!(
        broken.is_empty(),
        "behind a cut inside a summary that no pass had served, the session's requests leave prompts out or hold summaries of messages that are gone: {broken:#?}"
    );
}

/// A document of eight million bytes, one with a segment for each presented line, and one with
/// control characters in its text: the first ends its run as the host's failure and is not
/// stored, the others are stored over the messages that the child was shown.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_document_of_an_odd_size_or_text() {
    let (stored, _, calls, failure) = wrong_ranges("huge 8000000").await;
    assert!(
        !stored && calls.len() >= 2 && failure.is_some(),
        "a document of eight million bytes: stored={stored} failure={failure:?} calls={calls:?}"
    );
    for mode in ["huge 200000", "each", "control"] {
        let (stored, segments, calls, _) = wrong_ranges(mode).await;
        let (first, last) = shown(&calls);
        let behind: Vec<(u64, u64)> = segments
            .iter()
            .copied()
            .filter(|(start, _)| *start >= first)
            .collect();
        assert!(stored, "{mode}: the document is stored");
        assert_eq!(behind.first().map(|range| range.0), Some(first), "{mode}");
        assert!(
            behind.windows(2).all(|pair| pair[0].1 + 1 == pair[1].0),
            "{mode}: {behind:?}"
        );
        assert!(
            behind.last().is_some_and(|range| range.1 <= last),
            "{mode}: {behind:?}"
        );
    }
}

/// How often the pass behind a cut begins a run. A session of 40 turns is folded (its summaries
/// stand for the messages 1-133), the user goes back to turn 30, and `more` turns of another
/// branch stand behind the cut when the first pass comes, at `percent` of the model's window. The
/// record holds a line for each cell: whether that pass began a run, and how many turns' prompts
/// the fourth pass behind the cut has lost.
///
/// At `d3d265ab7` on one host the pass began a run in 19 of the 56 cells: never with 1 or 4
/// turns more, at 85 and 96 percent with 8, 10 and 11 turns more, from 70 percent on with 12, and
/// from 64 percent on with 14 and 20. Each session whose pass began a run had lost four turns.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "a measurement of 56 sessions: it asserts nothing"]
async fn measure_when_the_pass_behind_a_cut_begins_a_run() {
    let started = Instant::now();
    for more in [1_u64, 4, 8, 10, 11, 12, 14, 20] {
        for percent in [50_u64, 60, 64, 66, 70, 85, 96] {
            let mut walk = begun_walk(&format!("grid-{more}-{percent}"), 40).await;
            walk.fold_to_the_end(70).await;
            walk.cut_to_branch(30, 1, more);
            let first = walk.pass_and_run(percent).await;
            let fired = first["history_summarizer"]["fired"] == true;
            let no_fire = first["history_summarizer"]["no_fire"].clone();
            for _ in 0..3 {
                walk.pass_and_run(percent).await;
            }
            let lost = walk
                .violations
                .iter()
                .rev()
                .find(|line| line.contains("VIOLATION lost"))
                .cloned();
            record(
                "grid",
                started,
                &format!(
                    "more={more} percent={percent} messages_behind_133={} fired={fired} no_fire={no_fire} lost={lost:?}",
                    120 + 4 * more as i64 - 133
                ),
            );
            walk.end().await;
        }
    }
}

/// The same question for the flow of an edit and a return: a first branch of 60 turns is folded,
/// the user edits the prompt of turn 20 and works on for `edited` turns, each with its pass, and
/// returns. The record holds a line for each length of the edited branch: how many messages of
/// the first branch stand behind the newest summary's number at the return, whether the pass
/// behind the return began a run, and how many turns' prompts the fourth pass behind it has lost.
///
/// At `d3d265ab7` on one host the pass began a run for 6 of the 8 lengths (2, 10, 20, 26, 30
/// and 34 turns), and the session lost 5, 15, 18, 24 and 27 turns for the lengths 10 to 34.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "a measurement of 8 sessions: it asserts nothing"]
async fn measure_when_the_pass_behind_a_return_begins_a_run() {
    let started = Instant::now();
    for edited in [2, 10, 20, 26, 30, 34, 38, 44] {
        let mut walk = begun_walk(&format!("return-{edited}"), 60).await;
        walk.fold_to_the_end(70).await;
        let first_branch = walk.turns.clone();
        walk.cut_to_branch(20, 1, 0);
        walk.work_on(edited, 70).await;
        walk.fold_to_the_end(70).await;
        let newest = stored_end(&walk).await;
        let before = walk.violations.len();
        walk.switch(first_branch, 2);
        let first = walk.pass_and_run(70).await;
        let fired = first["history_summarizer"]["fired"] == true;
        for _ in 0..3 {
            walk.pass_and_run(70).await;
        }
        let lost = walk.violations[before..]
            .iter()
            .rev()
            .find(|line| line.contains("VIOLATION lost"))
            .map(|line| line.matches(',').count() + 1);
        record(
            "return",
            started,
            &format!(
                "edited_turns={edited} newest_summary_ends_at={newest} messages_behind_it={} fired={fired} no_fire={} turns_lost={lost:?}",
                240 - newest as i64,
                first["history_summarizer"]["no_fire"]
            ),
        );
        walk.end().await;
    }
}

/// The number that the newest summary the daemon names ends on, by `transform.boundary` and the
/// place of its message in the session.
async fn stored_end(walk: &Walk) -> usize {
    let rows = walk.rows();
    match walk.discover(&rows).await {
        Some((anchor, index)) if !anchor.is_null() => index + 1,
        _ => 0,
    }
}

/// The same with the session's first summary: one pass begins the run for the messages 1-69, its
/// summary is stored and served by no pass, and the user goes back to turn 10, inside it, and on
/// for 30 turns of another branch. The plugin knows of no boundary and sends `null`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cut_inside_the_first_summary_that_no_pass_has_served_loses_no_prompt() {
    let mut walk = begun_walk("cut-inside-unserved-first-summary", 40).await;
    let response = walk.pass_and_run(70).await;
    assert_eq!(
        response["history_summarizer"]["fired"],
        true,
        "{}",
        brief(&response)
    );
    walk.cut_to_branch(10, 1, 30);
    for _ in 0..4 {
        walk.pass_and_run(70).await;
    }
    let broken = walk.end().await;
    assert!(
        broken.is_empty(),
        "behind a cut inside the first summary, which no pass had served, the session's requests leave prompts out or hold summaries of messages that are gone: {broken:#?}"
    );
}

/// A cut inside the session's first summary, which has been served: the plugin holds no summary's
/// end message any more and sends `null`, and the daemon begins the session anew.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cut_inside_the_first_summary_loses_no_prompt() {
    let mut walk = begun_walk("cut-inside-first-summary", 40).await;
    walk.fold_to_the_end(70).await;
    walk.cut_to_branch(10, 1, 30);
    walk.assert_left_a_summary(false).await;
    for _ in 0..5 {
        walk.pass_and_run(70).await;
    }
    let broken = walk.end().await;
    assert!(
        broken.is_empty(),
        "behind a cut inside the first summary the session's requests leave prompts out or hold summaries of messages that are gone: {broken:#?}"
    );
}

/// The same question where the branch behind the cut is long: a session of 40 turns is folded, cut
/// at turn 30, and `more` turns of another branch stand behind the cut, at `percent` of the
/// window. From 800 blocks on (five a turn here) a window is at the daemon's cap, where a run
/// begins whatever the pressure (section 7.10.4).
///
/// At `d3d265ab7` on one host the pass began no run with 120 turns more (a window of some
/// 665 blocks) at 10 or 50 percent, one at 50 percent alone with 150 turns more (815 blocks), and
/// one at 10 and at 50 percent with 160 and 200 turns more. Each session whose pass began a run
/// had lost four turns.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "a measurement of 8 sessions: it asserts nothing"]
async fn measure_when_the_pass_behind_a_cut_to_a_long_branch_begins_a_run() {
    let started = Instant::now();
    for more in [120_u64, 150, 160, 200] {
        for percent in [10_u64, 50] {
            let mut walk = begun_walk(&format!("long-{more}-{percent}"), 40).await;
            walk.fold_to_the_end(70).await;
            walk.cut_to_branch(30, 1, more);
            let first = walk.pass_and_run(percent).await;
            let fired = first["history_summarizer"]["fired"] == true;
            let no_fire = first["history_summarizer"]["no_fire"].clone();
            for _ in 0..3 {
                walk.pass_and_run(percent).await;
            }
            let lost = walk
                .violations
                .iter()
                .rev()
                .find(|line| line.contains("VIOLATION lost"))
                .cloned();
            record(
                "long",
                started,
                &format!(
                    "more={more} percent={percent} window_blocks={} fired={fired} no_fire={no_fire} lost={lost:?}",
                    (30 - 17 + more) * 5
                ),
            );
            walk.end().await;
        }
    }
}

/// Where a window that starts at `from` ends as a plugin ends it: at the row that reaches 800
/// blocks, and behind the results of that row's tool calls (section 7.10.3). A prompt, a result and
/// an answer are one block each here, and a message that calls a tool is two.
fn capped_end(rows: &[Value], from: usize) -> usize {
    let mut blocks = 0;
    for (place, row) in rows.iter().enumerate().skip(from) {
        blocks += match row["message"]["content"].as_array() {
            Some(parts) if row["message"]["role"] == "assistant" => parts.len(),
            _ => 1,
        };
        if blocks >= 800 {
            let mut end = place + 1;
            while end < rows.len() && rows[end]["message"]["role"] == "toolResult" {
                end += 1;
            }
            return end;
        }
    }
    rows.len()
}

/// The row that Pi's tree view writes where the user asks for a summary of the branch that is left:
/// a `branch_summary` entry, which the plugin sends under a reserved id (section 7.10.3).
fn branch_summary_row(entry: &str, from: &str) -> Value {
    json!({
        "id": format!("eidnara:branchSummary:{entry}"),
        "message": {
            "role": "branchSummary",
            "summary": "The branch that was left updated more handlers and kept their interfaces.",
            "fromId": from,
            "timestamp": 1_700_000_900_000_u64,
        }
    })
}

/// A cut inside the summaries that Pi's tree view makes within one branch: the user selects the
/// answer of turn 29 of a folded session of 40 turns, with or without a summary of the branch that
/// is left, and works on from there, a pass a turn.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cut_by_the_tree_view_inside_one_branch_loses_no_prompt() {
    for summarized in [false, true] {
        let name = format!("tree-view-one-branch-{summarized}");
        let mut walk = begun_walk(&name, 40).await;
        walk.fold_to_the_end(70).await;
        walk.cut_to_branch(30, 1, 0);
        walk.assert_left_a_summary(true).await;
        if summarized {
            walk.branch_summary = Some((30, branch_summary_row("tree-1", "t39-reply")));
        }
        walk.note("the tree view: the answer of turn 29 is selected");
        walk.pass_and_run(70).await;
        walk.work_on(14, 70).await;
        walk.fold_to_the_end(70).await;
        let broken = walk.end().await;
        assert!(broken.is_empty(), "{name}: {broken:#?}");
    }
}

/// The return of `an_edit_of_an_early_prompt_and_a_return_lose_no_prompt` made by Pi's tree view:
/// the user selects the last answer of the first branch, with or without a summary of the branch
/// that is left, and works on.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_return_by_the_tree_view_loses_no_prompt() {
    let mut failed = Vec::new();
    for summarized in [false, true] {
        let name = format!("tree-view-return-{summarized}");
        let mut walk = begun_walk(&name, 60).await;
        walk.fold_to_the_end(70).await;
        let first_branch = walk.turns.clone();
        walk.cut_to_branch(20, 1, 0);
        walk.assert_left_a_summary(true).await;
        walk.work_on(30, 70).await;
        walk.fold_to_the_end(70).await;
        walk.switch(first_branch, 2);
        walk.assert_left_a_summary(true).await;
        if summarized {
            walk.branch_summary = Some((60, branch_summary_row("tree-2", "t1029-reply")));
        }
        walk.note("the tree view: the last answer of the first branch is selected");
        walk.pass_and_run(70).await;
        walk.work_on(3, 70).await;
        let broken = walk.end().await;
        if !broken.is_empty() {
            failed.push(format!("{name}: {broken:#?}"));
        }
    }
    assert!(
        failed.is_empty(),
        "behind a return by the tree view the session's requests leave prompts out and hold summaries of the branch that the user left: {failed:#?}"
    );
}

/// The same return in a session whose window ends early: a first branch of 240 turns, so that a
/// window from an early summary's end passes the cap of 800 blocks, sent as a plugin sends it
/// (`suffix_follows`, and the whole session behind `boundary_unknown`).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_return_in_a_session_whose_window_ends_early_loses_no_prompt() {
    let mut walk = begun_walk("return-window-ends-early", 240).await;
    walk.capped = true;
    walk.fold_to_the_end(70).await;
    let first_branch = walk.turns.clone();
    // The first summary of so long a session ends far behind turn 20, so the edited branch begins without one.
    walk.cut_to_branch(20, 1, 0);
    walk.assert_left_a_summary(false).await;
    walk.work_on(30, 70).await;
    walk.fold_to_the_end(70).await;
    walk.switch(first_branch, 2);
    walk.note("the return to the first branch");
    // The edited branch's own first one ends within the twenty turns that both hold.
    walk.assert_left_a_summary(true).await;
    walk.pass_and_run(70).await;
    walk.work_on(3, 70).await;
    let broken = walk.end().await;
    assert!(
        broken.is_empty(),
        "in a session whose window ends early, the requests behind an edit or the return from it leave prompts out or hold summaries of the branch that the user left: {broken:#?}"
    );
}

/// The threads of process `pid` that carry the name of a ring client's bridge (`host-ring-client`,
/// which the kernel cuts to fifteen bytes). The daemon's own connection is the one client that
/// runs inside the daemon's process, so each such thread is a bridge of that connection.
#[cfg(target_os = "linux")]
fn bridge_threads(pid: u32) -> Vec<u32> {
    let mut found = Vec::new();
    let Ok(tasks) = std::fs::read_dir(format!("/proc/{pid}/task")) else {
        return found;
    };
    for task in tasks.flatten() {
        let name = std::fs::read_to_string(task.path().join("comm")).unwrap_or_default();
        if name.trim() == "host-ring-clien"
            && let Some(thread) = task.file_name().to_str().and_then(|id| id.parse().ok())
        {
            found.push(thread);
        }
    }
    found.sort_unstable();
    found
}

/// Ends the bridge of the daemon's own connection from outside: `strace` answers the bridge
/// thread's wait with "nothing ready" and its next look at the setup socket with "end of file",
/// which is what the bridge reads where the host has closed the connection. Returns whether the
/// bridge thread is gone.
#[cfg(target_os = "linux")]
fn cut_the_daemons_connection(fixture: &FixtureProcess, record: &Path) -> bool {
    let threads = bridge_threads(fixture.pid());
    assert_eq!(
        threads.len(),
        1,
        "one bridge of the daemon's own connection: {threads:?}"
    );
    let mut strace = std::process::Command::new("strace")
        .args(["-p", &threads[0].to_string(), "-o"])
        .arg(record)
        .args([
            "-e",
            "trace=ppoll,recvfrom",
            "-e",
            "inject=ppoll:retval=0",
            "-e",
            "inject=recvfrom:retval=0",
        ])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("strace starts");
    // The one thread it traces ends with the bridge, and strace with it.
    let began = Instant::now();
    while strace.try_wait().expect("strace's status").is_none() {
        if began.elapsed() > Duration::from_secs(15) {
            let _ = strace.kill();
            let _ = strace.wait();
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    !bridge_threads(fixture.pid()).contains(&threads[0])
}

/// The daemon's one connection to its own host is cut while the model child of a fold works. The
/// firing fails at once and asks the host to cancel its run, as every failed wait for an output
/// does, and the model child of a run that was cancelled is ended. The record tells how the run
/// stands behind the cut, whether the child still works five seconds later, and, with
/// `FOLD_FAULTS_CUT_WATCH_S` set, what the pass behind the rest begins beside it and when the
/// first child ends. Then the child answers a whole document and the session folds.
#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_daemons_connection_is_cut_while_the_model_child_works() {
    let (test, started) = ("connection-cut", Instant::now());
    let root = Root::new();
    let rows = session_rows(40);
    root.mode("hold");
    let fixture = root.start();
    let mut seat = Seat::open(&fixture).await;
    held_pass(test, started, &root, &mut seat, &rows, 70).await;
    child_called(&root, 1).await;
    let first_call = root.calls().pop().expect("a call");
    let first = first_call.rsplit(' ').next().expect("pid").to_owned();
    record(
        test,
        started,
        &format!(
            "the child works: call {first_call}; run_alive={} state={}",
            seat.run_alive().await,
            summarizer(&seat.status().await)
        ),
    );
    let cut = cut_the_daemons_connection(&fixture, &root.dir.path().join("strace-cut.txt"));
    let cut_at = Instant::now();
    assert!(
        seat.run_ended(Duration::from_secs(10)).await,
        "the firing ends behind the cut"
    );
    record(
        test,
        started,
        &format!(
            "cut={cut}: run_alive=false {:?} behind the cut; model_calls={} state={}",
            cut_at.elapsed(),
            root.calls().len(),
            summarizer(&seat.status().await)
        ),
    );
    tokio::time::sleep(Duration::from_secs(5)).await;
    let works_on = alive(&first);
    record(
        test,
        started,
        &format!("five seconds behind the failed firing: child {first} alive={works_on}"),
    );
    let watch = Duration::from_secs(env_count("FOLD_FAULTS_CUT_WATCH_S", 0) as u64);
    if !watch.is_zero() {
        // The rest of the failed run passes, and the next pass asks about the same messages.
        tokio::time::sleep(REST).await;
        held_pass(test, started, &root, &mut seat, &rows, 70).await;
        child_called(&root, 2).await;
        let second_call = root.calls().pop().expect("a call");
        let second = second_call.rsplit(' ').next().expect("pid").to_owned();
        record(
            test,
            started,
            &format!(
                "behind the rest: call {second_call}; child {first} alive={} beside child {second} alive={}",
                alive(&first),
                alive(&second)
            ),
        );
        while alive(&first) && cut_at.elapsed() < watch {
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
        record(
            test,
            started,
            &format!(
                "{:?} behind the cut: child {first} alive={}, child {second} alive={}; state={}",
                cut_at.elapsed(),
                alive(&first),
                alive(&second),
                summarizer(&seat.status().await)
            ),
        );
    }
    std::fs::write(root.child().join("release"), "").expect("release");
    root.mode("good");
    settled(test, started, &root, &seat, Duration::from_secs(30)).await;
    let healed = passes_behind_rests(test, started, &root, &mut seat, &rows, 2, false).await;
    record(
        test,
        started,
        &format!(
            "behind the fault: summarized={:?} noted={:?}",
            healed.summarized, healed.noted
        ),
    );
    record(test, started, &format!("calls: {:?}", root.calls()));
    seat.close().await;
    let output = fixture.shutdown();
    for line in output
        .stderr
        .lines()
        .filter(|line| line.contains("history_summarizer firing"))
    {
        record(
            test,
            started,
            &format!("log: {}", line.chars().take(330).collect::<String>()),
        );
    }
    assert!(
        !works_on,
        "the firing failed behind the cut and its cancel did not reach the host: the model child of the failed run still worked five seconds later"
    );
}

/// The daemon's process is stopped for three seconds around the moment at which a firing dials
/// the daemon's own connection: a stop begins 150 to 260 milliseconds (`FOLD_FAULTS_STOP_FROM_MS`,
/// `FOLD_FAULTS_STOP_TO_MS`, every `FOLD_FAULTS_STOP_STEP_MS`) after a pass that fires is
/// sent, on a daemon of its own for each delay. A run waits two seconds for its connection
/// (`docs/DECISIONS.md`, D52), and the stop is longer. The record tells, for each delay, how
/// the firing stands once the daemon runs again and how many calls of the model it made.
#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stop_of_the_daemon_that_falls_into_a_firings_dial() {
    let (test, started) = ("stop-in-dial", Instant::now());
    let rows = session_rows(40);
    let mut ended_at_the_dial = Vec::new();
    let from = env_count("FOLD_FAULTS_STOP_FROM_MS", 150) as u64;
    let to = env_count("FOLD_FAULTS_STOP_TO_MS", 260) as u64;
    let step = env_count("FOLD_FAULTS_STOP_STEP_MS", 10);
    // A stop of `FOLD_FAULTS_STOP_MS` (3,000) milliseconds; one of 1,000 is the control.
    let stop = Duration::from_millis(env_count("FOLD_FAULTS_STOP_MS", 3_000) as u64);
    for delay in (from..=to).step_by(step) {
        let root = Root::new();
        let fixture = root.start();
        let mut seat = Seat::open(&fixture).await;
        let pid = fixture.pid().to_string();
        let stopper = std::thread::spawn(move || {
            let signal = |name: &str| {
                let _ = std::process::Command::new("kill")
                    .args([name, &pid])
                    .status();
            };
            std::thread::sleep(Duration::from_millis(delay));
            signal("-STOP");
            std::thread::sleep(stop);
            signal("-CONT");
        });
        held_pass(test, started, &root, &mut seat, &rows, 70).await;
        stopper.join().expect("the thread that stops the daemon");
        let ended = seat.run_ended(Duration::from_secs(20)).await;
        let state = summarizer(&seat.status().await);
        record(
            test,
            started,
            &format!(
                "a stop of {stop:?} {delay} ms behind the pass: run ended={ended} model_calls={} state={state}",
                root.calls().len()
            ),
        );
        if state.contains("connect_timeout") {
            ended_at_the_dial.push(delay);
        }
        seat.close().await;
        fixture.shutdown();
    }
    assert!(
        ended_at_the_dial.is_empty(),
        "a stop of {stop:?} that began {ended_at_the_dial:?} ms behind the pass ended the firing at its dial, and the session rests a minute with nothing sent"
    );
}
