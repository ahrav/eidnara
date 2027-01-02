//! The release set through a client that is a program, the example `client_filter`, which `ThroughProgram` starts
//! once for each gateway a case names with a relay over named pipes as its gateway, beside the run at the
//! interface on the scripted provider; the form's bound on a program that never starts its gateway command; a
//! failure of the wrapped provider behind a program that keeps serving; the filter alone, with a shell line as
//! its gateway; and, on x86-64 Linux with glibc, one case on the pinned build, whose `program` the report names.
#![cfg(unix)]

#[path = "../../daemon/tests/support/cargo_build.rs"]
mod cargo_build;

use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use portable_conformance::{
    CaptureExpect, Case, CaseReport, CaseResult, Lacked, Opened, Provider, ProviderError,
    ScriptedProvider, Sent, SentCapture, Statement, Step, StoreState, Stored, ThroughClient,
    ThroughProgram, Variation, comparison, fixtures_dir, fixtures_version_2_dir, load_cases, run,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, CaptureAnswer, CaptureBody, CaptureOutcome, Client,
    EndAnswer, EndRequest, FindAnswer, FindBody, FindRequest, LeasedWork, MAX_LINE_BYTES,
    MAX_WORK_PROMPT_BYTES, MAX_WORK_SYSTEM_BYTES, ReachAnswer, ReachRequest, ReachSource,
    ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal, Reply, Request, WriteAnswer,
    WriteRequest, decode_answer,
};
use serde_json::json;

const HOST_REVISION: &str = "through-program";

/// This crate's example `client_filter`, built here, since a test run builds no example by itself.
fn client_filter() -> PathBuf {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    let built = || {
        let output = cargo_build::without_the_tests_package(Command::new(env!("CARGO")))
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
                message["reason"] == "compiler-artifact"
                    && message["target"]["name"] == "client_filter"
            })
            .and_then(|message| message["executable"].as_str().map(PathBuf::from))
            .expect("cargo names the filter's executable")
    };
    BUILT.get_or_init(built).clone()
}

/// A scratch directory of the test's own, which the test removes. A name that is taken is passed over, and what stands
/// there is left alone: another run on a shared temporary directory can have this process's id.
fn scratch(name: &str) -> PathBuf {
    let mut private = std::fs::DirBuilder::new();
    std::os::unix::fs::DirBuilderExt::mode(&mut private, 0o700);
    let free = |place: u32| {
        let path = std::env::temp_dir().join(format!("{name}-{}-{place}", std::process::id()));
        match private.create(&path) {
            Ok(()) => Some(path),
            Err(taken) if taken.kind() == std::io::ErrorKind::AlreadyExists => None,
            Err(error) => panic!("a scratch directory: {error}"),
        }
    };
    (0..).find_map(free).expect("a free name")
}

/// A helper that cleared the name it is given would delete the first directory with what it holds.
#[test]
fn a_scratch_directory_leaves_what_stands_at_its_name() {
    let first = scratch("through-program-scratch");
    let kept = first.join("kept");
    std::fs::write(&kept, b"kept").expect("a file in the first");
    let second = scratch("through-program-scratch");
    assert_ne!(first, second);
    std::fs::remove_dir_all(&second).expect("the second goes");
    assert!(kept.exists());
    std::fs::remove_dir_all(&first).expect("the first goes");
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
/// the interface, and the filter's log holds the count worked by hand from the case files. Of the 496 Bind, Find
/// and Read steps, 27 of them in the four files of the host's own records (11, 5, 6 and 5), 15 in
/// `retired-behind-a-restart.json`, 63 in the six files of the shared cases and 18 in the two files of a return from an
/// outage, the 14 with a member the contract does
/// not define and the 6 of `out-of-range.json`
/// with a limit or a deadline out of its range are lines the contract's decoding refuses, which the program refuses
/// itself; the other 476 go through its client, and the scripted
/// provider answers each of them, so no line is answered by the client's own `unavailable`. The report names the wrapped provider's build. Behind the run and the provider's
/// drop, the caller's directory holds the log alone: no named pipe stays.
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
    drop(provider.into_inner().expect("each program ends"));
    let left = entries(&scratch);
    let words = std::fs::read_to_string(&log).expect("the filter's log");
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    assert!(through.passed, "the run through the program passes");
    assert_eq!(
        comparison(&at_interface, &through),
        Vec::<String>::new(),
        "cases whose results differ"
    );
    assert_eq!(through.build, at_interface.build, "the build named");
    let count = |word: &str| words.lines().filter(|line| *line == word).count();
    let counted = (count("client"), count("itself"), count("unavailable"));
    assert_eq!(counted, (476, 20, 0), "the filter's lines");
    assert_eq!(words.lines().count(), 496, "one word for each step");
    assert_eq!(left, ["filter.log"], "what stays in the caller's directory");
}

/// Version 2's cases through a program on the scripted provider: `env` in the client's place hands every line on
/// unchanged, and each case has the result of the run at the interface, on the provider that serves every operation and
/// a `write`, where each passes, and on the one of both versions that lists no further operation, where those that need
/// one are not served. Rejects a far end that refuses one of version 2's four requests or a binding of that version, one
/// that drops a form of `capture`, and a form with no `infer`.
#[test]
fn version_2s_cases_give_the_same_results_through_a_program_on_the_scripted_provider() {
    let cases = load_cases(&fixtures_version_2_dir()).expect("the case files load");
    let every: fn() -> ScriptedProvider = || ScriptedProvider::optional_operations().with_write();
    for (made, serves_all) in [(every, true), (ScriptedProvider::both_versions, false)] {
        let direct = run(&mut made(), &cases, HOST_REVISION);
        assert!(direct.passed, "the run at the interface passes");
        assert_eq!(direct.not_served.is_empty(), serves_all);
        let scratch = scratch("through-program-version-2");
        let program = vec!["env".into()];
        let mut provider = ThroughProgram::new(made(), program, Vec::new(), scratch.clone());
        let through = run(&mut provider, &cases, HOST_REVISION);
        let ended = provider.into_inner().map(drop);
        std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
        let differ = comparison(&direct, &through);
        let of = |case: &&CaseReport| differ.contains(&case.name);
        let reports: Vec<_> = through.cases.iter().filter(of).collect();
        assert_eq!(differ, Vec::<String>::new(), "{reports:#?}");
        assert_eq!(ended, Ok(()), "each program ends");
        assert_eq!(through.bound_versions, direct.bound_versions);
        assert_eq!(through.passed_over, direct.passed_over);
    }
}

/// A program that changes one member of a leased piece on its way to its host fails the step that asked for the piece,
/// in a text that opens "the program failed: " and names the member, and is ended there. `sh` stands in the client's
/// place with `sed -u` behind the gateway's command, over the scripted provider, in nine of version 2's files that
/// expect `work`: it puts a `0` ahead of the `work_id`, cuts `system` to its first 20 characters, replaces it or puts
/// a letter ahead of it or behind it, puts a space ahead of `prompt` or a letter behind it, writes 16 or 4097 for the
/// 4096 of `max_output_tokens`, and 1, 176749 or 180001 for the 180000 of `lease_ms`; where it changes `prompt` and
/// `lease_ms`, `prompt` is named. With 176750 for `lease_ms`, less by the step's wait, each file passes. Rejects a
/// form that takes the program's `work` as it comes; one that takes a `work_id` which its gateway did not send; one
/// that leaves a member out, holds a text to a part of the one sent or the tokens to a least or a most, or names
/// another member than the first; one that holds `lease_ms` to no least, to no most, to the value that was sent alone
/// or to twice the wait; and one that leaves the program running behind the step.
#[test]
fn a_program_that_changes_a_member_of_a_leased_piece_fails_the_step_that_asked_for_it() {
    let files = [
        "capture-answered",
        "capture-by-tool-and-assistant",
        "capture-by-user",
        "capture-of-a-transient-source",
        "capture-offer-twice",
        "capture-quoting-another-part",
        "capture-result-twice",
        "capture-work-behind-a-reach",
        "capture-work-of-another-binding",
    ];
    let case = |file: &&str| -> Case {
        let text = std::fs::read(fixtures_version_2_dir().join(format!("{file}.json")));
        serde_json::from_slice(&text.expect("the case file")).expect("a case")
    };
    let cases: Vec<Case> = files.iter().map(case).collect();
    // Each case's result through `sed -u` with `script` behind the gateway's command, and how many programs' pipes
    // stand in the caller's directory behind the run: the last file leaves its four gateways open.
    let through = |script: &str| -> (Vec<CaseResult>, usize) {
        let scratch = scratch("through-program-leased-piece");
        let program = ["sh", "-c", r#""$@" | sed -u "$0""#, script].map(OsString::from);
        let inner = ScriptedProvider::optional_operations().with_write();
        let mut provider =
            ThroughProgram::new(inner, program.to_vec(), Vec::new(), scratch.clone());
        let report = run(&mut provider, &cases, HOST_REVISION);
        let left = entries(&scratch).len();
        drop(provider);
        std::fs::remove_dir(&scratch).expect("the scratch directory is empty and goes");
        let results = report.cases.into_iter().map(|case| case.result);
        (results.collect(), left)
    };
    // Each script names first the member that its failure has to name. Each step that asks for work waits 3,250 ms:
    // its deadline of 1,000 ms, the client grace of 250 ms and 2 s.
    let planted = [
        r#"s/"work_id":"/&0/"#,
        r#"s/"system":"\(.\{20\}\)[^"]*"/"system":"\1"/"#,
        r#"s/"system":"[^"]*"/"system":"You are a helpful assistant."/"#,
        r#"s/"system":"/&x/"#,
        r#"s/"system":"[^"]*/&x/"#,
        r#"s/"prompt":"/"prompt":" /"#,
        r#"s/\("prompt":".*\)","max_output_tokens"/\1x","max_output_tokens"/"#,
        r#"s/"prompt":"/"prompt":" /;s/"lease_ms":180000/"lease_ms":1/"#,
        r#"s/"max_output_tokens":4096/"max_output_tokens":16/"#,
        r#"s/"max_output_tokens":4096/"max_output_tokens":4097/"#,
        r#"s/"lease_ms":180000/"lease_ms":1/"#,
        r#"s/"lease_ms":180000/"lease_ms":176749/"#,
        r#"s/"lease_ms":180000/"lease_ms":180001/"#,
    ];
    let asks = |step: &Step| match step {
        Step::Capture(call) => call.expect == CaptureExpect::Work,
        _ => false,
    };
    let mut untold = Vec::new();
    for fault in planted {
        let member = fault.split('"').nth(1).expect("a member's name");
        let said = format!("whose `{member}` is not what its gateway sent");
        let (results, left) = through(fault);
        for ((file, case), result) in files.iter().zip(&cases).zip(results) {
            let asked = case.steps.iter().position(asks);
            let is_told = match &result {
                CaseResult::Fail { step, reason } => {
                    *step == asked
                        && reason.starts_with("the program failed: ")
                        && reason.ends_with(&said)
                }
                _ => false,
            };
            if !is_told {
                untold.push(format!("{fault}: {file}: {result:?}"));
            }
        }
        // The last file's step on its first gateway failed, so the programs of the three others stand.
        if left != 3 {
            untold.push(format!("{fault}: the pipes of {left} programs stand"));
        }
    }
    assert!(untold.is_empty(), "{untold:#?}");
    let within = through(r#"s/"lease_ms":180000/"lease_ms":176750/"#);
    let passed = (vec![CaseResult::Pass; files.len()], 4);
    assert_eq!(within, passed, "less by the step's wait");
}

/// A piece that a program hands on behind a later one is held to the `work` that its gateway sent under its own
/// `work_id`, and its `lease_ms` by the wait of its own step. The program asks its gateway twice for each `work`, hands
/// the first piece on once the second has come, and takes 3,000 ms off its lease of 90,000 ms. At a deadline of
/// 1,000 ms, whose wait is 3,250 ms, the piece passes; at 500 ms, whose wait is 2,750 ms, the step fails with
/// `lease_ms` named. Rejects a far end that keeps the last `work` alone, which knows no first piece at either
/// deadline, a wait that is not the step's own, and a least that does not follow the lease that was sent.
#[test]
fn a_piece_handed_on_behind_a_later_one_is_held_to_its_own_and_to_the_wait_of_its_step() {
    let twice = r#"sed -u '/"work":{/p' | "$0" "$@""#;
    let first = r#"sed -u '/"outcome":"work"/{N;s/"lease_ms":90000/"lease_ms":87000/;P;d;}'"#;
    let ahead = format!("{twice} | {first}");
    let program = ["sh", "-c", &ahead].map(OsString::from);
    let scratch = scratch("through-program-ahead");
    let handed = |deadline_ms: u32| {
        let inner = failing(Duration::from_secs(120));
        let mut provider =
            ThroughProgram::new(inner, program.to_vec(), Vec::new(), scratch.clone());
        let form = json!({"work": {}}).as_object().expect("a form").clone();
        let (request_id, handle) = ("c-1".to_owned(), "h".to_owned());
        let work = SentCapture {
            request_id,
            handle,
            deadline_ms,
            form,
        };
        provider.capture(LEASING, &work).map(|answer| answer.body)
    };
    let (within, past) = (handed(1000), handed(500));
    std::fs::remove_dir(&scratch).expect("the scratch directory is empty and goes");
    let Ok(CaptureBody::Answered(CaptureOutcome::Work(work))) = within else {
        panic!("{within:?}");
    };
    assert_eq!((&*work.work_id, work.lease_ms), ("1", 87_000));
    let said =
        "the client's program handed on a `work` whose `lease_ms` is not what its gateway sent";
    let said = ProviderError(format!("the program failed: {said}"));
    assert_eq!(past, Err(said));
}

/// The relay keeps the text of a piece until the program hands it on. Sixty pieces of the longest texts, 18.75 MiB, go
/// through one program one behind another. A program that asks twice for each piece and hands on the first alone has one
/// more in hand at each step: 51 of these pieces stand under the bound of 16 MiB, so the step at which it asks for the
/// 52nd in hand, its 51st or the next, fails. One that hands its first piece on again fails there. Rejects a relay that keeps each
/// piece until its gateway ends, one that drops a piece past its bound and then calls it none that its gateway sent, and
/// one with no bound.
#[test]
fn a_relay_keeps_a_piece_until_it_is_handed_on_and_holds_no_more_than_its_bound() {
    let scratch = scratch("through-program-in-hand");
    let form = json!({"work": {}}).as_object().expect("a form").clone();
    let work = SentCapture {
        request_id: "c-1".to_owned(),
        handle: "h".to_owned(),
        deadline_ms: 5_000,
        form,
    };
    // The step that fails among sixty, from one on, with its failure.
    let failed = |script: &str| {
        let program = ["sh", "-c", script].map(OsString::from).to_vec();
        let inner = failing(Duration::from_secs(120));
        let mut provider = ThroughProgram::new(inner, program, Vec::new(), scratch.clone());
        let mut steps = (1..=60).map(|step| (step, provider.capture(LEASING_LONG, &work)));
        steps.find_map(|(step, answer)| match answer.map(|answer| answer.body) {
            Ok(CaptureBody::Answered(CaptureOutcome::Work(_))) => None,
            Ok(body) => panic!("{script}: {step}: {body:?}"),
            Err(ProviderError(said)) => Some((step, said)),
        })
    };
    let on = r#""$0" "$@""#;
    assert_eq!(failed(on), None);
    // The provider counts its pieces, so the first of two has an odd number.
    let first = r#"sed -u -n '/"work_id":"[0-9]*[13579]"/p'"#;
    let asks_twice = format!("sed -u p | {on} | {first}");
    let in_hand =
        "the client's program asked for more than 16 MiB of `work` that it has not handed on";
    let in_hand = format!("the program failed: {in_hand}");
    // The relay can have let go of the first of two ahead of the second, and has one less in hand then.
    let (step, said) = failed(&asks_twice).expect("a bound");
    assert!([51, 52].contains(&step), "{step}");
    assert_eq!(said, in_hand);
    let again = format!("{on} | sed -u '1h;1!g'");
    let said =
        "the client's program handed on a `work` whose `work_id` is not what its gateway sent";
    let said = format!("the program failed: {said}");
    assert_eq!(failed(&again), Some((2, said)));
    std::fs::remove_dir(&scratch).expect("the scratch directory is empty and goes");
}

/// The end of a program removes its two pipes and leaves what else stands in their directory: a file that the test put
/// there stays behind the provider's drop, alone. Rejects an end that removes the directory with all that it holds.
#[test]
fn the_end_of_a_program_leaves_what_else_stands_in_its_pipes_directory() {
    let scratch = scratch("through-program-kept");
    let inner = failing(Duration::from_secs(120));
    let mut provider = ThroughProgram::new(inner, vec!["env".into()], Vec::new(), scratch.clone());
    provider.bind("g", &a_bind()).expect("a bind");
    let [pipes] = entries(&scratch)
        .try_into()
        .expect("one program's directory");
    let pipes = scratch.join(pipes);
    assert_eq!(entries(&pipes), ["answers", "requests"]);
    std::fs::write(pipes.join("kept"), b"kept").expect("a file beside the pipes");
    drop(provider);
    assert_eq!(entries(&pipes), ["kept"], "what stays behind the drop");
    std::fs::remove_file(pipes.join("kept")).expect("the file goes");
    std::fs::remove_dir(&pipes).expect("the pipes' directory is empty and goes");
    std::fs::remove_dir(&scratch).expect("the scratch directory is empty and goes");
}

/// The release set gives every case the result of the run at the interface through the example client behind far
/// ends that send each answer line under every variation, and the filter's log holds the as-sent row's counts, so
/// its client answered no step itself; a failure names each variation that fails alone, beside the order of the
/// keys. The varied lines reach a program: `env` in the client's place starts the relay as it stands and reads no
/// line, so every case has that result as sent and none behind such far ends, where a form that drops the
/// variations gives each.
#[test]
fn the_release_cases_give_the_same_results_through_a_program_behind_far_ends_that_vary_their_lines()
{
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let at_interface = run(&mut ScriptedProvider::new(), &cases, HOST_REVISION);
    assert!(at_interface.passed, "the run at the interface passes");
    let scratch = scratch("through-program-varied");
    let log = scratch.join("filter.log");
    let differ = |program: &OsString, vary: &[Variation]| {
        let logs = program.as_os_str() != "env";
        let _ = std::fs::remove_file(&log);
        let env = vec![("CLIENT_FILTER_LOG".into(), log.clone().into_os_string())];
        let (inner, program) = (ScriptedProvider::new(), vec![program.clone()]);
        let provider = ThroughProgram::new(inner, program, env, scratch.clone());
        let through = run(&mut provider.varied(vary), &cases, HOST_REVISION);
        let mut failed = comparison(&at_interface, &through);
        let words = std::fs::read_to_string(&log).unwrap_or_default();
        let count = |word| words.lines().filter(|line| *line == word).count();
        let counted = [count("client"), count("itself"), count("unavailable")];
        // The filter logs every line it reads, so a missing log fails the run as a wrong count does; `env` logs none.
        // The advice asks the 25 steps of `denied.json`, 4 Binds, 7 Finds and 14 Reads, for each of its two rules.
        let advised = [Variation::OutOfBounds, Variation::Unfit].map(|rule| vary.contains(&rule));
        let more = 25 * advised.into_iter().filter(|asked| *asked).count();
        let lines = words.lines().count();
        let logged = logs && (counted != [476 + more, 20, 0] || lines != 496 + more);
        failed.extend(logged.then(|| format!("the filter's lines {counted:?}")));
        failed
    };
    let filter = client_filter().into_os_string();
    let varied = differ(&filter, Variation::ALL);
    let alone: Vec<_> = (Variation::ALL.iter().filter(|_| !varied.is_empty()))
        .map(|one| (one, differ(&filter, &[*one])))
        .filter(|(_, cases)| !cases.is_empty())
        .collect();
    let unread = [&[][..], Variation::ALL].map(|vary| differ(&"env".into(), vary).len());
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    let said = format!("fails under one variation alone: {alone:#?}; under all: {varied:#?}");
    assert!(varied.is_empty(), "{said}");
    assert_eq!(unread, [0, cases.len()], "unread, as sent and varied");
}

/// A program that hands on each answer line as its gateway wrote it, as `env` in the client's place does, fails its
/// Bind behind far ends that add to the line, in a text that names the program and the first place of the addition: the
/// third entry of the first capability's `operations`, behind `find` and `read`, and a member whose value a JSON reader
/// refuses. A failure of the wrapped provider behind the example client stays the provider's. Rejects a form that
/// calls the first two failures the provider's, that names no place, an empty one or another entry, and one that calls
/// each failure behind a program the program's.
#[test]
fn a_varied_failure_names_the_member_and_the_program() {
    let kept =
        "the program failed: the program's answer holds what its decoding does not keep, first at";
    let filter = client_filter().into_os_string();
    for (program, vary, at, expected) in [
        (
            "env".into(),
            Variation::Entries,
            1,
            format!("{kept} `capabilities[0].operations[2]`"),
        ),
        (
            "env".into(),
            Variation::Members,
            1,
            format!("{kept} `varied_ahead`"),
        ),
        (
            "/missing".into(),
            Variation::Order,
            1,
            "the program failed: the client's program: No such file or directory (os error 2)"
                .to_owned(),
        ),
        (
            filter,
            Variation::Entries,
            2,
            format!("the provider failed: {FAILED}"),
        ),
    ] {
        let scratch = scratch("through-program-named");
        let failing = failing(Duration::from_secs(120));
        let provider = ThroughProgram::new(failing, vec![program], Vec::new(), scratch.clone());
        let mut provider = provider.varied(&[vary]);
        let report = run(&mut provider, &bind_and_find(1000), HOST_REVISION);
        std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
        let result = &report.cases[0].result;
        let CaseResult::Fail { step, reason } = result else {
            panic!("the case does not fail: {result:?}");
        };
        assert_eq!((*step, reason), (Some(at), &expected));
    }
}

/// A program that hands on what its gateway writes, as `env` in the client's place does, fails every case under each
/// variation that writes lines ahead of the true answer, in a sentence that names the program and a member at fault:
/// the first line's of its Bind or its Find, or of its Find or its Read where a Bind has none. The first is a line
/// that no answer's type reads, the second one that the contract's decoding refuses and the third one that it takes;
/// the last two stand under version 2 alone, so a Bind of that version and a Find or a Read are their cases.
/// Rejects a form that leaves the failure to the decoding, which names no member, or to the suite, which names neither.
#[test]
fn a_program_that_hands_on_a_line_written_ahead_fails_with_the_member_and_the_program_named() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let read = json!({"read": {"gateway": "g", "source": "memory", "key": "unwritten", "deadline_ms": 1000,
        "expect": {"outcome": "missing"}}});
    let mut later = [bind_and_find(1000), bind_and(read)].concat();
    for step in later.iter_mut().flat_map(|case| &mut case.steps) {
        if let Step::Bind(bind) = step {
            bind.versions = vec![2];
        }
    }
    let scratch = scratch("through-program-handed-on");
    let rows = [
        (
            Variation::Unreadable,
            ["handle, held twice", "results[0].key, held twice"],
        ),
        (Variation::OutOfBounds, ["handle, of no byte"; 2]),
        (
            Variation::Unfit,
            [
                "results, one more than the limit",
                "revision, of `content` at another than the one asked",
            ],
        ),
    ]
    .map(|(vary, faults)| {
        let (inner, program) = (ScriptedProvider::both_versions(), vec!["env".into()]);
        let provider = ThroughProgram::new(inner, program, Vec::new(), scratch.clone());
        let cases = [&later, &cases][usize::from(vary == Variation::Unreadable)];
        (
            faults,
            run(&mut provider.varied(&[vary]), cases, HOST_REVISION),
        )
    });
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    for (faults, report) in rows {
        let said = "the program failed: the client's program delivered an answer that the contract has it discard, for its ";
        let named = (report.cases.iter()).map(|case| match &case.result {
            CaseResult::Fail { reason, .. } => reason.strip_prefix(said).expect(reason),
            passed => panic!("{}: {passed:?}", case.name),
        });
        let named: Vec<&str> = named.collect();
        assert!(
            named.iter().all(|fault| faults.contains(fault)),
            "{named:?}"
        );
        assert!(
            faults.iter().all(|fault| named.contains(fault)),
            "{named:?}"
        );
    }
}

/// The program in front of "$@" that turns each offer of both versions into version 1. It runs `at_2` for a line whose
/// Bind offers version 2 alone and for no other, and filters its gateway's output through the `sed` script `answers`.
fn lowers(at_2: &str, answers: &str) -> Vec<OsString> {
    let program = format!(
        r#"exec 3>&1; held=; sed -u 's/"versions":\[1,2\]/"versions":[1]/' | {{ while IFS= read -r line; do
        case $line in *probe*) printf '%s\n' "$line" ;; *'"versions":[2]'*) {at_2} ;;
        *) printf '%s\n' "$line" ;; esac; done; [ -z "$held" ] || printf '%s\n' "$held"; }} | "$@" |
        sed -u '{answers}'"#
    );
    ["sh", "-c", &program, "sh"].map(OsString::from).to_vec()
}

/// The shell's answer to `$line` with the members `refusal` behind its request id, and with nothing for its gateway.
fn refuses(refusal: &str) -> String {
    format!(
        r#"printf '%s\n' "$line" | sed -E 's/.*("request_id":"[^"]*").*/{{\1,{refusal}}}/' >&3"#
    )
}

/// A case of one Bind for each offer.
fn binds_of(offers: &[&[u32]]) -> Vec<Case> {
    let of = |versions: &&[u32]| {
        let [mut case] = <[Case; 1]>::try_from(bind_and_find(1000)).expect("one case");
        case.name = format!("{versions:?}");
        case.steps.truncate(2);
        if let Step::Bind(bind) = &mut case.steps[1] {
            bind.versions = versions.to_vec();
        }
        case
    };
    offers.iter().map(of).collect()
}

/// A program that fails at a Bind of version 2 fails its case, also where it has turned an earlier offer of both versions
/// into version 1, which alone would read as a build that serves no version 2: where it hands on a line that the contract
/// has it discard, where it writes a line of its own ahead of its gateway's answer, and where it refuses the Bind itself,
/// also with the versions of a build that serves version 1 alone. A client between the suite and the program changes
/// nothing. Over a provider of version 1 alone the case is not served where the gateway said so, also behind the program's
/// own refusal. Rejects a run that takes what a build serves from the offer that the suite sent or from the program's
/// answer, one that looks for the gateway's answers behind a Bind alone, and a client's form that hands on none.
#[test]
fn a_program_that_fails_a_bind_of_version_2_is_no_build_that_lacks_it() {
    const HANDS_ON: &str = r#"printf '%s\n' "$line""#;
    let malformed = refuses(r#""refusal":"malformed_request""#);
    let lists = refuses(r#""refusal":"unsupported_version","versions":[1]"#);
    let early = format!("echo early >&3; {HANDS_ON}");
    // It hands the Bind to its gateway once its input ends, and keeps the answer.
    let (late, keeps) = (format!("{malformed}; held=$line"), "/unsupported/d");
    let (both, one) = (ScriptedProvider::both_versions, ScriptedProvider::new);
    type Scripted = fn() -> ScriptedProvider;
    let rows: [(Scripted, &str, &str, &str, Option<&str>); 10] = [
        (both, HANDS_ON, "", "", Some("handle, of no byte")),
        (both, HANDS_ON, "", "program", Some("handle, of no byte")),
        (
            both,
            &early,
            "",
            "",
            Some("the program's answer does not decode"),
        ),
        (both, &malformed, "", "", Some("it is MalformedRequest")),
        (
            both,
            &malformed,
            "",
            "client",
            Some("it is MalformedRequest"),
        ),
        (both, &lists, "", "", Some("it is UnsupportedVersion")),
        (one, HANDS_ON, "", "", None),
        (one, HANDS_ON, "", "program", None),
        (one, &late, keeps, "", None),
        (one, &late, keeps, "client", None),
    ];
    for (inner, at_2, answers, between, fault) in rows {
        let (scratch, program) = (
            scratch("through-program-failed-bind"),
            lowers(at_2, answers),
        );
        let provider = ThroughProgram::new(inner(), program, Vec::new(), scratch.clone());
        let mut provider = provider.varied(&[Variation::OutOfBounds]);
        let mut cases = binds_of(&[&[1, 2], &[2]]);
        if !answers.is_empty() {
            // Its store's opening ends the program of the case before it, and it holds no Bind.
            let read = json!({"read": {"gateway": "z", "source": "memory", "key": "unwritten", "deadline_ms": 1000,
                "expect": {"outcome": "denied"}}});
            let read = json!({"name": "a read", "steps": [{"workspace": {"name": "a"}}, read]});
            cases.push(serde_json::from_value(read).expect("a case"));
        }
        let report = match between {
            "program" => {
                let env = vec!["env".into()];
                let mut outer = ThroughProgram::new(provider, env, Vec::new(), scratch.clone());
                run(&mut outer, &cases, HOST_REVISION)
            }
            "client" => run(
                &mut ThroughClient::new(provider, Client::new),
                &cases,
                HOST_REVISION,
            ),
            _ => run(&mut provider, &cases, HOST_REVISION),
        };
        std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
        let others = [report.cases.first(), report.cases.get(2)];
        for other in others.into_iter().flatten() {
            assert_eq!(other.result, CaseResult::Pass, "{at_2} {between}");
        }
        match (fault, &report.cases[1].result) {
            (Some(fault), CaseResult::Fail { reason, .. }) => {
                assert!(reason.ends_with(fault), "{at_2} {between}: {reason}");
            }
            (None, CaseResult::NotServed { capability }) => {
                assert_eq!(*capability, Lacked::Version { version: 2 });
            }
            (_, result) => panic!("{at_2} {between}: {result:?}"),
        }
        assert_eq!(report.passed, fault.is_none());
    }
}

/// What the gateway told ahead of the run excuses no failure of the run, also where a client stands around the program, and
/// where the program lets a Bind from ahead of the run go at the run's first `open` alone. Neither does a gateway that issues
/// one handle twice, which its program hands on under one name. Rejects a run that hears what a caller's own Bind was
/// answered, one that drops it ahead of that `open`, a client's form that keeps what the provider behind it tells, and a run
/// that holds a gateway's handle to those that the program handed on.
#[test]
fn a_gateway_s_answer_ahead_of_the_run_or_under_a_handle_issued_twice_excuses_no_failure() {
    let scratch = scratch("through-program-excuses");
    let of = |program| {
        let inner = failing(Duration::from_secs(120));
        ThroughProgram::new(inner, program, Vec::new(), scratch.clone())
    };
    let malformed = refuses(r#""refusal":"malformed_request""#);
    let held = format!("{malformed}; held=$line");
    for (at_2, answers, id, in_a_client) in [
        (&malformed, "", "probe", false),
        (&malformed, "", "probe", true),
        (&held, "/unsupported/d", "held", false),
    ] {
        let mut provider = of(lowers(at_2, answers));
        provider.open(None).expect("a store");
        let request = json!({"request_id": id, "versions": [2], "workspace": "w", "principal": "p",
            "host_session": "s", "sources": ["memory"], "operations": ["find"]});
        let request = serde_json::from_value(request).expect("a Bind");
        let extra = serde_json::Map::new();
        let answer = provider.bind("g", &Sent { request, extra });
        let listed = BindBody::Refused {
            refusal: Refusal::UnsupportedVersion,
            versions: Some(vec![1]),
        };
        let answer = answer.expect("an answer").body;
        assert_eq!(answer == listed, id == "probe", "{answer:?}");
        let cases = binds_of(&[&[1], &[2]]);
        let report = if in_a_client {
            let mut provider = ThroughClient::new(provider, Client::new);
            run(&mut provider, &cases, HOST_REVISION)
        } else {
            run(&mut provider, &cases, HOST_REVISION)
        };
        assert_eq!(report.cases[0].result, CaseResult::Pass);
        let CaseResult::Fail { reason, .. } = &report.cases[1].result else {
            panic!("{id} {in_a_client}: {report:?}");
        };
        assert!(reason.ends_with("it is MalformedRequest"), "{reason}");
    }

    // The second needs version 2 for its `end`.
    let mut cases = binds_of(&[&[1], &[1, 2]]);
    let end = json!({"end": {"gateway": "z", "expect": "denied"}});
    (cases[1].steps).push(serde_json::from_value(end).expect("a step"));
    for step in cases.iter_mut().flat_map(|case| &mut case.steps) {
        if let Step::Bind(bind) = step {
            bind.gateway = REISSUED.to_owned();
        }
    }
    const RENAMES: &str = r#""$@" | sed -u 's/"handle":"[^"]*"/"handle":"renamed"/'"#;
    let mut provider = of(["sh", "-c", RENAMES, "sh"].map(OsString::from).to_vec());
    let report = run(&mut provider, &cases, HOST_REVISION);
    drop(provider);
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    let CaseResult::Fail { reason, .. } = &report.cases[1].result else {
        panic!("{report:?}");
    };
    assert!(reason.contains("an earlier Bind of the run"), "{reason}");
}

/// A client of version 1 that lacks the rule on a source's name alone, `sed` around the filter that puts the name out of
/// its form again, passes version 1's case, and the advice names the capability that it keeps. Rejects an advice on
/// bounds that leaves the name form out, and one that is not settled where the same program reads `1.0` as an integer.
#[test]
fn the_advice_names_a_capability_of_no_source_name() {
    const KEEPS: &str =
        r#""$0" sh -c '"$@" | sed -u "s/Varied/varied_/g"' sh "$@" | sed -u 's/varied_/Varied/g'"#;
    let reads = KEEPS.replace("varied_/g\"", r#"varied_/g;s/:1\.0/:1/g""#);
    // A run under `Unreadable` ends the second program at its first Bind, and then asks for no advice.
    let rules = &[Variation::OutOfBounds, Variation::Unfit][..];
    for (program, vary) in [(KEEPS, Variation::ALL), (&reads, rules)] {
        let scratch = scratch("through-program-named-source");
        let program = ["sh", "-c", program].map(OsString::from);
        let program = [&program[..], &[client_filter().into()]].concat();
        let inner = ScriptedProvider::new();
        let provider = ThroughProgram::new(inner, program, Vec::new(), scratch.clone());
        let mut provider = provider.varied(vary);
        let report = run(&mut provider, &bind_and_find(1000), HOST_REVISION);
        drop(provider);
        std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
        let kept = "the program failed: the program's answer holds what its decoding does not keep, first at";
        let said = format!("OutOfBounds: {kept} `capabilities[4]`");
        assert_eq!((report.passed, report.advice), (true, vec![said]));
    }
}

/// A program hands on a line written ahead with 70,000 blanks behind it. Rejects a form that holds an answer line of
/// any length against the lines ahead; what it reads such a line into first, no test sees.
#[test]
fn a_program_s_line_longer_than_any_line_ahead_is_left_to_the_contract_s_decoder() {
    const PADS: &str =
        r#""$@" | while IFS= read -r line; do printf '%s%70000s\n' "$line" ''; done"#;
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let scratch = scratch("through-program-padded");
    let program = ["sh", "-c", PADS, "sh"].map(OsString::from).to_vec();
    let inner = ScriptedProvider::new();
    let provider = ThroughProgram::new(inner, program, Vec::new(), scratch.clone());
    let mut provider = provider.varied(&[Variation::Unreadable]);
    let report = run(&mut provider, &cases[..1], HOST_REVISION);
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    let CaseResult::Fail { reason, .. } = &report.cases[0].result else {
        panic!("{:?} is a failure", report.cases[0].result);
    };
    let said = "the program failed: the program's answer does not decode";
    assert_eq!(reason, said);
}

/// The case of the same name in `through_client.rs`, through the example client.
#[test]
fn an_answer_that_holds_the_text_of_a_line_ahead_passes_through_a_program() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/ahead");
    let cases = load_cases(&dir).expect("the case loads");
    let scratch = scratch("through-program-text");
    let (inner, program) = (ScriptedProvider::new(), vec![client_filter().into()]);
    let provider = ThroughProgram::new(inner, program, Vec::new(), scratch.clone());
    let vary = [Variation::ALL, &[Variation::Advised]].concat();
    let report = run(&mut provider.varied(&vary), &cases, HOST_REVISION);
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    assert_eq!(report.cases[0].result, CaseResult::Pass);
}

/// A program may follow a `changed` with a Read of the pair it names, wait for that answer, and then hand on the
/// first one, which names the pair of its own later Read and not of the step's. Rejects a form that holds the answer
/// against the far end's latest request. The control, under `OWN`, hands on a `changed` to the step's own pair.
#[test]
fn a_program_that_follows_changed_ahead_of_its_answer_is_not_told_by_its_later_read() {
    const FOLLOWS: &str = r#"
        dir=$(mktemp -d "$SCRATCH/follows.XXXXXX") && mkfifo "$dir/in" "$dir/out"
        "$@" < "$dir/in" > "$dir/out" &
        exec 3> "$dir/in" 4< "$dir/out"
        rm -r "$dir"
        # A Read has two lines ahead of its answer, and a Bind has none.
        ask() { printf '%s\n' "$1" >&3; for at in $2; do IFS= read -r answer <&4; done; }
        while IFS= read -r line; do
            case $line in '{"read"'*) lines='1 2 3' ;; *) lines=1 ;; esac
            ask "$line" "$lines"
            first=$answer
            case $first in *'"changed"'*)
                now=${first##*'"revision":'}
                ask "$(printf '%s\n' "$line" | sed "s/\"revision\":[0-9]*/\"revision\":${now%%[!0-9]*}/")" "$lines" ;;
            esac
            [ -z "$OWN" ] || first=$(printf '%s\n' "$first" | sed "s/\"revision\":[0-9]*/$(printf '%s\n' "$line" | grep -o '"revision":[0-9]*')/")
            printf '%s\n' "$first"
        done"#;
    let steps = json!([
        {"workspace": {"name": "a"}},
        {"put": {"memory": "kept", "workspace": "a", "category": "DECISION", "summary": "whiskey",
            "rationale": "the first text", "writer": "assistant", "lineage": "kept"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [2],
            "sources": ["memory"], "operations": ["read"], "expect": {"bound": {}}}},
        {"correct": {"memory": "kept", "summary": "whiskey", "rationale": "the corrected text"}},
        {"read": {"gateway": "g", "source": "memory", "key": {"first": "kept"}, "deadline_ms": 1000,
            "expect": {"outcome": "changed", "memory": "kept"}}},
    ]);
    let case: Case = serde_json::from_value(json!({"name": "followed", "steps": steps})).unwrap();
    let scratch = scratch("through-program-follows");
    let [followed, own] = ["", "1"].map(|own| {
        let program = ["sh", "-c", FOLLOWS, "sh"].map(OsString::from).to_vec();
        let env = vec![
            ("SCRATCH".into(), scratch.clone().into()),
            ("OWN".into(), own.into()),
        ];
        let inner = ScriptedProvider::both_versions();
        let provider = ThroughProgram::new(inner, program, env, scratch.clone());
        let mut provider = provider.varied(&[Variation::Unfit]);
        let report = run(&mut provider, std::slice::from_ref(&case), HOST_REVISION);
        report.cases[0].result.clone()
    });
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    assert_eq!(followed, CaseResult::Pass);
    let CaseResult::Fail { reason, .. } = own else {
        panic!("{own:?} is a failure");
    };
    let said = "the client's program delivered an answer that the contract has it discard, for its key and revision, of `changed` to the pair that was asked";
    assert_eq!(reason, format!("the program failed: {said}"));
}

/// A gateway of a later build answers one of two sources with an outcome this crate does not know, beside a result.
/// Rejects a filter that writes the result beside the fallback `unavailable`: the client behind it discards that line
/// and answers `unavailable` for both sources, at its deadline.
#[test]
fn a_second_client_reads_the_filter_s_line_for_a_result_beside_an_unknown_outcome() {
    const GATEWAY: &str = r#"
        while IFS= read -r line; do
            id=${line#*'"request_id":"'}
            printf '{"request_id":"%s",%s}\n' "${id%%'"'*}" "$ANSWER"
        done"#;
    let answer = r#""results":[{"source":"memory","key":"k-1","revision":1},{"source":"notes","key":"k-2","revision":2}],"sources":[{"source":"memory","outcome":"sampled"},{"source":"notes","outcome":"complete","freshness":"current"}]"#;
    let mut filter = Command::new(client_filter());
    filter.args(["sh", "-c", GATEWAY]).env("ANSWER", answer);
    let mut client = Client::spawn(&mut filter).expect("the filter starts");
    let reply = client.find(FindRequest {
        request_id: String::new(),
        handle: "h".to_owned(),
        query: "q".to_owned(),
        sources: vec!["memory".to_owned(), "notes".to_owned()],
        limit: 5,
        deadline_ms: 5000,
        candidates: None,
    });
    let Reply::Answer(answer) = reply else {
        panic!("the filter's line is delivered");
    };
    let expected = json!({
        "results": [{"source": "notes", "key": "k-2", "revision": 2}],
        "sources": [
            {"source": "memory", "outcome": "unavailable"},
            {"source": "notes", "outcome": "complete", "freshness": "current"},
        ],
    });
    assert_eq!(serde_json::to_value(answer.body).unwrap(), expected);
}

/// A program that does not start its gateway command within the form's bound fails its gateway's first step at
/// the bound, with an error that names it. The program sees both named pipes in a directory under the caller's,
/// and starts its relay three seconds after its start, in a process of its own; behind the step no far end holds the
/// wrapped provider, which comes back, and neither the pipes, nor the late process's mark, nor a file of the late
/// relay stay in the caller's directory. A form with no bound fails this on the reason: its step waits for the late
/// relay and fails with no answer line. So does a form that kills the program alone, whose late process leaves its
/// mark, and one that leaves the pipes where the late relay's redirection makes a file.
#[test]
fn a_program_that_never_starts_its_gateway_command_fails_its_first_step_at_the_bound() {
    // The bound stands below the late start, and the look at the directory a margin behind that.
    const BOUND: Duration = Duration::from_millis(900);
    const LATE_S: u64 = 3;
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let scratch = scratch("through-program-bound");
    let seen = scratch.join("seen");
    // The program's arguments behind its script are `-c`, the relay, `sh` and the two pipes.
    let late = format!(
        r#"[ -p "$4" ] && [ -p "$5" ] && printf '%s\n' "$4" "$5" "$(ls -ld "${{4%/*}}")" > "$SEEN"
        (sleep {LATE_S}; : > "$SEEN.late"; exec sh "$@") &
        exec cat > /dev/null"#
    );
    let program = vec!["sh".into(), "-c".into(), late.into()];
    let env = vec![("SEEN".into(), seen.clone().into_os_string())];
    let mut provider = ThroughProgram::new(ScriptedProvider::new(), program, env, scratch.clone())
        .with_start_wait(BOUND);
    let began = Instant::now();
    let report = run(&mut provider, &cases[..1], HOST_REVISION);
    let took = began.elapsed();
    let before = entries(&scratch);
    // `into_inner` panics while a far end still holds the wrapped provider.
    drop(provider.into_inner().expect("each program ends"));
    std::thread::sleep(Duration::from_secs(LATE_S) + Duration::from_millis(500));
    let left = entries(&scratch);
    let pipes = std::fs::read_to_string(&seen).unwrap_or_default();
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    let result = &report.cases[0].result;
    let CaseResult::Fail { reason, .. } = result else {
        panic!("the case does not fail: {result:?}");
    };
    assert!(reason.contains(&format!("within {BOUND:?}")), "{reason}");
    let bounded = BOUND..Duration::from_secs(LATE_S);
    assert!(bounded.contains(&took), "the step took {took:?}");
    let pipes: Vec<&str> = pipes.lines().collect();
    let [answers, requests, mode] = pipes.as_slice() else {
        panic!("the pipes the program saw and their directory: {pipes:?}");
    };
    assert!(
        mode.starts_with("drwx------"),
        "the pipes' directory: {mode}"
    );
    for pipe in [answers, requests] {
        assert!(Path::new(pipe).starts_with(&scratch), "{pipe}");
        assert!(!Path::new(pipe).exists(), "{pipe} stays");
    }
    assert_eq!(before, ["seen"], "what stays behind the failed step");
    assert_eq!(left, ["seen"], "what stays in the caller's directory");
}

/// The scripted provider, which fails every Find and Read, a Bind on the gateway [`UNBOUND`] and a close of the gateway
/// [`UNCLOSED`] with [`FAILED`], binds the gateway [`AT_3`] at version 3 and [`REISSUED`] under one handle, waits its second field for a Bind's answer
/// and twice that for work, lists in its third each Bind, each request of version 2, each close and each restart of the store it takes, and holds
/// each other request and a Bind on the gateway [`HELD`] for its fourth before it answers. It holds the first Find, or
/// Bind on [`AT_3`], until its fifth, where one is given, takes a message. The list, the last call first, stands as what
/// it passed over too. What it answered in a gateway's place it counts from [`ANSWERED`] on, three for each entry of the list.
/// On the gateways [`LEASING`] and [`LEASING_LONG`] it answers each `capture` itself, with a piece whose `work_id` is the
/// list's length and, on the second, whose texts are the longest that the contract takes.
struct Failing(
    ScriptedProvider,
    Duration,
    Vec<&'static str>,
    Duration,
    Option<std::sync::mpsc::Receiver<()>>,
);

/// A [`Failing`] with `bind_wait` that holds no call.
fn failing(bind_wait: Duration) -> Failing {
    Failing(
        ScriptedProvider::new(),
        bind_wait,
        Vec::new(),
        Duration::ZERO,
        None,
    )
}

const FAILED: &str = "a call the provider fails";
/// A digest that is that of no build.
const PROGRAM: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
/// What a [`Failing`] has counted ahead of its first call.
const ANSWERED: usize = 5;
const UNBOUND: &str = "a gateway whose Bind the provider fails";
const HELD: &str = "a gateway whose Bind the provider holds";
const UNCLOSED: &str = "a gateway whose close the provider fails";
const REISSUED: &str = "a gateway whose every Bind the provider answers with one handle";
const AT_3: &str = "a gateway whose Bind the provider binds at version 3";
const LEASING: &str = "a gateway whose every `capture` the provider answers with a new piece";
const LEASING_LONG: &str =
    "a gateway whose every `capture` the provider answers with a new long piece";

impl Provider for Failing {
    fn build_identity(&self) -> String {
        self.0.build_identity()
    }

    fn program(&self) -> Option<String> {
        Some(PROGRAM.to_owned())
    }

    fn answered_in_place(&self) -> usize {
        ANSWERED + 3 * self.2.len()
    }

    fn passed_over(&self) -> Vec<String> {
        self.2.iter().rev().map(|&call| call.to_owned()).collect()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.0.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.0.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        if *state == StoreState::Restarted {
            self.2.push("restart");
        }
        self.0.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        self.2.push("bind");
        if gateway == UNBOUND {
            return Err(ProviderError(FAILED.to_owned()));
        }
        if gateway == HELD {
            std::thread::sleep(self.3);
        }
        let mut answer = self.0.bind(gateway, request)?;
        if let (REISSUED, BindBody::Bound { handle, .. }) = (gateway, &mut answer.body) {
            "one handle".clone_into(handle);
        }
        if gateway == AT_3 {
            let gate = self.4.take();
            gate.map(|gate| gate.recv_timeout(Duration::from_secs(30)));
            if let BindBody::Bound { version, .. } = &mut answer.body {
                *version = 3;
            }
        }
        Ok(answer)
    }

    fn reach(
        &mut self,
        gateway: &str,
        request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        self.2.push("reach");
        std::thread::sleep(self.3);
        self.0.reach(gateway, request)
    }

    fn end(
        &mut self,
        gateway: &str,
        request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        self.2.push("end");
        std::thread::sleep(self.3);
        self.0.end(gateway, request)
    }

    fn write(
        &mut self,
        gateway: &str,
        request: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        self.2.push("write");
        std::thread::sleep(self.3);
        self.0.write(gateway, request)
    }

    fn capture(
        &mut self,
        gateway: &str,
        request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        self.2.push("capture");
        std::thread::sleep(self.3);
        let (system, prompt) = match gateway {
            LEASING => ("a system".to_owned(), "a prompt".to_owned()),
            LEASING_LONG => (
                "s".repeat(MAX_WORK_SYSTEM_BYTES),
                "p".repeat(MAX_WORK_PROMPT_BYTES),
            ),
            _ => return self.0.capture(gateway, request),
        };
        let work = LeasedWork {
            work_id: self.2.len().to_string(),
            system,
            prompt,
            max_output_tokens: 1,
            lease_ms: 90_000,
        };
        let body = CaptureBody::Answered(CaptureOutcome::Work(work));
        let request_id = Some(request.request_id.clone());
        Ok(CaptureAnswer { request_id, body })
    }

    fn find(&mut self, _: &str, _: &Sent<FindRequest>) -> Result<FindAnswer, ProviderError> {
        std::thread::sleep(self.3);
        let gate = self.4.take();
        gate.map(|gate| gate.recv_timeout(Duration::from_secs(30)));
        Err(ProviderError(FAILED.to_owned()))
    }

    fn read(&mut self, _: &str, _: &Sent<ReadRequest>) -> Result<ReadAnswer, ProviderError> {
        std::thread::sleep(self.3);
        Err(ProviderError(FAILED.to_owned()))
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.2.push("close");
        if gateway == UNCLOSED {
            return Err(ProviderError(FAILED.to_owned()));
        }
        self.0.close(gateway)
    }

    fn bind_wait(&self) -> Duration {
        self.1
    }

    fn work_wait(&self) -> Duration {
        2 * self.1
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
    let raw = |step: &Step| match step {
        Step::Bind(call) => !call.extra.is_empty(),
        Step::Find(call) => !call.extra.is_empty(),
        Step::Read(call) => !call.extra.is_empty(),
        _ => false,
    };
    let decoded = |case: &Case| case.name != refused && !case.steps.iter().any(raw);
    let cases: Vec<Case> = (load_cases(&fixtures_dir())
        .expect("the case files load")
        .into_iter())
    .filter(decoded)
    .collect();
    let asked =
        |case: &Case| (case.steps.iter()).any(|step| matches!(step, Step::Find(_) | Step::Read(_)));
    let unbounded = Duration::from_secs(120);
    let direct = run(&mut failing(unbounded), &cases, HOST_REVISION);
    let scratch = scratch("through-program-failing");
    let filter = vec![client_filter().into_os_string()];
    let failing = failing(unbounded);
    let mut provider = ThroughProgram::new(failing, filter, Vec::new(), scratch.clone());
    let through = run(&mut provider, &cases, HOST_REVISION);
    drop(provider.into_inner().expect("each program ends"));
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

/// Step 1 reports the caller's mode 0777 scratch directory as writable by others; the directory remains empty. So
/// does a directory given through a link that others and not its owner may write, mode 0577, with that same reason:
/// a form that made its pipes' directory ahead of the rule fails there on the reason, with what that making said.
#[test]
fn a_caller_s_directory_that_others_may_write_is_refused() {
    for (mode, linked) in [(0o777, false), (0o577, true)] {
        let scratch = scratch("through-program-shared-parent");
        let (shared, link) = (scratch.join("shared"), scratch.join("link"));
        std::fs::create_dir(&shared).expect("a directory");
        std::os::unix::fs::symlink(&shared, &link).expect("a link");
        let others = std::os::unix::fs::PermissionsExt::from_mode(mode);
        std::fs::set_permissions(&shared, others).expect("the directory's mode");
        let filter = vec![client_filter().into_os_string()];
        let given = if linked { link } else { shared.clone() };
        let mut provider = ThroughProgram::new(ScriptedProvider::new(), filter, Vec::new(), given);
        let report = run(&mut provider, &bind_and_close(), HOST_REVISION);
        drop(provider.into_inner().expect("each program ends"));
        let left = entries(&shared);
        let resolved = std::fs::canonicalize(&shared).expect("the directory resolves");
        std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
        let results: Vec<&CaseResult> = report.cases.iter().map(|case| &case.result).collect();
        let [CaseResult::Fail { step, reason }] = results.as_slice() else {
            panic!("{results:?}");
        };
        let refused = format!("others may write {}, mode {mode:o}", resolved.display());
        assert_eq!(
            (
                *step,
                reason.contains(&refused),
                reason.starts_with("the provider failed: ")
            ),
            (Some(1), true, true),
            "{reason}"
        );
        assert_eq!(left, Vec::<String>::new(), "what stays in it");
    }
}

/// A case of one Bind on a gateway `g` and that gateway's close.
fn bind_and_close() -> Vec<Case> {
    let case = json!({"name": "a bind and a close", "steps": [
        {"workspace": {"name": "a"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
            "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {}}}},
        {"close": {"gateway": "g"}}
    ]});
    vec![serde_json::from_value(case).expect("a case")]
}

/// Runs `cases` through `program` on the scripted provider with `bind_wait`, and returns each case's result, the
/// run's time and what stays in the caller's directory behind the run, ahead of the provider's drop.
fn through(
    name: &str,
    program: Vec<std::ffi::OsString>,
    bind_wait: Duration,
    cases: &[Case],
) -> (Vec<CaseResult>, Duration, Vec<String>) {
    let scratch = scratch(&format!("through-program-{name}"));
    let failing = failing(bind_wait);
    let mut provider = ThroughProgram::new(failing, program, Vec::new(), scratch.clone());
    let began = Instant::now();
    let report = run(&mut provider, cases, HOST_REVISION);
    let took = began.elapsed();
    let left = entries(&scratch);
    drop(provider.into_inner().expect("each program ends"));
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    (
        report.cases.into_iter().map(|case| case.result).collect(),
        took,
        left,
    )
}

/// A gateway's close ends its program, which exits with 0, and removes its named pipes. A program that breaks a
/// rule of the form fails the step where it does, and leaves no pipe either: one whose answer holds a member the
/// contract does not define fails the Bind, and one that ends with 3, or writes a line behind its last answer,
/// fails the close. So does a program whose helper writes that line a second behind the program's exit, which the
/// wait for the output's end alone reads, and one whose helper holds the output open past the close's 10 s. A form
/// that let any of them through, or removed the pipes only at the next `open`, fails this. Behind each failed step no
/// process of the program's group is left, and no thread of this process reads the program's output: not for the
/// helper that outlives a program which ends with 3 and holds none of its pipes, nor the one that lives on behind
/// its line, nor the one that holds the output. A form that left the group of a program it had reaped alone finds
/// each of the three, and a reader for each of the last two.
#[test]
fn a_close_removes_the_pipes_and_a_program_that_breaks_the_form_s_rules_fails_its_step() {
    let filter = client_filter().into_os_string();
    let wait = Duration::from_secs(120);
    let (results, _, left) = through("closed", vec![filter.clone()], wait, &bind_and_close());
    assert_eq!(results, [CaseResult::Pass]);
    assert_eq!(left, Vec::<String>::new(), "what a close leaves");
    let ids = scratch("through-program-broken-ids");
    let broken = [
        (
            r#""$0" "$@" | while IFS= read -r line; do printf '%s\n' "{\"via\":1,${line#?}"; done"#,
            (
                1,
                "answer holds what its decoding does not keep, first at `via`",
            ),
        ),
        (
            r#"sleep 30 > /dev/null 2>&1 & "$0" "$@"; exit 3"#,
            (2, "ended with exit status: 3"),
        ),
        (
            r#""$0" "$@"; printf '%s\n' '{"refusal":"malformed_request"}'"#,
            (2, "wrote a line no step asked for"),
        ),
        (
            r#""$0" "$@"; yes '{"refusal":"malformed_request"}' | head -n 100000"#,
            (2, "wrote a line no step asked for"),
        ),
        (
            r#""$0" "$@"; ( sleep 1; printf '%s\n' '{"refusal":"malformed_request"}'; sleep 30 ) 2> /dev/null &"#,
            (2, "wrote a line no step asked for"),
        ),
        (
            r#""$0" "$@"; sleep 30 2> /dev/null &"#,
            (2, "output stayed open behind its exit"),
        ),
    ];
    let mut stayed = Vec::new();
    for (script, (at, said)) in broken {
        let id = ids.join("id").display().to_string();
        let recorded = format!("echo \"$$\" > '{id}'; readlink /proc/$$/fd/1 >> '{id}'; {script}");
        let program = vec!["sh".into(), "-c".into(), recorded.into(), filter.clone()];
        let (results, _, left) = through("broken", program, wait, &bind_and_close());
        let recorded = std::fs::read_to_string(id).expect("the program's id and its output");
        let (group, output) = recorded.split_once('\n').expect("two lines");
        let [CaseResult::Fail { step, reason }] = results.as_slice() else {
            panic!("{script}: {results:?}");
        };
        assert_eq!(*step, Some(at), "{script}: {reason}");
        let by_the_program = reason.starts_with("the program failed: ") && reason.contains(said);
        assert!(by_the_program, "{script}: {reason}");
        assert_eq!(left, Vec::<String>::new(), "{script}: what stays");
        stayed.push((script, left_in(group, SETTLED), read_here(output.trim())));
    }
    std::fs::remove_dir_all(&ids).expect("the scratch directory goes");
    stayed.retain(|(_, group, read)| group + read > 0);
    assert!(stayed.is_empty(), "processes and readers left: {stayed:?}");
}

const SETTLED: Duration = Duration::from_secs(5);

/// What `count` gives once it gives 0 or `wait` has passed.
fn settled(wait: Duration, count: impl Fn() -> usize) -> usize {
    let until = Instant::now() + wait;
    while count() > 0 && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(50));
    }
    count()
}

/// How many ends of the pipe that `/proc` shows as `pipe` this process holds, [`SETTLED`] on at the latest: the
/// thread that reads a program's output holds one until that output ends.
fn read_here(pipe: &str) -> usize {
    let held = |fd: &std::fs::DirEntry| {
        std::fs::read_link(fd.path()).is_ok_and(|to| to.as_os_str() == pipe)
    };
    let fds = || std::fs::read_dir("/proc/self/fd").expect("this process's files");
    settled(SETTLED, || fds().flatten().filter(|fd| held(fd)).count())
}

/// How many processes of the process group `group` are left once none is or `wait` has passed: the running ones,
/// and the ended ones that this process has yet to reap.
fn left_in(group: &str, wait: Duration) -> usize {
    settled(wait, || {
        let mut ps = Command::new("ps");
        let listed = ps.args(["-e", "-o", "pgid=,ppid=,stat="]).output();
        let listed = listed.expect("ps runs").stdout;
        let (listed, ours) = (
            String::from_utf8_lossy(&listed),
            std::process::id().to_string(),
        );
        let left =
            |of: &Vec<&str>| of[0] == group.trim() && (of[1] == ours || !of[2].starts_with('Z'));
        let fields = listed.lines().map(|line| line.split_whitespace().collect());
        fields.filter(left).count()
    })
}

/// Runs `cases` through `program` with `env` on the scripted provider, and returns each case's result and each Bind,
/// each close and each restart of the store the wrapped provider took.
fn calls(
    name: &str,
    program: Vec<std::ffi::OsString>,
    env: Vec<(std::ffi::OsString, std::ffi::OsString)>,
    cases: &[Case],
) -> (Vec<CaseResult>, Vec<&'static str>) {
    let scratch = scratch(&format!("through-program-{name}"));
    let failing = failing(Duration::from_secs(120));
    let mut provider = ThroughProgram::new(failing, program, env, scratch.clone());
    let report = run(&mut provider, cases, HOST_REVISION);
    let Failing(_, _, calls, _, _) = provider.into_inner().expect("each program ends");
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    let results = report.cases.into_iter().map(|case| case.result).collect();
    (results, calls)
}

/// A close reaches the wrapped provider only where a line of the program's client reached it: behind a Bind that the
/// filter refuses itself the wrapped provider takes no close, and behind a Bind it served, one. A form that
/// forwarded every close fails the first; the second shows that the list sees a close.
#[test]
fn a_close_reaches_the_wrapped_provider_only_behind_a_line_that_reached_it() {
    let refused = json!({"name": "a bind the program refuses and a close", "steps": [
        {"workspace": {"name": "a"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
            "sources": ["memory"], "operations": ["find", "read"], "extra": {"harness": "cli"},
            "expect": {"refused": "malformed_request"}}},
        {"close": {"gateway": "g"}}
    ]});
    let refused: Vec<Case> = vec![serde_json::from_value(refused).expect("a case")];
    let filter = vec![client_filter().into_os_string()];
    let unreached = calls("unreached", filter.clone(), Vec::new(), &refused);
    assert_eq!(unreached, (vec![CaseResult::Pass], Vec::new()));
    let reached = calls("reached", filter, Vec::new(), &bind_and_close());
    assert_eq!(reached, (vec![CaseResult::Pass], vec!["bind", "close"]));
}

/// The report of a run that passes lists what its provider passed over, as it stands behind the run and in its order, at
/// the interface and through each wrapping provider, and holds the provider's program and what the run added to its count
/// of calls answered in a gateway's place. Rejects a report with no list of the provider's, with the list or the count from
/// ahead of the cases or with a sorted one, one with the count of the provider's whole life, a run that a list fails, and a
/// wrapping provider that keeps the trait's empty default of any of the three.
#[test]
fn the_report_lists_what_the_provider_passed_over_through_each_wrapping_provider() {
    let failing = || failing(Duration::from_secs(120));
    let scratch = scratch("through-program-passed-over");
    let filter = vec![client_filter().into_os_string()];
    let mut client = ThroughClient::new(failing(), Client::new);
    let mut program = ThroughProgram::new(failing(), filter, Vec::new(), scratch.clone());
    let providers: [&mut dyn Provider; 3] = [&mut failing(), &mut client, &mut program];
    let reports = providers.map(|it| run(it, &bind_and_close(), HOST_REVISION));
    drop(program);
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    for report in reports {
        assert!(report.passed, "{report:?}");
        assert_eq!(json!(report)["passed_over"], json!(["close", "bind"]));
        assert_eq!(report.program.as_deref(), Some(PROGRAM));
        assert_eq!(report.answered_in_place, 6);
    }
}

/// The pinned build has one `program`, the digest of its own `eidnara-host`, behind a program that stands between the suite
/// and it, and behind a launcher of the test's own that was told the program; `tests/release.rs` holds the run at the
/// interface to the same one. The `build` of each run stays what its provider was made from. Rejects the digest of the build
/// file or of the launcher in the program's place.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn the_pinned_build_has_one_program_through_a_program_and_behind_another_launcher() {
    use portable_conformance::{BuildProvider, Launch};
    use sha2::Digest as _;
    // The digest that `tests/release.rs` holds too, beside the line of shell that prints it.
    const PROGRAM: &str = "18d4e5c6d6b0c4ae67a976e70f1a1646f3621bbbd827d082f2acb13fa7c382e0";
    let sha256 = |bytes: &[u8]| format!("{:x}", sha2::Sha256::digest(bytes));
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest = std::fs::read(repository.join("release/contract-release.json"));
    let manifest: serde_json::Value =
        serde_json::from_slice(&manifest.expect("the manifest")).expect("JSON");
    // A short name, since a data root holds at most 84 bytes.
    let scratch = scratch("pinned");
    let [one, other] = ["1", "2"].map(|name| {
        let root = scratch.join(name);
        let mut private = std::fs::DirBuilder::new();
        std::os::unix::fs::DirBuilderExt::mode(&mut private, 0o700);
        private.create(&root).expect("a data root");
        root
    });

    let released = BuildProvider::from_release(&repository, &one).expect("the pinned build");
    let filter = vec![client_filter().into_os_string()];
    let mut provider = ThroughProgram::new(released, filter, Vec::new(), scratch.clone());
    let between = run(&mut provider, &bind_and_close(), HOST_REVISION);
    let mut released = provider.into_inner().expect("each program ends");
    released.stop().expect("the daemon stops");

    // Outside both providers' directories, so that a second daemon whose stop fails keeps the program that stops it.
    let build = scratch.join("build");
    std::fs::rename(one.join("portable-conformance/build"), &build).expect("the build moves");
    drop(released);
    let payload = build.join("build");
    let host = payload.join("payload/bin/eidnara-host");
    let launcher = scratch.join("launcher");
    let text = "#!/bin/sh\nexec \"$HOST\" \"$@\"\n";
    std::fs::write(scratch.join("text"), text).expect("the launcher's text");
    // Another process makes the program, so none that this one starts holds it open for writing.
    let made = Command::new("install")
        .args(["-m", "700"])
        .args([&scratch.join("text"), &launcher])
        .status();
    assert!(made.expect("`install` runs").success());
    let canonical = std::fs::read(payload.join("payload-manifest.json")).expect("the payload");
    let canonical = canonical.strip_suffix(b"\n").unwrap_or(&canonical);
    let launch = Launch {
        launcher,
        start_args: vec![
            "--payload-dir".into(),
            payload.into_os_string(),
            "--payload-manifest-digest".into(),
            sha256(canonical).into(),
        ],
        env: vec![("HOST".into(), host.clone().into_os_string())],
    };
    let mut provider = BuildProvider::new(launch, &other).expect("the launcher");
    provider.name_program(&host).expect("the program");
    let launched = run(&mut provider, &bind_and_close(), HOST_REVISION);
    provider.stop().expect("the daemon stops");
    drop(provider);
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");

    let pinned = manifest["build"]["sha256"].as_str().expect("a digest");
    for (report, build) in [(between, pinned), (launched, &sha256(text.as_bytes()))] {
        assert!(report.passed, "{report:?}");
        assert_eq!(report.build, build);
        assert_eq!(report.program.as_deref(), Some(PROGRAM));
    }
}

/// A restart of the store that a case states behind its gateway's close reaches the wrapped provider, behind that close.
/// A form that took the step itself would pass each case file whose answers do not show that a store stopped.
#[test]
fn a_restart_of_the_store_reaches_the_wrapped_provider() {
    let mut restarted = bind_and_close();
    restarted[0].steps.push(Step::Store(StoreState::Restarted));
    let filter = vec![client_filter().into_os_string()];
    let ran = calls("restarted", filter, Vec::new(), &restarted);
    let took = vec!["bind", "close", "restart"];
    assert_eq!(ran, (vec![CaseResult::Pass], took));
}

/// A line that reaches the far end behind its program's end reaches no provider. A helper of the program holds the
/// requests' pipe open past the gateway's close, waits until the program is gone and a second more, by when the
/// close has retired the far end, writes a Bind line into the pipe, and marks `SEEN` where the pipe took the line.
/// The wrapped provider takes the case's one Bind and its close; a form that ended a program without retiring its
/// far end would hand it the late Bind too.
#[test]
fn a_line_behind_its_program_s_end_reaches_no_provider() {
    let late = r#"( exec 3> "$6"; while kill -0 "$$" 2> /dev/null; do sleep 1; done; sleep 1
        printf '%s\n' "$LATE" >&3 && : > "$SEEN" ) > /dev/null 2>&1 &
        exec "$0" "$@""#;
    let line = serde_json::to_string(&Request::Bind(bind("late"))).expect("a request encodes");
    let marks = scratch("through-program-late-line-seen");
    let seen = marks.join("seen");
    let filter = client_filter().into_os_string();
    let program = vec!["sh".into(), "-c".into(), late.into(), filter];
    let env = vec![
        ("LATE".into(), line.into()),
        ("SEEN".into(), seen.clone().into_os_string()),
    ];
    let ran = calls("late-line", program, env, &bind_and_close());
    // The helper marks `SEEN` behind its write, which ends the far end and so the close.
    let until = Instant::now() + Duration::from_secs(5);
    while !seen.exists() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
    }
    let written = seen.exists();
    std::fs::remove_dir_all(&marks).expect("the scratch directory goes");
    assert!(written, "the pipe took the late line");
    assert_eq!(ran, (vec![CaseResult::Pass], vec!["bind", "close"]));
}

/// Ending a program waits for its far end to leave the wrapped provider. The provider holds a Find of a 3000 ms
/// deadline for 6 s, past the `unavailable` that the filter writes for its client 3.25 s after the client took the
/// Find, which the Find returns; `into_inner` then returns the provider once the call has ended. A form that ended
/// the program without that wait would panic there on a far end that still serves.
#[test]
fn the_wrapped_provider_comes_back_behind_a_call_that_outlasts_its_step() {
    let scratch = scratch("through-program-outlasts");
    let hold = Duration::from_secs(6);
    let mut holding = failing(Duration::from_secs(120));
    holding.3 = hold;
    let filter = vec![client_filter().into_os_string()];
    let mut provider = ThroughProgram::new(holding, filter, Vec::new(), scratch.clone());
    let Request::Find(mut request) = find("f-1") else {
        panic!("a Find");
    };
    request.deadline_ms = 3000;
    let sent = sent(request);
    let began = Instant::now();
    let answer = provider.find("g", &sent);
    let answered = began.elapsed();
    drop(provider.into_inner().expect("each program ends"));
    let back = began.elapsed();
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    assert_eq!(answer.ok(), Some(unavailable_find("f-1")));
    assert!(answered < hold, "the Find returned at {answered:?}");
    assert!(back >= hold, "the provider came back at {back:?}");
}

/// A Bind waits the wrapped provider's `bind_wait` for the program's answer, here 3 s, behind a program that
/// starts its relay and never answers: a form that waited a bound of its own, the 10 s start wait or the default
/// 120 s, fails this. The program's shell holds its output open, also where `sh` runs its last command in its own
/// place. The form names the same wait as its own `bind_wait`, to a client that stands around it, and the same `work_wait`; a form that kept
/// the interface's defaults of 120 s and of none fails that.
#[test]
fn a_bind_waits_the_wrapped_provider_s_bind_wait_for_the_program_s_answer() {
    let silent = r#"sh "$@" < /dev/null > /dev/null & cat > /dev/null; exit 0"#;
    let program = ["sh", "-c", silent].map(Into::into).to_vec();
    let wait = Duration::from_secs(3);
    let (results, took, left) = through("silent", program, wait, &bind_and_close());
    let [CaseResult::Fail { step, reason }] = results.as_slice() else {
        panic!("{results:?}");
    };
    assert_eq!(
        (*step, reason.contains("wrote no answer line")),
        (Some(1), true),
        "{reason}"
    );
    let bounded = wait..wait + Duration::from_secs(5);
    assert!(bounded.contains(&took), "the Bind took {took:?}");
    assert_eq!(
        left,
        Vec::<String>::new(),
        "what stays behind the failed step"
    );
    let failing = failing(wait);
    let form = ThroughProgram::new(failing, Vec::new(), Vec::new(), PathBuf::new());
    assert_eq!(form.bind_wait(), wait, "the form's own Bind wait");
    assert_eq!(form.work_wait(), 2 * wait, "the form's own wait for work");
}

/// The form reads a program's answer line up to the contract's bound: behind a program that writes `MAX_LINE_BYTES`
/// bytes with no line feed and keeps its output open, the Bind fails at once with an answer that does not decode. A
/// form that read with no bound, or one byte past it, would wait the whole Bind wait for the line's end.
#[test]
fn an_answer_line_past_the_contract_s_bound_fails_its_step_at_the_bound() {
    let kib = MAX_LINE_BYTES / 1024;
    let long = format!(
        r#"sh "$@" < /dev/null > /dev/null &
        IFS= read -r line; dd if=/dev/zero bs=1024 count={kib} 2> /dev/null | tr '\0' x
        cat > /dev/null; exit 0"#
    );
    let program = vec!["sh".into(), "-c".into(), long.into()];
    let wait = Duration::from_secs(30);
    let (results, took, left) = through("long", program, wait, &bind_and_close());
    let [CaseResult::Fail { step, reason }] = results.as_slice() else {
        panic!("{results:?}");
    };
    let said = "the program failed: the program's answer does not decode";
    assert_eq!((*step, reason.as_str()), (Some(1), said));
    assert!(took < wait, "the Bind took {took:?}");
    assert_eq!(
        left,
        Vec::<String>::new(),
        "what stays behind the failed step"
    );
}

const START_BOUND: Duration = Duration::from_millis(900);

/// The tuple contains the case result, the elapsed run time, the scratch directory's entries before the provider's
/// teardown, and whether `SEEN` exists 3.5 s after it.
fn at_the_bound(name: &str, script: &str) -> (CaseResult, Duration, Vec<String>, bool) {
    let scratch = scratch(&format!("through-program-{name}"));
    let seen = scratch.join("seen");
    let program = vec!["sh".into(), "-c".into(), script.into()];
    let env = vec![("SEEN".into(), seen.clone().into_os_string())];
    let mut provider = ThroughProgram::new(ScriptedProvider::new(), program, env, scratch.clone())
        .with_start_wait(START_BOUND);
    let began = Instant::now();
    let report = run(&mut provider, &bind_and_close(), HOST_REVISION);
    let took = began.elapsed();
    let left = entries(&scratch);
    drop(provider.into_inner().expect("each program ends"));
    std::thread::sleep(Duration::from_millis(3500));
    let marked = seen.exists();
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    let case = report.cases.into_iter().next().expect("one case");
    (case.result, took, left, marked)
}

fn failed_at_the_bound(result: &CaseResult, took: Duration, left: &[String]) {
    let CaseResult::Fail { step, reason } = result else {
        panic!("the case does not fail: {result:?}");
    };
    let bound = reason.starts_with("the program failed: ")
        && reason.contains(&format!("within {START_BOUND:?}"));
    assert_eq!((*step, bound), (Some(1), true), "{reason}");
    assert!(took < Duration::from_millis(2500), "the step took {took:?}");
    assert_eq!(
        left,
        Vec::<String>::new(),
        "what stays behind the failed step"
    );
}

/// The background helper keeps the requests' pipe open after the program exits. If the helper survives its 3 s
/// sleep, it creates the file `SEEN` names; the step fails at the bound, and the helper ends with the group.
#[test]
fn a_helper_of_a_program_that_exited_ends_with_its_group_at_the_failed_step() {
    let script = r#"( exec 3> "$5"; sleep 3; : > "$SEEN" ) & IFS= read -r line; exit 0"#;
    let (result, took, left, marked) = at_the_bound("helper", script);
    failed_at_the_bound(&result, took, &left);
    assert!(!marked, "the helper outlived its group's kill");
}

/// The 4096 empty requests exercise the far end's refusals with an unread answers' pipe; the step fails at the bound,
/// and `run` returns in under 2.5 s.
#[test]
fn a_far_end_released_behind_lines_it_refuses_leaves_at_the_bound() {
    let script = r#"yes '' | head -n 4096 > "$5"; exec cat > /dev/null"#;
    let (result, took, left, _) = at_the_bound("refused", script);
    failed_at_the_bound(&result, took, &left);
}

/// `SEEN` marks completion of the output flood.
#[test]
fn a_program_that_floods_its_output_waits_on_it() {
    let script =
        r#"IFS= read -r line; yes '{}' | head -n 100000; : > "$SEEN"; exec cat > /dev/null"#;
    let (result, took, left, marked) = at_the_bound("flood", script);
    failed_at_the_bound(&result, took, &left);
    assert!(!marked, "the program wrote all its lines");
}

/// The start wait is the bound it names: behind a bound of 3 s, a program that starts the filter, and with it the
/// relay, 5 s after its own start fails its Bind with the bound in the error. A form that waited twice the bound it
/// names would find the relay open at 5 s and pass the Bind.
#[test]
fn a_program_that_starts_its_gateway_command_behind_the_bound_fails_its_step() {
    const BOUND: Duration = Duration::from_secs(3);
    let scratch = scratch("through-program-late");
    let late = r#"sleep 5; exec "$0" "$@""#;
    let filter = client_filter().into_os_string();
    let program = vec!["sh".into(), "-c".into(), late.into(), filter];
    let scripted = ScriptedProvider::new();
    let mut provider =
        ThroughProgram::new(scripted, program, Vec::new(), scratch.clone()).with_start_wait(BOUND);
    let report = run(&mut provider, &bind_and_close(), HOST_REVISION);
    drop(provider.into_inner().expect("each program ends"));
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    let result = &report.cases[0].result;
    let CaseResult::Fail { step, reason } = result else {
        panic!("the case does not fail: {result:?}");
    };
    let bound = reason.contains(&format!("within {BOUND:?}"));
    assert_eq!((*step, bound), (Some(1), true), "{reason}");
}

/// A line of the program's that has reached the form ahead of a step's line fails that step. The program answers
/// its first line with two lines; the first Bind takes one, and the second Bind, half a second later so that the
/// other line has arrived, fails with the line no step asked for. A form that took the held line as the second
/// Bind's answer would return it.
#[test]
fn a_line_the_program_wrote_ahead_of_a_step_fails_that_step() {
    let twice = r#"sh "$@" < /dev/null > /dev/null &
        IFS= read -r line; printf '%s\n' '{"refusal":"malformed_request"}' '{"refusal":"malformed_request"}'
        exec cat > /dev/null"#;
    let scratch = scratch("through-program-ahead");
    let program = ["sh", "-c", twice].map(Into::into).to_vec();
    let scripted = ScriptedProvider::new();
    let mut provider = ThroughProgram::new(scripted, program, Vec::new(), scratch.clone());
    let first = provider.bind("g", &a_bind());
    std::thread::sleep(Duration::from_millis(500));
    let second = provider.bind("g", &a_bind());
    drop(provider.into_inner().expect("each program ends"));
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    assert!(first.is_ok(), "the first Bind: {first:?}");
    let Err(ProviderError(reason)) = second else {
        panic!("the second Bind is answered: {second:?}");
    };
    assert_eq!(
        reason,
        "the program failed: the client's program wrote a line no step asked for"
    );
}

/// A program that has closed its input by its second line fails that step itself, at once and in words of its own.
/// Rejects a form that lays the refused write on the provider.
#[test]
fn a_program_that_closed_its_input_takes_no_line() {
    let closes = r#"sh "$@" < /dev/null > /dev/null &
        IFS= read -r line; exec < /dev/null; printf '%s\n' '{"refusal":"malformed_request"}'
        exec sleep 30"#;
    let scratch = scratch("through-program-deaf");
    let program = ["sh", "-c", closes].map(Into::into).to_vec();
    let scripted = ScriptedProvider::new();
    let mut provider = ThroughProgram::new(scripted, program, Vec::new(), scratch.clone());
    let first = provider.bind("g", &a_bind());
    let second = provider.bind("g", &a_bind()).err();
    drop(provider);
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    assert!(first.is_ok(), "the first Bind: {first:?}");
    let said = "the program failed: the client's program took no line";
    assert_eq!(second, Some(ProviderError(said.to_owned())));
}

/// A case with no close of its gateway ends its program as a close does, at the next `open` and where the provider
/// is taken apart. The program writes a line behind its Bind's answer; the first case passes, since the interface
/// has no call at a case's end, the second fails at its open with that line, and the third, on a program of its
/// own, passes and leaves the line to `into_inner`. A form that ended a program its case left open unread passes
/// all three and comes apart with no failure.
#[test]
fn a_line_behind_the_last_answer_of_a_gateway_left_open_fails_the_next_open_and_the_take_apart() {
    let surplus = r#""$0" "$@" | { IFS= read -r line; printf '%s\n' "$line" '{"refusal":"malformed_request"}'; exec cat; }"#;
    let filter = client_filter().into_os_string();
    let program = vec!["sh".into(), "-c".into(), surplus.into(), filter];
    let cases = ["one", "two", "three"].map(bind_left_open);
    let scratch = scratch("through-program-left-open");
    let scripted = ScriptedProvider::new();
    let mut provider = ThroughProgram::new(scripted, program, Vec::new(), scratch.clone());
    let report = run(&mut provider, &cases, HOST_REVISION);
    let apart = provider.into_inner().err();
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    let results: Vec<CaseResult> = report.cases.into_iter().map(|case| case.result).collect();
    let [
        CaseResult::Pass,
        CaseResult::Fail { step, reason },
        CaseResult::Pass,
    ] = &results[..]
    else {
        panic!("{results:?}");
    };
    let said = "the program failed: the program of the gateway \"g\", which its case left open: the client's \
                program wrote a line no step asked for";
    assert_eq!((*step, reason.as_str()), (None, said));
    assert_eq!(apart, Some(ProviderError(said.to_owned())));
}

/// No process of a program's group is left, running or unreaped, behind a close that passes, behind the next `open`
/// and behind the provider's drop. Each program appends its id, which is its group's, to `SEEN`, and `ended` once
/// its input has ended. The first provider's one program is closed. Each of the second's two leaves a helper that
/// holds neither its input nor its output: the first ends at the second case's open as a close asks, so `ended`
/// stands between the two ids, and the second goes at the drop. A form that killed a program its case left open
/// unasked writes no second `ended`; one that left alone the group of a program that ended well, or left a guard
/// unreaped, leaves a process.
#[test]
fn no_process_of_a_program_s_group_is_left_behind_a_close_an_open_or_a_drop() {
    let record =
        r#"echo "$$" >> "$SEEN"; $HELPER > /dev/null 2>&1 & "$0" "$@"; echo ended >> "$SEEN""#;
    let scratch = scratch("through-program-groups");
    let seen = scratch.join("seen");
    let provider = |helper: &str| {
        let filter = client_filter().into_os_string();
        let program = vec!["sh".into(), "-c".into(), record.into(), filter];
        let seen = ("SEEN".into(), seen.clone().into_os_string());
        let env = vec![seen, ("HELPER".into(), helper.into())];
        ThroughProgram::new(ScriptedProvider::new(), program, env, scratch.clone())
    };
    let (mut closed, mut open) = (provider(""), provider("sleep 30"));
    let first = run(&mut closed, &bind_and_close(), HOST_REVISION);
    let second = run(
        &mut open,
        &["one", "two"].map(bind_left_open),
        HOST_REVISION,
    );
    let ids = std::fs::read_to_string(&seen).expect("the programs' ids");
    let ids: Vec<&str> = ids.lines().collect();
    let [one, "ended", two, "ended", three] = ids.as_slice() else {
        panic!("{ids:?}");
    };
    let left = [one, two].map(|group| left_in(group, SETTLED));
    let held = left_in(three, Duration::ZERO);
    drop((closed, open));
    let dropped = left_in(three, SETTLED);
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    assert_eq!((first.passed, second.passed), (true, true));
    assert_eq!((left, held > 0, dropped), ([0, 0], true, 0));
}

/// `request` as a case sends it, with no further member.
fn sent<T>(request: T) -> Sent<T> {
    let extra = serde_json::Map::new();
    Sent { request, extra }
}

/// The Bind `b-1`, as a case sends it.
fn a_bind() -> Sent<BindRequest> {
    sent(bind("b-1"))
}

/// The Find `f-1`, as a case sends it.
fn a_find() -> Sent<FindRequest> {
    let Request::Find(request) = find("f-1") else {
        panic!("a Find");
    };
    sent(request)
}

/// A program's guard joins its group while the program is unreaped, also where the program has exited by then. The
/// program leaves a helper and exits at once: its Bind fails as that of a program with no relay, with no word of
/// the guard, and no process of its group is left. A form whose guard could not join such a group names the guard.
#[test]
fn a_program_that_exits_at_once_has_its_guard() {
    let gone = r#"echo "$$" > "$SEEN"; sleep 30 > /dev/null 2>&1 &"#;
    let scratch = scratch("through-program-gone");
    let seen = scratch.join("seen");
    let program = ["sh", "-c", gone].map(Into::into).to_vec();
    let env = vec![("SEEN".into(), seen.clone().into_os_string())];
    let scripted = ScriptedProvider::new();
    let mut provider =
        ThroughProgram::new(scripted, program, env, scratch.clone()).with_start_wait(START_BOUND);
    let bound = provider.bind("g", &a_bind());
    let group = std::fs::read_to_string(&seen).expect("the program's id");
    let left = left_in(&group, SETTLED);
    drop(provider.into_inner().expect("each program ends"));
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    let Err(ProviderError(reason)) = bound else {
        panic!("the Bind is answered");
    };
    assert_eq!((reason.contains("guard"), left), (false, 0), "{reason}");
}

/// A program that exits with 0 while its input stands open fails its gateway's close: it answers its Bind and
/// leaves, and the close half a second later names an end of its own. Its helper, which holds none of its pipes,
/// goes with its group at that close. A form that asked a close for an exit with 0 alone passes it, and one that
/// read the exit and then left the reaped program's group alone keeps the helper.
#[test]
fn a_program_that_ended_ahead_of_its_close_fails_the_close() {
    let leaves = r#"sh "$@" < /dev/null > /dev/null & sleep 30 > /dev/null 2>&1 & echo "$$" > "$SEEN"
        IFS= read -r line; printf '%s\n' '{"refusal":"malformed_request"}'"#;
    let scratch = scratch("through-program-early");
    let seen = scratch.join("seen");
    let program = ["sh", "-c", leaves].map(Into::into).to_vec();
    let env = vec![("SEEN".into(), seen.clone().into_os_string())];
    let scripted = ScriptedProvider::new();
    let mut provider = ThroughProgram::new(scripted, program, env, scratch.clone());
    let bound = provider.bind("g", &a_bind());
    std::thread::sleep(Duration::from_millis(500));
    let closed = provider.close("g");
    let group = std::fs::read_to_string(&seen).expect("the program's id");
    let left = left_in(&group, SETTLED);
    drop(provider.into_inner().expect("each program ends"));
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    assert!(bound.is_ok(), "the Bind: {bound:?}");
    let reason = closed
        .err()
        .map_or_else(String::new, |ProviderError(reason)| reason);
    assert_eq!(
        (reason.contains("ended on its own"), left),
        (true, 0),
        "{reason}"
    );
}

/// A Bind that the wrapped provider fails fails with that provider's error: the far end leaves behind the failure,
/// the filter's client returns no answer and the filter ends with none. A form that returned at the missing answer
/// line, ahead of its look at the far end's failure, names the missing line.
#[test]
fn a_bind_the_wrapped_provider_fails_fails_with_its_error() {
    let scratch = scratch("through-program-bind-fails");
    let filter = vec![client_filter().into_os_string()];
    let failing = failing(Duration::from_secs(120));
    let mut provider = ThroughProgram::new(failing, filter, Vec::new(), scratch.clone());
    let bound = provider.bind(UNBOUND, &a_bind());
    drop(provider.into_inner().expect("each program ends"));
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    assert_eq!(bound.err(), Some(ProviderError(FAILED.to_owned())));
}

/// The wrapped provider's failure stays its own where no answer of a step carries it: a close it fails behind a
/// program that ended well, a Bind it holds past its own wait, and a Find it fails behind the program's own answer, at
/// the close, the next `open` or the take-apart that finds the program ended behind its gateway. Rejects a form that
/// calls every failure of a close the program's, one that calls a late provider a silent program, and one that names
/// the program's end with the provider's failure at hand. A program that ends while the provider holds its Bind, one
/// that hands its Bind on two fifths into the wait, one that swallows the answer to a Bind that the provider gave at
/// once, with its gateway's input open or closed behind the Bind, one that hands on the first byte of its Bind and no
/// line, one that has closed its end of the answers when the provider answers, and one that swallows the answer to a
/// Find that the provider holds are at fault themselves: rejects a form that tells a late provider by its lock, one
/// that calls it late with half of its wait, one that counts a Bind as held behind its answer, behind an answer it
/// could not write, from the end of the program's lines or from a part of a line, and one that takes the rule for a
/// Bind on a Find.
#[test]
fn a_failure_of_the_wrapped_provider_outside_a_step_s_answer_stays_the_provider_s() {
    let scratch = scratch("through-program-late-failure");
    let filter = client_filter().into_os_string();
    let of = |program: &[OsString], failing: Failing| {
        ThroughProgram::new(failing, program.to_vec(), Vec::new(), scratch.clone())
    };
    let failed = Some(ProviderError(FAILED.to_owned()));

    let mut provider = of(
        std::slice::from_ref(&filter),
        failing(Duration::from_secs(120)),
    );
    let bound = provider.bind(UNCLOSED, &a_bind());
    bound.expect("the Bind is answered");
    assert_eq!(provider.close(UNCLOSED).err(), failed);

    let mut holding = failing(Duration::from_secs(1));
    holding.3 = Duration::from_secs(3);
    let mut provider = of(&[filter], holding);
    let late = "the wrapped provider did not answer the Bind within 1s";
    let bound = provider.bind(HELD, &a_bind()).err();
    assert_eq!(bound, Some(ProviderError(late.to_owned())));

    let sh = |script: &str| ["sh", "-c", script, "sh"].map(OsString::from);
    let mut holding = failing(Duration::from_secs(120));
    holding.3 = Duration::from_secs(4);
    let gone = r#"IFS= read -r line; { printf '%s\n' "$line"; exec sleep 30; } | "$@" > /dev/null & sleep 1; exit 1"#;
    let mut provider = of(&sh(gone), holding);
    let silent = "the program failed: the client's program wrote no answer line";
    let silent = Some(ProviderError(silent.to_owned()));
    assert_eq!(provider.bind(HELD, &a_bind()).err(), silent);

    // At the wait's end the provider has had the Bind for three fifths of it.
    let late = r#"IFS= read -r line; { sleep 2; printf '%s\n' "$line"; exec sleep 30; } | "$@" > /dev/null"#;
    let mut holding = failing(Duration::from_secs(5));
    holding.3 = Duration::from_secs(6);
    let mut provider = of(&sh(late), holding);
    assert_eq!(provider.bind(HELD, &a_bind()).err(), silent);

    // With a command behind its gateway the shell stays, and keeps the program's output open to the gateway's end.
    let swallows = sh(r#""$@" > /dev/null; :"#);
    let closes =
        sh(r#"IFS= read -r line; printf '%s\n' "$line" | "$@" > /dev/null; exec sleep 30"#);
    let begins = sh(r#"IFS= read -r line; { printf '{'; exec sleep 30; } | "$@" > /dev/null"#);
    for program in [&swallows, &closes, &begins] {
        let mut provider = of(program, failing(Duration::from_secs(1)));
        assert_eq!(provider.bind("g", &a_bind()).err(), silent, "{program:?}");
    }

    // The program opens the relay's pipes itself, the answers' as `$5` and the requests' as `$6`.
    let deaf = r#"IFS= read -r line; exec 4> "$6" 3< "$5"; printf '%s\n' "$line" >&4; exec 3<&-; exec sleep 30"#;
    let mut holding = failing(Duration::from_secs(1));
    holding.3 = Duration::from_millis(300);
    let mut provider = of(&sh(deaf), holding);
    assert_eq!(provider.bind(HELD, &a_bind()).err(), silent);

    let mut holding = failing(Duration::from_secs(120));
    holding.3 = Duration::from_secs(4);
    let mut provider = of(&swallows, holding);
    assert_eq!(provider.find("g", &a_find()).err(), silent);

    let leaves = leaves("f-1");
    let left = "the program of the gateway \"g\", which its case left open: ";
    type End = fn(ThroughProgram<Failing>) -> Option<ProviderError>;
    let ends: [(End, _); 3] = [
        (|mut provider| provider.close("g").err(), String::new()),
        (|mut provider| provider.open(None).err(), left.to_owned()),
        (
            |provider| provider.into_inner().err(),
            format!("the provider failed: {left}"),
        ),
    ];
    for (end, left) in ends {
        let mut holding = failing(Duration::from_secs(120));
        let (answered, gate) = std::sync::mpsc::channel();
        holding.4 = Some(gate);
        let mut provider = of(&leaves, holding);
        let answer = provider.find("g", &a_find());
        answer.expect("the program's own answer");
        answered.send(()).expect("the provider holds the Find");
        let failure = end(provider);
        assert_eq!(failure, Some(ProviderError(format!("{left}{FAILED}"))));
    }
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
}

/// A program that answers the line `id` itself, hands it on all the same, and ends with 1 once its gateway's output
/// ends.
fn leaves(id: &str) -> Vec<OsString> {
    let script = r#"IFS= read -r line; printf '%s\n' '{"request_id":"ID","refusal":"malformed_request"}'
        printf '%s\n' "$line" | "$@" | cat > /dev/null; exit 1"#;
    ["sh", "-c", &script.replace("ID", id), "sh"]
        .map(OsString::from)
        .to_vec()
}

/// A Bind at a version past 2, which no far end carries, fails in the far end's own name, a failure of the wrapped
/// provider in the provider's and one of the program in the program's. The far end's opening stands first too where the
/// program answered the Bind itself and its end shows the failure. Rejects one opening for all three, and a suite that
/// puts the provider's ahead of the far end's.
#[test]
fn a_binding_that_the_far_end_cannot_carry_fails_in_the_far_end_s_own_name() {
    let past = "it carries the contract up to version 2, and the provider bound version 3";
    let wait = Duration::from_secs(120);
    let missing =
        "the program failed: the client's program: No such file or directory (os error 2)";
    for (gateway, program, expected) in [
        (AT_3, "env", &*format!("the suite's far end failed: {past}")),
        (UNBOUND, "env", &format!("the provider failed: {FAILED}")),
        (AT_3, "/missing", missing),
    ] {
        let case = json!({"name": "a bind", "steps": [
            {"workspace": {"name": "a"}},
            {"bind": {"gateway": gateway, "workspace": "a", "principal": "p", "host_session": "s",
                "versions": [1, 3], "sources": ["memory"], "operations": ["find"], "expect": {"bound": {}}}}
        ]});
        let case = serde_json::from_value(case).expect("a case");
        let (results, ..) = through("past", vec![program.into()], wait, &[case]);
        let (step, reason) = (Some(1), expected.to_owned());
        assert_eq!(results, [CaseResult::Fail { step, reason }]);
    }

    let scratch = scratch("through-program-past-left-open");
    let (answered, gate) = std::sync::mpsc::channel();
    let mut holding = failing(wait);
    holding.4 = Some(gate);
    let mut provider = ThroughProgram::new(holding, leaves("b-1"), Vec::new(), scratch.clone());
    let mut offering = a_bind();
    offering.request.versions = vec![1, 3];
    let own = provider.bind(AT_3, &offering);
    own.expect("the program's own answer");
    answered.send(()).expect("the provider holds the Bind");
    let failure = provider.into_inner().err();
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    let left = format!("the program of the gateway {AT_3:?}, which its case left open: ");
    let said = format!("the suite's far end failed: {left}{past}");
    assert_eq!(failure, Some(ProviderError(said)));
}

/// The `reach` `h-1` and the `end` `e-1`, as a case sends them.
fn reach_and_end() -> (Sent<ReachRequest>, Sent<EndRequest>) {
    let Request::Reach(reach) = reach("h-1") else {
        panic!("a `reach`");
    };
    let end = EndRequest {
        request_id: "e-1".to_owned(),
        handle: "h".to_owned(),
        source: None,
    };
    (sent(reach), sent(end))
}

/// A `reach` and an `end` have no deadline: each has the wrapped provider's wait for a Bind, and a provider that holds
/// one past it is late, in a sentence that names the request. The program opens its relay's pipes itself, the answers'
/// behind the request it wrote into the requests', and the form's wait starts at that open: the request stands at the
/// far end ahead of the wait, so the sentence owes nothing to the time a relay takes to start. Rejects a form that calls
/// the program silent there, one that waits longer and one that waits a shorter time than for a Bind.
#[test]
fn a_reach_and_an_end_have_the_wait_of_a_bind() {
    let scratch = scratch("through-program-waits");
    let mut holding = failing(Duration::from_secs(3));
    holding.3 = Duration::from_secs(4);
    // The relay's pipes are the answers' as `$5` and the requests' as `$6`.
    let hands = r#"IFS= read -r line; exec 4> "$6"; printf '%s\n' "$line" >&4; exec 3< "$5"; exec sleep 30"#;
    let program = ["sh", "-c", hands, "sh"].map(OsString::from).to_vec();
    let mut provider = ThroughProgram::new(holding, program, Vec::new(), scratch.clone());
    let (reach, end) = reach_and_end();
    let late = |request: &str| {
        let said = format!("the wrapped provider did not answer the `{request}` within 3s");
        Some(ProviderError(said))
    };
    assert_eq!(provider.reach("g", &reach).err(), late("reach"));
    assert_eq!(provider.end("g", &end).err(), late("end"));
    assert_eq!(provider.passed_over(), ["end", "reach"]);
    drop(provider);
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
}

/// A program whose client has no answer for a Bind, a `reach` or an `end` writes none and ends, which fails the step at the
/// program's end. Rejects a form that waits out the provider's wait for a Bind there.
#[test]
fn a_program_that_ends_with_no_answer_fails_its_step_at_its_end() {
    let scratch = scratch("through-program-no-answer");
    let ends = r#"sh "$@" < /dev/null > /dev/null & IFS= read -r line; wait; exit 0"#;
    let program = ["sh", "-c", ends].map(OsString::from).to_vec();
    let unbounded = failing(Duration::from_secs(120));
    let mut provider = ThroughProgram::new(unbounded, program, Vec::new(), scratch.clone());
    let silent = "the program failed: the client's program wrote no answer line";
    let silent = Some(ProviderError(silent.to_owned()));
    let (sender, ran) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let (reach, end) = reach_and_end();
        let bind = provider.bind("g", &a_bind()).err();
        let reach = provider.reach("g", &reach).err();
        let end = provider.end("g", &end).err();
        drop(provider);
        let _ = sender.send([bind, reach, end]);
    });
    let failed = ran.recv_timeout(Duration::from_secs(30));
    let failed = failed.expect("each step fails at its program's end");
    assert_eq!(failed, [silent.clone(), silent.clone(), silent]);
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
}

/// A `write` and a `capture` have the wait of their own deadline, with the grace and the margin of a Find, over a provider
/// that gives a Bind none and holds each request for 3 s: at 2,000 ms each is answered; at 9 ms each fails as the
/// program's, whose client owes the answer. Rejects a form that waits for them as for a Bind, without the margin or
/// without regard to their deadline, one that calls the provider late there, and a far end that hands a request on twice.
#[test]
fn a_write_and_a_capture_have_the_wait_of_their_own_deadline() {
    let scratch = scratch("through-program-deadlines");
    let mut holding = failing(Duration::ZERO);
    holding.3 = Duration::from_secs(3);
    let program = vec!["env".into()];
    let mut provider = ThroughProgram::new(holding, program, Vec::new(), scratch.clone());
    let of = |deadline_ms: u32| {
        let Request::Write(mut write) = write("w-1") else {
            panic!("a `write`");
        };
        write.deadline_ms = deadline_ms;
        let form = json!({"work": {}});
        let capture = SentCapture {
            request_id: "c-1".to_owned(),
            handle: "h".to_owned(),
            deadline_ms,
            form: form.as_object().expect("a form").clone(),
        };
        (sent(write), capture)
    };
    let (write, capture) = of(2000);
    let answer = provider.write("g", &write);
    answer.expect("an answer to the `write`");
    let answer = provider.capture("g", &capture);
    answer.expect("an answer to the `capture`");
    assert_eq!(provider.passed_over(), ["capture", "write"]);
    let (write, capture) = of(9);
    let silent = "the program failed: the client's program wrote no answer line";
    let silent = Some(ProviderError(silent.to_owned()));
    assert_eq!(provider.write("g", &write).err(), silent);
    assert_eq!(provider.capture("g", &capture).err(), silent);
    drop(provider);
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
}

/// A `write` that a case sends twice arrives twice, the second under a request id of its own, and both answers are
/// `written`: the first four steps of `write-again-put.json`. The provider answers the second as the first, so its own list
/// tells them apart. Rejects a road that answers the second from what it kept of the first.
#[test]
fn a_write_that_a_case_sends_twice_arrives_twice() {
    let text = std::fs::read(fixtures_version_2_dir().join("write-again-put.json"));
    let mut case: Case = serde_json::from_slice(&text.expect("the case file")).expect("a case");
    case.steps.truncate(4);
    let mut counting = failing(Duration::from_secs(120));
    counting.0 = ScriptedProvider::both_versions().with_write();
    let scratch = scratch("through-program-write-again");
    let program = vec!["env".into()];
    let mut provider = ThroughProgram::new(counting, program, Vec::new(), scratch.clone());
    let report = run(&mut provider, &[case], HOST_REVISION);
    drop(provider);
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    assert_eq!(report.passed_over, ["write", "write", "bind"]);
}

/// An answer line of the contract's longest, `MAX_LINE_BYTES` with its line feed, is read whole: the program pads
/// its Bind's answer with spaces to that length, and the Bind behind it is answered too. A form that read one byte
/// fewer would take the line with no line feed as its program's last and give the second Bind no answer.
#[test]
fn an_answer_line_of_the_contract_s_longest_is_read_whole() {
    let longest = MAX_LINE_BYTES - 1;
    let padded = format!(
        r#""$0" "$@" | {{ IFS= read -r line; pad=$(({longest} - ${{#line}})); printf '%s' "$line"
        dd if=/dev/zero bs=1024 count=$((pad / 1024)) 2> /dev/null | tr '\0' ' '
        dd if=/dev/zero bs=1 count=$((pad % 1024)) 2> /dev/null | tr '\0' ' '; echo; exec cat; }}"#
    );
    let filter = client_filter().into_os_string();
    let program = vec!["sh".into(), "-c".into(), padded.into(), filter];
    let again = json!({"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s",
        "versions": [1], "sources": ["memory"], "operations": ["find", "read"],
        "expect": {"refused": "already_bound"}}});
    let wait = Duration::from_secs(30);
    let (results, _, _) = through("longest", program, wait, &bind_and(again));
    assert_eq!(results, [CaseResult::Pass]);
}

fn bind_and_find(deadline_ms: u32) -> Vec<Case> {
    let expect = if deadline_ms > 5000 {
        json!({"refused": "malformed_request"})
    } else {
        json!({"count": 0, "sources": [{"source": "memory", "outcome": "complete", "freshness": "current"}]})
    };
    bind_and(
        json!({"find": {"gateway": "g", "query": "india", "sources": ["memory"], "limit": 5, "deadline_ms": deadline_ms,
            "expect": expect}}),
    )
}

/// A case of one Bind on a gateway `g` and the step `then` behind it.
fn bind_and(then: serde_json::Value) -> Vec<Case> {
    let case = json!({"name": "a bind and a step behind it", "steps": [
        {"workspace": {"name": "a"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
            "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {}}}},
        then
    ]});
    vec![serde_json::from_value(case).expect("a case")]
}

/// The wrapper forwards only the Bind request and its reply, so the harness times out waiting for the reply of the
/// step behind the Bind in `cases`.
fn silent_step(name: &str, cases: Vec<Case>) -> Duration {
    let script = r#"{ IFS= read -r line; printf '%s\n' "$line"; exec sleep 60; } | sh "$@" |
        { IFS= read -r line; printf '%s\n' "$line"; exec cat > /dev/null; }"#;
    let program = vec!["sh".into(), "-c".into(), script.into()];
    let (sender, ran) = std::sync::mpsc::channel();
    let name = format!("silent-{name}");
    std::thread::spawn(move || {
        let bind_wait = Duration::from_secs(120);
        let _ = sender.send(through(&name, program, bind_wait, &cases));
    });
    let (results, took, left) = (ran.recv_timeout(Duration::from_secs(30))).expect("the run ends");
    let [CaseResult::Fail { step, reason }] = results.as_slice() else {
        panic!("{results:?}");
    };
    let silent = "the program failed: the client's program wrote no answer line";
    assert_eq!((*step, reason.as_str()), (Some(2), silent));
    assert_eq!(
        left,
        Vec::<String>::new(),
        "what stays behind the failed step"
    );
    took
}

/// A Find of a 1000 ms deadline waits 3.25 s: the deadline, the client grace of 250 ms and 2 s.
#[test]
fn a_find_waits_its_deadline_the_client_grace_and_2_s() {
    let took = silent_step("find-1000", bind_and_find(1000));
    let wait = Duration::from_millis(3250);
    assert!(
        (wait..wait + Duration::from_secs(3)).contains(&took),
        "the Find took {took:?}"
    );
}

/// A Read of a 1000 ms deadline waits the same 3.25 s; a form that gave a Read its deadline alone would fail it
/// after 1 s.
#[test]
fn a_read_waits_its_deadline_the_client_grace_and_2_s() {
    let read = json!({"read": {"gateway": "g", "source": "memory", "key": "unwritten", "deadline_ms": 1000,
        "expect": {"outcome": "missing"}}});
    let took = silent_step("read-1000", bind_and(read));
    let wait = Duration::from_millis(3250);
    assert!(
        (wait..wait + Duration::from_secs(3)).contains(&took),
        "the Read took {took:?}"
    );
}

/// The contract's longest deadline is 5000 ms, so `u32::MAX` waits 7.25 s.
#[test]
fn a_find_with_a_deadline_past_the_contract_s_range_waits_as_the_longest() {
    let took = silent_step("find-longest", bind_and_find(u32::MAX));
    let wait = Duration::from_millis(7250);
    assert!(
        (wait..wait + Duration::from_secs(3)).contains(&took),
        "the Find took {took:?}"
    );
}

fn bind_left_open(name: &str) -> Case {
    let case = json!({"name": name, "steps": [
        {"workspace": {"name": "a"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
            "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {}}}}
    ]});
    serde_json::from_value(case).expect("a case")
}

/// `$5` is the answers pipe path. Each start gets a distinct pipe directory, even when providers share a scratch
/// directory.
#[test]
fn each_start_of_a_program_has_a_directory_of_pipes_of_its_own() {
    let filter = client_filter().into_os_string();
    let scratch = scratch("through-program-starts");
    let seen = scratch.join("seen");
    let record = r#"printf '%s\n' "$5" >> "$SEEN"; exec "$0" "$@""#;
    let provider = || {
        let program = vec!["sh".into(), "-c".into(), record.into(), filter.clone()];
        let env = vec![("SEEN".into(), seen.clone().into_os_string())];
        ThroughProgram::new(ScriptedProvider::new(), program, env, scratch.clone())
    };
    let mut one = provider();
    let cases = [bind_left_open("one"), bind_left_open("two")];
    let first = run(&mut one, &cases, HOST_REVISION);
    let held = entries(&scratch);
    drop(one.into_inner().expect("each program ends"));
    let mut other = provider();
    let second = run(&mut other, &bind_and_close(), HOST_REVISION);
    drop(other.into_inner().expect("each program ends"));
    let left = entries(&scratch);
    let pipes = std::fs::read_to_string(&seen).expect("the starts");
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    assert_eq!((first.passed, second.passed), (true, true));
    let directory = |pipe: &str| {
        let parent = Path::new(pipe).parent().and_then(Path::file_name);
        parent.expect("a directory").to_string_lossy().into_owned()
    };
    let directories: Vec<String> = pipes.lines().map(directory).collect();
    assert_eq!(directories.len(), 3, "the starts: {directories:?}");
    let distinct: HashSet<&String> = directories.iter().collect();
    assert_eq!(distinct.len(), 3, "the directories: {directories:?}");
    assert_eq!(
        held,
        ["seen", &directories[1]],
        "the second case's pipes alone"
    );
    assert_eq!(left, ["seen"], "what stays in the caller's directory");
}

/// The pipes stand at the resolved path of the caller's directory: given the directory through a symbolic link, the
/// program is handed a pipe under the directory the link names. A form that checked the resolved path and made its
/// pipes under the link's would hand the program the link's path, which follows the link wherever it is pointed
/// next.
#[test]
fn a_directory_given_through_a_link_holds_its_pipes_at_the_resolved_path() {
    let scratch = scratch("through-program-link");
    let (real, link) = (scratch.join("real"), scratch.join("link"));
    let seen = scratch.join("seen");
    std::os::unix::fs::DirBuilderExt::mode(&mut std::fs::DirBuilder::new(), 0o700)
        .create(&real)
        .expect("a directory");
    std::os::unix::fs::symlink(&real, &link).expect("a link");
    let record = r#"printf '%s\n' "$5" > "$SEEN"; exec "$0" "$@""#;
    let filter = client_filter().into_os_string();
    let program = vec!["sh".into(), "-c".into(), record.into(), filter];
    let env = vec![("SEEN".into(), seen.clone().into_os_string())];
    let mut provider = ThroughProgram::new(ScriptedProvider::new(), program, env, link);
    let report = run(&mut provider, &bind_and_close(), HOST_REVISION);
    drop(provider.into_inner().expect("each program ends"));
    let pipe = std::fs::read_to_string(&seen).unwrap_or_default();
    let resolved = std::fs::canonicalize(&real).expect("the directory resolves");
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    assert!(report.passed, "the case passes");
    assert!(Path::new(pipe.trim_end()).starts_with(&resolved), "{pipe}");
}

/// The 256 MiB line exceeds the filter's 128 MiB data limit, so the filter must discard oversized input
/// incrementally to refuse it once and reach the next request. That request holds `MAX_LINE_BYTES` with its line
/// feed, the longest the contract takes, padded with spaces, and it and the request behind it are both served: a
/// filter that took a line of the bound's length for a cut one, with no look at its end, drops the request behind.
#[test]
fn the_filter_refuses_an_over_long_line_once_and_serves_the_next() {
    let gateway = format!("while IFS= read -r line; do {REFUSE}; done");
    let limited = r#"ulimit -d 131072 && exec "$0" "$@""#;
    let mut filter = Command::new("sh")
        .args(["-c", limited])
        .arg(client_filter())
        .args(["sh", "-c", &gateway])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("the filter starts");
    let mut input = filter.stdin.take().expect("standard input is piped");
    let chunk = vec![b'x'; 1 << 20];
    let longest = serde_json::to_string(&find("f-1")).expect("a request encodes");
    let longest = format!(
        "{longest}{}",
        " ".repeat(MAX_LINE_BYTES - 1 - longest.len())
    );
    let next = serde_json::to_string(&find("f-2")).expect("a request encodes");
    let sent = ((0..256).try_for_each(|_| input.write_all(&chunk)))
        .and_then(|()| writeln!(input))
        .and_then(|()| writeln!(input, "{longest}"))
        .and_then(|()| writeln!(input, "{next}"));
    drop(input);
    let output = BufReader::new(filter.stdout.take().expect("standard output is piped"));
    let answers: Vec<Vec<u8>> = (output.split(b'\n'))
        .map(|line| line.expect("an answer line"))
        .collect();
    let status = filter.wait().expect("the filter exits");
    assert!(sent.is_ok(), "the filter took its input: {sent:?}");
    let [refusal, longest, answer] = answers.as_slice() else {
        panic!("{} answers", answers.len());
    };
    let refusal = serde_json::from_slice::<serde_json::Value>(refusal).ok();
    assert_eq!(refusal, Some(json!({"refusal": "malformed_request"})));
    assert_eq!(
        decode_answer::<FindAnswer>(longest),
        Some(refused_find("f-1"))
    );
    assert_eq!(
        decode_answer::<FindAnswer>(answer),
        Some(refused_find("f-2"))
    );
    assert_eq!(status.code(), Some(0));
}

/// Using a directory as standard input triggers a read error in the filter.
#[test]
fn the_filter_exits_with_1_where_its_input_fails_to_read() {
    let scratch = scratch("client-filter-unread");
    let status = Command::new(client_filter())
        .args(["sh", "-c", "cat > /dev/null"])
        .stdin(File::open(&scratch).expect("the directory opens"))
        .stdout(Stdio::null())
        .status()
        .expect("the filter runs");
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    assert_eq!(status.code(), Some(1));
}

/// The filter's exits outside its gateway's end: 2 where no gateway is named, 1 where the gateway does not start,
/// and 1 where an answer cannot be written, here to an output whose reader has left ahead of four Finds. A filter
/// that served on behind a failed write would exit with 0 at the end of its input.
#[test]
fn the_filter_exits_with_2_on_a_usage_error_and_with_1_where_its_gateway_or_its_output_fails() {
    let code = |filter: &mut Command| {
        let quiet = (filter.stdin(Stdio::null())).stdout(Stdio::null());
        let status = quiet.stderr(Stdio::null()).status();
        status.expect("the filter runs").code()
    };
    assert_eq!(code(&mut Command::new(client_filter())), Some(2));
    let none = client_filter().join("none");
    assert_eq!(code(Command::new(client_filter()).arg(none)), Some(1));
    let gateway = format!("while IFS= read -r line; do {REFUSE}; done");
    let mut filter = Command::new(client_filter())
        .args(["sh", "-c", &gateway])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("the filter starts");
    drop(filter.stdout.take());
    let mut input = filter.stdin.take().expect("standard input is piped");
    for id in ["f-1", "f-2", "f-3", "f-4"] {
        let line = serde_json::to_string(&find(id)).expect("a request encodes");
        // The filter takes no more lines once it has ended.
        let _ = writeln!(input, "{line}");
    }
    drop(input);
    let status = filter.wait().expect("the filter exits");
    assert_eq!(status.code(), Some(1));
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

fn reach(id: &str) -> Request {
    Request::Reach(ReachRequest {
        request_id: id.to_owned(),
        handle: "h".to_owned(),
        sources: vec![ReachSource {
            source: "team".to_owned(),
            workspace: "w".to_owned(),
            directory: None,
            existing_project: false,
        }],
    })
}

fn write(id: &str) -> Request {
    let retire = json!({"key": "k", "revision": 0});
    let write = json!({"request_id": id, "handle": "h", "source": "memory", "write_id": "a-lamp", "deadline_ms": 9,
        "retire": retire});
    serde_json::from_value(json!({ "write": write })).expect("a `write`")
}

fn capture(id: &str) -> Request {
    let parts = json!([{"id": "a-kite", "by": "user", "text": "a paper kite"}]);
    let capture =
        json!({"request_id": id, "handle": "h", "deadline_ms": 9, "offer": {"parts": parts}});
    serde_json::from_value(json!({ "capture": capture })).expect("a `capture`")
}

fn bind(id: &str) -> BindRequest {
    BindRequest {
        request_id: id.to_owned(),
        versions: vec![1],
        workspace: "w".to_owned(),
        principal: "p".to_owned(),
        host_session: "s".to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned()],
        directory: None,
        existing_project: false,
    }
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
        // A filter that has ended already takes no more lines, which its answers and its exit then show.
        let _ = writeln!(input, "{line}");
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
    let requests = [
        find("f-1"),
        reach("h-2"),
        write("w-3"),
        capture("c-4"),
        find("f-5"),
    ];
    let (answers, code, words) = filtered("served", &gateway, &requests);
    let decoded: Vec<_> = answers
        .iter()
        .map(|line| decode_answer::<FindAnswer>(line))
        .collect();
    assert_eq!(
        decoded,
        ["f-1", "h-2", "w-3", "c-4", "f-5"].map(|id| Some(refused_find(id)))
    );
    assert_eq!(code, Some(0));
    // The filter refuses the `reach`, the `write` and the `capture` itself, since it serves version 1 alone.
    assert_eq!(words, ["client", "itself", "itself", "itself", "client"]);
}

/// Behind a gateway that answers every line and exits with 3 at the end of its input, the filter exits with 1: a
/// filter that took any status its close reports for success fails this.
#[test]
fn the_filter_exits_with_1_behind_a_gateway_that_exits_with_another_status() {
    let gateway = format!("while IFS= read -r line; do {REFUSE}; done; exit 3");
    let (answers, code, words) = filtered("failed", &gateway, &[find("f-1")]);
    assert_eq!(answers.len(), 1, "one answer for the line");
    assert_eq!((code, words), (Some(1), vec!["client".to_owned()]));
}

/// A Bind the client returns no answer for, here behind a gateway that leaves at once, ends the filter with 1 and
/// no answer, as a gateway ends; a filter that served on behind it would answer the Find behind the Bind.
#[test]
fn the_filter_ends_with_1_and_no_answer_at_a_bind_its_client_returns_no_answer_for() {
    let requests = [Request::Bind(bind("b-1")), find("f-2")];
    let (answers, code, words) = filtered("no-answer", "exit 0", &requests);
    assert_eq!((answers.len(), code, words.len()), (0, Some(1), 0));
}

/// A gateway that binds the highest version it is offered gets the filter to hand on version 1, and to end with 1 and
/// no answer where the offer holds version 2, whose `reach` the filter would refuse. An offer that the gateway refuses
/// reaches it whole, and its refusal comes back with the versions it serves.
#[test]
fn the_filter_hands_on_no_binding_of_a_version_it_does_not_serve() {
    let gateway = r#"while IFS= read -r line; do
        id=$(printf '%s\n' "$line" | sed 's/.*"request_id":"\([^"]*\)".*/\1/')
        case $line in
            *'"versions":[9]'*) printf '{"request_id":"%s","refusal":"unsupported_version","versions":[1,2]}\n' "$id"; continue;;
            *'"versions":[1]'*) version=1;;
            *) version=2;;
        esac
        printf '{"request_id":"%s","version":%s,"handle":"h","capabilities":[],"scope":{"workspace":"w","principal":"p"}}\n' "$id" "$version"
    done"#;
    let offering = |versions: &[u32]| {
        let request = Request::Bind(BindRequest {
            versions: versions.to_vec(),
            ..bind("b-1")
        });
        let (answers, code, words) = filtered("version", gateway, &[request]);
        let answers = answers.iter().map(|line| serde_json::from_slice(line));
        let answers: Vec<serde_json::Value> = answers.collect::<Result<_, _>>().expect("JSON");
        (answers, code, words)
    };
    let bound = json!({"request_id": "b-1", "version": 1, "handle": "h", "capabilities": [],
        "scope": {"workspace": "w", "principal": "p"}});
    let refused =
        json!({"request_id": "b-1", "refusal": "unsupported_version", "versions": [1, 2]});
    for (offer, answer) in [([1], bound), ([9], refused)] {
        let expected = (vec![answer], Some(0), vec!["client".to_owned()]);
        assert_eq!(offering(&offer), expected, "{offer:?}");
    }
    for offer in [&[1, 2][..], &[2]] {
        let ended = (Vec::new(), Some(1), Vec::new());
        assert_eq!(offering(offer), ended, "{offer:?}");
    }
}

/// The filter waits longer for a Bind's answer than the 10 s it gives its gateway to end: behind a gateway that
/// answers a Bind after 11 s, the answer is written under the line's id. A filter that gave a Bind 10 s, or 120 ms
/// for 120 s, ends with 1 and no answer. The 120 s themselves are not waited here.
#[test]
fn the_filter_waits_longer_than_10_s_for_a_bind_s_answer() {
    let gateway = format!("while IFS= read -r line; do sleep 11; {REFUSE}; done");
    let (answers, code, words) = filtered("slow-bind", &gateway, &[Request::Bind(bind("b-1"))]);
    let answers: Vec<Option<serde_json::Value>> = (answers.iter())
        .map(|line| serde_json::from_slice(line).ok())
        .collect();
    let refused = json!({"request_id": "b-1", "refusal": "malformed_request"});
    assert_eq!(answers, [Some(refused)]);
    assert_eq!((code, words), (Some(0), vec!["client".to_owned()]));
}
