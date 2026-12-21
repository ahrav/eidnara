//! The release set through a client that is a program, the example `client_filter`, which `ThroughProgram` starts
//! once for each gateway a case names with a relay over named pipes as its gateway, beside the run at the
//! interface on the scripted provider; the form's bound on a program that never starts its gateway command; a
//! failure of the wrapped provider behind a program that keeps serving; and the filter alone, with a shell line as
//! its gateway.
#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use portable_conformance::{
    Case, CaseResult, Opened, Provider, ProviderError, ScriptedProvider, Sent, Statement,
    StoreState, Stored, ThroughProgram, comparison, fixtures_dir, load_cases, run,
};
use portable_contract::{
    BindAnswer, BindRequest, FindAnswer, FindBody, FindRequest, ReadAnswer, ReadBody, ReadOutcome,
    ReadRequest, Refusal, Request, decode_answer,
};

const HOST_REVISION: &str = "through-program";

/// This crate's example `client_filter`, built here, since a test run builds no example by itself.
fn client_filter() -> PathBuf {
    let output = Command::new(env!("CARGO"))
        .args(["build", "--locked", "-p", "portable-conformance"])
        .args(["--example", "client_filter", "--message-format=json"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo runs");
    assert!(output.status.success(), "{output:?}");
    let printed = String::from_utf8(output.stdout).expect("UTF-8 messages");
    (printed.lines())
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|message| {
            message["reason"] == "compiler-artifact" && message["target"]["name"] == "client_filter"
        })
        .and_then(|message| message["executable"].as_str().map(PathBuf::from))
        .expect("cargo names the filter's executable")
}

/// A scratch directory of the test's own, which the test removes.
fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir(&path).expect("a scratch directory");
    path
}

/// The names in `dir`, sorted.
fn entries(dir: &Path) -> Vec<String> {
    let read = std::fs::read_dir(dir).expect("the scratch directory reads");
    let mut names: Vec<String> = read
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// CF1 through a program on the scripted provider: every case of the release set has the result of the run at
/// the interface, and the filter's log holds the count worked by hand from the case files. Of the 340 Bind, Find
/// and Read steps, the 14 with a member the contract does not define and the 6 of `out-of-range.json` with a limit
/// or a deadline out of its range are lines the contract's decoding refuses, which the program refuses itself;
/// the other 320 go through its client, and the scripted provider answers each of them, so no line is answered by
/// the client's own `unavailable`. Behind the run the caller's directory holds the log alone: no named pipe stays.
#[test]
fn the_release_cases_give_the_same_results_through_a_client_that_is_a_program_on_the_scripted_provider()
 {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let at_interface = run(&mut ScriptedProvider::new(), &cases, HOST_REVISION);
    assert!(at_interface.passed, "the run at the interface passes");
    let scratch = scratch("through-program-release");
    let log = scratch.join("filter.log");
    let mut provider = ThroughProgram::new(
        ScriptedProvider::new(),
        vec![client_filter().into_os_string()],
        vec![("CLIENT_FILTER_LOG".into(), log.clone().into_os_string())],
        scratch.clone(),
    );
    let through = run(&mut provider, &cases, HOST_REVISION);
    drop(provider.into_inner());
    let left = entries(&scratch);
    let words = std::fs::read_to_string(&log).expect("the filter's log");
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    assert!(through.passed, "the run through the program passes");
    assert_eq!(
        comparison(&at_interface, &through),
        Vec::<String>::new(),
        "cases whose results differ"
    );
    let count = |word: &str| words.lines().filter(|line| *line == word).count();
    let counted = (count("client"), count("itself"), count("unavailable"));
    assert_eq!(counted, (320, 20, 0), "the filter's lines");
    assert_eq!(words.lines().count(), 340, "one word for each step");
    assert_eq!(left, ["filter.log"], "what stays in the caller's directory");
}

/// A program that never starts its gateway command fails its gateway's first step at the form's bound, with an
/// error that names the bound; behind it the wrapped provider is free again, with no far end left to hold it, and
/// the caller's directory holds no named pipe. A form with no bound fails this: it waits the Bind's 120 s and
/// leaves its far end in the open of a pipe, which holds the wrapped provider.
#[test]
fn a_program_that_never_starts_its_gateway_command_fails_its_first_step_at_the_bound() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let scratch = scratch("through-program-bound");
    let never = ["sh", "-c", "exec cat > /dev/null"]
        .map(Into::into)
        .to_vec();
    let mut provider =
        ThroughProgram::new(ScriptedProvider::new(), never, Vec::new(), scratch.clone())
            .with_start_wait(Duration::from_millis(300));
    let began = Instant::now();
    let report = run(&mut provider, &cases[..1], HOST_REVISION);
    let took = began.elapsed();
    let left = entries(&scratch);
    let freed = Instant::now();
    drop(provider.into_inner());
    let to_free = freed.elapsed();
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    let result = &report.cases[0].result;
    let CaseResult::Fail { reason, .. } = result else {
        panic!("the case does not fail: {result:?}");
    };
    assert!(reason.contains("within 300ms"), "{reason}");
    assert!(took < Duration::from_secs(5), "the step took {took:?}");
    assert!(
        to_free < Duration::from_secs(1),
        "the provider was freed in {to_free:?}"
    );
    assert_eq!(
        left,
        Vec::<String>::new(),
        "what stays in the caller's directory"
    );
}

/// The scripted provider, which fails every Find and Read with [`FAILED`].
struct Failing(ScriptedProvider);

const FAILED: &str = "a Find or a Read the provider fails";

impl Provider for Failing {
    fn build_identity(&self) -> String {
        self.0.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.0.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.0.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.0.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        self.0.bind(gateway, request)
    }

    fn find(&mut self, _: &str, _: &Sent<FindRequest>) -> Result<FindAnswer, ProviderError> {
        Err(ProviderError(FAILED.to_owned()))
    }

    fn read(&mut self, _: &str, _: &Sent<ReadRequest>) -> Result<ReadAnswer, ProviderError> {
        Err(ProviderError(FAILED.to_owned()))
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.0.close(gateway)
    }
}

/// A failure of the wrapped provider is the step's failure through a program that keeps serving behind it. Over a
/// provider that fails every Find and Read, each case of the release set whose lines the contract's decoding accepts
/// has the result of the run at the interface, and each such case with a Find or a Read fails with the provider's
/// error: behind the far end that the failure ended, the filter answers the step with its client's own
/// `unavailable`, and a form that took the far end's failure only where no answer line came would pass that
/// answer on.
#[test]
fn a_failure_of_the_wrapped_provider_fails_its_step_behind_a_program_that_keeps_serving() {
    let refused = std::fs::read_to_string(fixtures_dir().join("out-of-range.json"));
    let refused: serde_json::Value =
        serde_json::from_str(&refused.expect("the case file")).expect("a case");
    let refused = refused["name"].as_str().expect("a case name").to_owned();
    let decoded = |case: &Case| {
        let text = serde_json::to_string(case).expect("a case encodes");
        case.name != refused && !text.contains("\"extra\"")
    };
    let cases: Vec<Case> = (load_cases(&fixtures_dir())
        .expect("the case files load")
        .into_iter())
    .filter(decoded)
    .collect();
    let asked = |case: &Case| {
        let text = serde_json::to_string(&case.steps).expect("steps encode");
        text.contains("{\"find\":") || text.contains("{\"read\":")
    };
    let direct = run(&mut Failing(ScriptedProvider::new()), &cases, HOST_REVISION);
    let scratch = scratch("through-program-failing");
    let filter = vec![client_filter().into_os_string()];
    let failing = Failing(ScriptedProvider::new());
    let mut provider = ThroughProgram::new(failing, filter, Vec::new(), scratch.clone());
    let through = run(&mut provider, &cases, HOST_REVISION);
    drop(provider.into_inner());
    let left = entries(&scratch);
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    assert_eq!(
        comparison(&direct, &through),
        Vec::<String>::new(),
        "cases whose results differ"
    );
    let failed = |report: &portable_conformance::CaseReport| matches!(&report.result, CaseResult::Fail { reason, .. } if reason.contains(FAILED));
    let expected: Vec<bool> = cases.iter().map(asked).collect();
    let found: Vec<bool> = through.cases.iter().map(failed).collect();
    assert_eq!(
        found, expected,
        "the cases that fail with the provider's error"
    );
    assert!(expected.iter().filter(|asked| **asked).count() > 20);
    assert_eq!(
        left,
        Vec::<String>::new(),
        "what stays in the caller's directory"
    );
}

/// A gateway's answer to each line it reads: a refusal under the line's request id, which a client delivers.
const REFUSE: &str = r#"id=$(printf '%s\n' "$line" | sed 's/.*"request_id":"\([^"]*\)".*/\1/'); printf '{"request_id":"%s","refusal":"malformed_request"}\n' "$id""#;

fn find(id: &str) -> Request {
    Request::Find(FindRequest {
        request_id: id.to_owned(),
        handle: "h".to_owned(),
        query: "victor".to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 5,
        deadline_ms: 1000,
        candidates: None,
    })
}

fn read(id: &str) -> Request {
    Request::Read(ReadRequest {
        request_id: id.to_owned(),
        handle: "h".to_owned(),
        source: "memory".to_owned(),
        key: "k".to_owned(),
        revision: 1,
        deadline_ms: 1000,
    })
}

/// Runs the filter with the shell line `gateway` as its gateway over `requests`, each as one line, and returns its
/// answer lines, its exit code and the words of its log.
fn filtered(
    name: &str,
    gateway: &str,
    requests: &[Request],
) -> (Vec<Vec<u8>>, Option<i32>, Vec<String>) {
    let scratch = scratch(&format!("client-filter-{name}"));
    let log = scratch.join("filter.log");
    let mut filter = Command::new(client_filter())
        .args(["sh", "-c", gateway])
        .env("CLIENT_FILTER_LOG", &log)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("the filter starts");
    let mut input = filter.stdin.take().expect("standard input is piped");
    for request in requests {
        let line = serde_json::to_string(request).expect("a request encodes");
        writeln!(input, "{line}").expect("the filter takes the line");
    }
    drop(input);
    let output = BufReader::new(filter.stdout.take().expect("standard output is piped"));
    let answers = output
        .split(b'\n')
        .map(|line| line.expect("an answer line"))
        .collect();
    let status = filter.wait().expect("the filter exits");
    let words = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    (
        answers,
        status.code(),
        words.lines().map(str::to_owned).collect(),
    )
}

fn unavailable_find(id: &str) -> FindAnswer {
    FindAnswer {
        request_id: Some(id.to_owned()),
        body: FindBody::Found {
            results: Vec::new(),
            sources: vec![portable_contract::SourceReport {
                source: "memory".to_owned(),
                coverage: portable_contract::Coverage::Unavailable,
            }],
        },
    }
}

fn refused_find(id: &str) -> FindAnswer {
    FindAnswer {
        request_id: Some(id.to_owned()),
        body: FindBody::Refused {
            refusal: Refusal::MalformedRequest,
        },
    }
}

/// Behind a gateway that answers one line and leaves, the filter answers each later Find and Read with its
/// client's own `unavailable` under the line's id, and exits with 1 at the end of its input: the gateway ended by
/// itself, and the client's close has no status to report. A filter that leaves at the first step behind its
/// gateway's end, with no answer, fails this.
#[test]
fn the_filter_answers_unavailable_behind_its_gateway_s_end_and_exits_with_1() {
    let gateway = format!("IFS= read -r line; {REFUSE}; exit 0");
    let requests = [find("f-1"), find("f-2"), read("r-3")];
    let (answers, code, words) = filtered("ended", &gateway, &requests);
    assert_eq!(answers.len(), 3, "one answer for each line");
    assert_eq!(
        decode_answer::<FindAnswer>(&answers[0]),
        Some(refused_find("f-1"))
    );
    assert_eq!(
        decode_answer::<FindAnswer>(&answers[1]),
        Some(unavailable_find("f-2"))
    );
    let unavailable = ReadAnswer {
        request_id: Some("r-3".to_owned()),
        body: ReadBody::Answered(ReadOutcome::Unavailable),
    };
    assert_eq!(decode_answer::<ReadAnswer>(&answers[2]), Some(unavailable));
    assert_eq!(code, Some(1));
    assert_eq!(words, ["client", "unavailable", "unavailable"]);
}

/// Behind a gateway that answers every line and leaves with 0 at the end of its input, the filter exits with 0 at
/// the end of its own.
#[test]
fn the_filter_exits_with_0_behind_a_gateway_that_exits_with_0() {
    let gateway = format!("while IFS= read -r line; do {REFUSE}; done");
    let (answers, code, words) = filtered("served", &gateway, &[find("f-1"), find("f-2")]);
    let decoded: Vec<_> = answers
        .iter()
        .map(|line| decode_answer::<FindAnswer>(line))
        .collect();
    assert_eq!(
        decoded,
        [Some(refused_find("f-1")), Some(refused_find("f-2"))]
    );
    assert_eq!(code, Some(0));
    assert_eq!(words, ["client", "client"]);
}
