//! The case format and the provider interface's request line, without a provider: which files load, which are
//! refused and why, where the crate's own cases stand, and what the crate links; and, on the scripted provider, how a
//! run names the files it loaded.

use std::path::{Path, PathBuf};

use portable_conformance::{
    BindExpect, Case, CaseError, Sent, Step, fixtures_dir, load_cases, make_directory,
};
use portable_contract::{
    BindRequest, FindRequest, Malformed, ReadRequest, Refusal, Request, decode_request,
};
use serde_json::{Map, Value, json};

fn cases(dir: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/cases")
        .join(dir)
}

#[test]
fn the_sample_cases_load_in_the_order_of_their_file_names() {
    let loaded = load_cases(&cases("sample")).expect("the sample cases load");
    let names: Vec<&str> = loaded.iter().map(|case| case.name.as_str()).collect();
    // The files are changed, derived-stale, find-and-read, isolation, refusals, restart, scan-bound and
    // unmet-count; the case names sort differently.
    assert_eq!(
        names,
        [
            "a corrected memory reads changed at its first pair and content at its latest",
            "a source served from derived state answers stale while it is behind",
            "find returns a seeded memory and read returns its text",
            "another workspace's memory changes no answer of a binding",
            "requests outside the binding or the contract are denied or refused, and a lost store is unavailable",
            "a pair stored before a restart of the gateway still reads",
            "the scan bound leaves a handful of memories partly read",
            "an expectation the answer does not meet fails the case",
        ]
    );
}

#[test]
fn a_file_with_an_unknown_statement_field_or_word_or_an_unmeetable_expectation_is_refused() {
    let refused = [
        ("unknown-statement", "unknown variant `label`"),
        ("unknown-field", "unknown field `label`"),
        ("unknown-word", "is no value the contract defines"),
        ("unmeetable", "step 2: the expected results cannot fit"),
        ("no-accepted-bind", "expects no Bind to be accepted"),
    ];
    for (dir, reason) in refused {
        let error = load_cases(&cases(dir)).expect_err(dir);
        assert!(error.file.ends_with("b-refused.json"), "{dir}: {error}");
        assert!(error.reason.contains(reason), "{dir}: {error}");
    }
}

/// A directory of one test's own, which goes with this value.
struct Scratch(PathBuf);

impl std::ops::Deref for Scratch {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A new, empty directory under the target's scratch space.
fn scratch(name: &str) -> Scratch {
    scratch_in(Path::new(env!("CARGO_TARGET_TMPDIR")), name)
}

/// A new, empty directory in `base`. A name that is taken is passed over, and what stands there is left alone: another run on
/// the same target can have this process's id.
fn scratch_in(base: &Path, name: &str) -> Scratch {
    let free = |place: u32| {
        let dir = base.join(format!("{name}-{}-{place}", std::process::id()));
        match std::fs::create_dir(&dir) {
            Ok(()) => Some(Scratch(dir)),
            Err(taken) if taken.kind() == std::io::ErrorKind::AlreadyExists => None,
            Err(error) => panic!("a scratch directory: {error}"),
        }
    };
    (0..).find_map(free).expect("a free name")
}

/// Rejects a helper that clears or takes the name it finds taken, and one that removes another's directory.
#[test]
fn a_scratch_directory_leaves_what_stands_at_its_name() {
    let first = scratch("cases-scratch");
    let kept = first.join("kept");
    std::fs::write(&kept, "kept").unwrap();
    let second = scratch("cases-scratch");
    assert_eq!(std::fs::read_dir(&*second).unwrap().count(), 0);
    drop(second);
    assert!(kept.exists());
}

#[test]
fn a_directory_with_no_case_another_entry_or_two_cases_of_one_name_is_refused() {
    let empty = scratch("cases-empty");
    assert!(
        load_cases(&empty)
            .unwrap_err()
            .reason
            .contains("no case file")
    );
    let missing = empty.join("missing");
    assert_eq!(load_cases(&missing).unwrap_err().file, missing);
    let valid = std::fs::read(cases("unknown-field").join("a-valid.json")).unwrap();
    let other = scratch("cases-other-entry");
    std::fs::write(other.join("a.json"), &valid).unwrap();
    std::fs::write(other.join("notes.txt"), "").unwrap();
    assert!(
        load_cases(&other)
            .unwrap_err()
            .reason
            .contains("`.json` files alone")
    );
    let nested = scratch("cases-nested");
    std::fs::write(nested.join("a.json"), &valid).unwrap();
    std::fs::create_dir(nested.join("b.json")).unwrap();
    let error = load_cases(&nested).unwrap_err();
    assert!(
        error.file.ends_with("b.json") && error.reason.contains("`.json` files alone"),
        "{error}"
    );
    let twice = scratch("cases-twice");
    std::fs::write(twice.join("a.json"), &valid).unwrap();
    std::fs::write(twice.join("b.json"), &valid).unwrap();
    let error = load_cases(&twice).unwrap_err();
    assert!(
        error.file.ends_with("b.json") && error.reason.contains("a second case"),
        "{error}"
    );
}

/// How many cases the directory loads as.
fn count(dir: &Path) -> Result<usize, CaseError> {
    load_cases(dir).map(|loaded| loaded.len())
}

/// Rejects a loader that loads every entry of a directory, one that drops the entries past the bound and loads
/// the rest, and one that loads the files in the order the directory lists them: they are written in the order of
/// their numbers, and `10.json` stands ahead of `2.json` by name.
#[test]
fn a_directory_of_1024_case_files_loads_and_one_entry_more_refuses_the_directory() {
    let dir = scratch("cases-many");
    let valid = std::fs::read(cases("unknown-field").join("a-valid.json")).unwrap();
    let mut case: Value = serde_json::from_slice(&valid).unwrap();
    let mut add = |at: usize| {
        case["name"] = format!("case {at}").into();
        std::fs::write(dir.join(format!("{at}.json")), case.to_string()).unwrap();
    };
    (0..1024).for_each(&mut add);
    let loaded = load_cases(&dir).expect("1,024 case files");
    let names: Vec<&str> = loaded.iter().map(|case| case.name.as_str()).collect();
    let mut by_name: Vec<usize> = (0..1024).collect();
    by_name.sort_by_key(|at| format!("{at}.json"));
    let expected: Vec<String> = by_name.iter().map(|at| format!("case {at}")).collect();
    assert_eq!(names.len(), 1024);
    assert!(
        names == expected,
        "the order of the files' names: {:?}",
        &names[..4]
    );
    add(1024);
    let error = count(&dir).expect_err("1,025 entries");
    assert_eq!(error.file, *dir);
    assert!(error.reason.contains("1024"), "{error}");
}

/// The files end in spaces, which JSON allows behind its value, so that a loader which cuts a file at the bound and
/// reads what is left loads the longer one.
#[test]
fn a_case_file_of_1048576_bytes_loads_and_one_byte_more_is_refused() {
    let dir = scratch("cases-long");
    let file = dir.join("a.json");
    let mut text = std::fs::read(cases("unknown-field").join("a-valid.json")).unwrap();
    text.resize(1_048_576, b' ');
    std::fs::write(&file, &text).unwrap();
    assert_eq!(count(&dir), Ok(1));
    text.push(b' ');
    std::fs::write(&file, &text).unwrap();
    let error = count(&dir).expect_err("a file past the bound");
    assert_eq!(error.file, file);
    assert!(error.reason.contains("1048576"), "{error}");
}

/// What `work` read and wrote through the system, with its result: the kernel's counts of bytes for this thread, so
/// the read holds the text of the counts themselves, under 1,024 bytes.
#[cfg(target_os = "linux")]
fn metered<T>(work: impl FnOnce() -> T) -> (T, u64, u64) {
    let counts = || {
        let text = std::fs::read_to_string("/proc/thread-self/io").expect("the thread's counts");
        ["rchar: ", "wchar: "].map(|name| {
            let count = text.lines().find_map(|line| line.strip_prefix(name));
            count.expect(name).parse::<u64>().expect(name)
        })
    };
    let [read, written] = counts();
    let result = work();
    let [read_then, written_then] = counts();
    (result, read_then - read, written_then - written)
}

/// Rejects a loader that reads a file whole and then refuses it for its length, a loader that writes, and a run that reads
/// a file anew in its own thread for the digest of its case set. The file
/// past the bound is sixteen times the bound, as a hole. The test's own write shows that a write is counted, and
/// the load of the file at the bound that a read is.
#[cfg(target_os = "linux")]
#[test]
fn a_load_reads_one_byte_past_the_bound_of_a_file_at_most_and_writes_nothing() {
    use portable_conformance::{ScriptedProvider, run_dir};

    const BOUND: u64 = 1_048_576;
    let dir = scratch("cases-metered");
    let file = dir.join("a.json");
    let mut text = std::fs::read(cases("unknown-field").join("a-valid.json")).unwrap();
    text.resize(1_048_576, b' ');
    let ((), _, written) = metered(|| std::fs::write(&file, &text).unwrap());
    assert!(written >= BOUND, "{written} bytes written by the test");
    let (loaded, read, written) = metered(|| count(&dir));
    assert_eq!(loaded, Ok(1));
    assert!(
        (BOUND..BOUND + 1024).contains(&read),
        "{read} bytes read of a file at the bound"
    );
    assert_eq!(written, 0, "bytes written by a load");
    let run = || run_dir(&mut ScriptedProvider::new(), &dir, "metered").expect("it loads");
    let (report, read, _) = metered(run);
    assert_eq!(report.case_set.map(|set| set.count), Some(1));
    assert!(
        (BOUND..2 * BOUND).contains(&read),
        "{read} bytes read by a run"
    );
    let longer = std::fs::OpenOptions::new().write(true).open(&file).unwrap();
    longer.set_len(16 * BOUND).unwrap();
    let (loaded, read, written) = metered(|| count(&dir));
    let error = loaded.expect_err("a file past the bound");
    assert!(error.reason.contains("1048576"), "{error}");
    assert!(
        (BOUND + 1..BOUND + 1024).contains(&read),
        "{read} bytes read of a file past the bound"
    );
    assert_eq!(written, 0, "bytes written by a refused load");
}

/// The link's target loads in its own directory, so the loader refuses the file for the link alone.
#[cfg(unix)]
#[test]
fn a_case_file_that_is_a_link_is_refused_though_its_target_loads() {
    let (linked, outside) = (scratch("cases-linked"), scratch("cases-link-target"));
    let target = outside.join("a.json");
    std::fs::copy(cases("unknown-field").join("a-valid.json"), &target).unwrap();
    assert_eq!(count(&outside), Ok(1));
    let link = linked.join("a.json");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let error = count(&linked).expect_err("a linked case file");
    assert_eq!(error.file, link);
    assert!(
        error.reason.contains("`.json` files alone, and no link"),
        "{error}"
    );
}

#[test]
fn a_store_behind_on_a_source_comes_after_the_bind_that_classes_the_case() {
    let case = |order: &str| {
        let text = format!(
            r#"{{"name": "t", "capability": {{"source": "derived", "operation": "find"}}, "steps": [
              {{"workspace": {{"name": "a"}}}}, {order}]}}"#
        );
        serde_json::from_str::<Case>(&text).unwrap().check()
    };
    let bind = r#"{"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s",
        "versions": [1], "sources": ["derived"], "operations": ["find"], "expect": {"bound": {}}}}"#;
    let store = r#"{"store": {"behind": {"source": "derived"}}}"#;
    assert_eq!(case(&format!("{bind}, {store}")), Ok(()));
    let error = case(&format!("{store}, {bind}")).unwrap_err();
    assert!(
        error.contains("follow the Bind that classes the case"),
        "{error}"
    );
    let text = format!(
        r#"{{"name": "t", "scan_bound": 0, "steps": [{{"workspace": {{"name": "a"}}}}, {bind}]}}"#
    );
    let error = serde_json::from_str::<Case>(&text)
        .unwrap()
        .check()
        .unwrap_err();
    assert!(error.contains("scan bound of 0"), "{error}");
}

#[test]
fn an_extra_member_that_names_any_field_of_its_request_is_refused() {
    // The names come from the contract's own encoding of each request with every optional field present.
    let find = FindRequest {
        request_id: "r".into(),
        handle: "h".into(),
        query: "q".into(),
        sources: vec!["memory".into()],
        limit: 1,
        deadline_ms: 1,
        candidates: Some(vec![]),
    };
    let read = ReadRequest {
        request_id: "r".into(),
        handle: "h".into(),
        source: "memory".into(),
        key: "k".into(),
        revision: 0,
        deadline_ms: 1,
    };
    let bind = BindRequest {
        request_id: "r".into(),
        versions: vec![1],
        workspace: "w".into(),
        principal: "p".into(),
        host_session: "s".into(),
        sources: vec!["memory".into()],
        operations: vec!["find".into()],
        directory: Some("/d".into()),
        existing_project: true,
    };
    let names = |request: Value| {
        request
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>()
    };
    let calls = [
        (names(serde_json::to_value(find).unwrap()), format!(r#""find": {{{FIND}, "name": "n", "expect": {{}}"#)),
        (names(serde_json::to_value(read).unwrap()), format!(r#""read": {{{READ}, "key": "unwritten", "name": "n", "expect": {{}}"#)),
        (names(serde_json::to_value(bind).unwrap()), r#""bind": {"gateway": "h", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1], "sources": ["memory"], "operations": ["find"], "expect": {"refused": "malformed_request"}"#.to_owned()),
    ];
    for (fields, call) in calls {
        assert!(fields.len() >= 6, "{fields:?}");
        for field in fields {
            let steps = format!(r#", {{{call}, "extra": {{"{field}": 0}}}}}}"#);
            let got = refusal(&steps).unwrap_or_else(|| panic!("{steps} is refused"));
            assert!(got.contains("is a field of the request"), "{steps}: {got}");
        }
    }
}

#[test]
fn the_fixtures_path_is_the_crates_own_and_every_case_file_there_loads() {
    let dir = fixtures_dir();
    assert_eq!(dir, Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures"));
    load_cases(&dir).expect("every case file under fixtures/ loads");
}

/// A clone holds the contract's document and every case file byte for byte where a user's settings of git rewrite files at
/// a checkout: each row changes the file beside them, which has no rule. Each file ends in the word that `ident` expands.
/// Rejects a checkout with no rules for them, as it was, and rules that fix the line ends alone. No tracked rule holds
/// against the clone's own `info/attributes`, which `init.templateDir` can lay. The rules are those of the run's checkout,
/// since cargo can take this test from the build of another one.
#[test]
fn a_clone_holds_the_contract_and_the_case_files_as_committed_where_git_rewrites_others() {
    let root = std::env::current_dir().expect("the package's directory");
    let root = root.join("../..");
    let dir = scratch("cases-clone");
    let git = |args: &[&str]| {
        let mut git = std::process::Command::new("git");
        git.env_clear().env("GIT_CONFIG_NOSYSTEM", "1");
        git.envs(std::env::var_os("PATH").map(|path| ("PATH", path)));
        let ran = git
            .args(args)
            .current_dir(&*dir)
            .output()
            .expect("git runs");
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(ran.status.success(), "{args:?}: {said}");
    };
    let mut files = vec![PathBuf::from("docs/portable-contract.md")];
    for cases in ["fixtures", "fixtures-version-2"] {
        let cases = Path::new("crates/portable-conformance").join(cases);
        let listed = std::fs::read_dir(root.join(&cases)).expect("the case files");
        files.extend(listed.map(|file| cases.join(file.expect("a file").file_name())));
    }
    for file in &files {
        let (mut bytes, copy) = (
            std::fs::read(root.join(file)).unwrap(),
            dir.join("from").join(file),
        );
        bytes.extend(b"$Id$\n");
        std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
        std::fs::write(copy, bytes).unwrap();
    }
    std::fs::copy(root.join(".gitattributes"), dir.join("from/.gitattributes")).unwrap();
    std::fs::write(dir.join("from/beside"), "$Id$\n").unwrap();
    git(&["init", "-q", "from"]);
    git(&["-C", "from", "add", "."]);
    let user = ["-c", "user.name=n", "-c", "user.email=e"];
    git(&[&user[..], &["-C", "from", "commit", "-q", "-m", "c"]].concat());
    let attributes = dir.join("attributes");
    let named = format!("core.attributesFile={}", attributes.display());
    for (at, (set, rule)) in [
        ("core.autocrlf=true", ""),
        ("core.eol=crlf", "* text"),
        ("core.eol=lf", "* ident"),
        ("filter.up.smudge=tr a-z A-Z", "* filter=up"),
        ("core.eol=lf", "* working-tree-encoding=UTF-16"),
    ]
    .into_iter()
    .enumerate()
    {
        std::fs::write(&attributes, rule).unwrap();
        let to = format!("to-{at}");
        git(&["-c", set, "-c", &named, "clone", "-q", "from", &to]);
        let differs = |file: &Path| {
            let read = |tree: &str| std::fs::read(dir.join(tree).join(file)).expect("a file");
            read("from") != read(&to)
        };
        assert!(differs(Path::new("beside")), "{set} {rule} changes no file");
        let changed: Vec<_> = files.iter().filter(|file| differs(file)).collect();
        assert_eq!(changed, Vec::<&PathBuf>::new(), "{set} {rule}");
    }
}

/// The packages a package depends on, as the workspace's lock file lists them, development ones among them.
fn locked_dependencies(lock: &str, package: &str) -> Vec<String> {
    let entry = lock
        .split("[[package]]\n")
        .find(|entry| entry.starts_with(&format!("name = \"{package}\"\n")))
        .expect("the lock file lists the package");
    entry
        .lines()
        .skip_while(|line| *line != "dependencies = [")
        .skip(1)
        .take_while(|line| *line != "]")
        .map(|line| line.trim().trim_matches(['"', ',']).to_owned())
        .collect()
}

/// The maker of a stated directory makes the entry where one is stated. A directory stated without one is made where none
/// stands above its real path, and is refused where one does, also by a link to a directory of a checkout, whose spelled
/// path shows none. Rejects a maker that looks at the directory alone or above the path as it is spelled.
#[cfg(unix)]
#[test]
fn a_directory_without_a_repository_is_refused_inside_a_checkout_also_behind_a_link() {
    // The target's own scratch space can lie in a checkout.
    let base = scratch_in(&std::env::temp_dir(), "conformance-directory");
    std::fs::create_dir_all(base.join("checkout/.git")).unwrap();
    let real = base.canonicalize().expect("the base resolves");
    let around = real.ancestors().find(|at| at.join(".git").exists());
    assert_eq!(around, None, "set TMPDIR outside every checkout");
    std::fs::create_dir_all(base.join("checkout/inner")).unwrap();
    std::os::unix::fs::symlink(base.join("checkout/inner"), base.join("link")).unwrap();
    let made = |of: &str, has_repository| {
        let path = base.join(of);
        let made = make_directory(path.to_str().expect("a UTF-8 path"), has_repository);
        (made, path.is_dir(), path.join(".git").exists())
    };
    assert_eq!(made("bare", false), (Ok(()), true, false));
    assert_eq!(made("marked", true), (Ok(()), true, true));
    assert_eq!(made("link/marked", true), (Ok(()), true, true));
    for inside in ["checkout/bare", "link/bare", "checkout", "link"] {
        let refused = made(inside, false).0.expect_err(inside);
        assert!(
            refused.0.contains("holds a .git entry"),
            "{inside}: {refused}"
        );
    }
}

/// The suite has no development dependency, so what the lock file lists for it is what it links.
#[test]
fn the_suite_links_the_contract_crate_serde_getrandom_and_sha2_alone() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let lock = std::fs::read_to_string(root.join("Cargo.lock")).unwrap();
    assert_eq!(
        locked_dependencies(&lock, "portable-conformance"),
        [
            "getrandom 0.2.17",
            "portable-contract",
            "serde",
            "serde_json",
            "sha2 0.10.9"
        ]
    );
}

/// A run of a directory names its case files by their count and the digest that the README's line of shell prints there,
/// where the shell's caller has a locale that sorts letters without their case; the loader itself runs under the test's own.
/// One changed byte, which leaves the decoded cases alike, one renamed file and one file more each give another digest, and a
/// run of cases that come from no directory names none.
/// Rejects a digest over the names alone, over the contents alone or over the decoded cases, and one in another order than
/// that of the names' bytes.
#[cfg(target_os = "linux")]
#[test]
fn a_run_of_a_directory_names_its_case_files_as_the_line_of_shell_does() {
    use std::collections::HashSet;

    use portable_conformance::{CaseSet, ScriptedProvider, run, run_dir};

    let dir = scratch("cases-set");
    let copy = |from: &str, to: &str| {
        std::fs::copy(fixtures_dir().join(from), dir.join(to)).expect("a case file");
    };
    for file in ["denied.json", "find-limit.json", "writers.json"] {
        copy(file, file);
    }
    let named = || {
        let line = "(export LC_ALL=C; sha256sum *.json) | sha256sum";
        let printed = std::process::Command::new("sh")
            .args(["-c", line])
            .current_dir(&*dir)
            .env("LC_ALL", "en_US.UTF-8")
            .output()
            .expect("the line runs");
        let printed = String::from_utf8(printed.stdout).expect("a digest");
        let digest = printed.split_whitespace().next().expect("a word");
        let report = run_dir(&mut ScriptedProvider::new(), &dir, "case-set").expect("they load");
        let written = json!(report);
        let set = report.case_set.expect("the directory's files");
        let expected = json!({"count": set.count, "digest": digest});
        assert_eq!(written.get("case_set"), Some(&expected));
        set
    };
    let first = named();
    let writers = dir.join("writers.json");
    let mut text = std::fs::read(&writers).expect("a case file");
    assert_eq!(text.pop(), Some(b'\n'));
    text.push(b' ');
    std::fs::write(&writers, text).expect("a changed byte");
    let changed = named();
    std::fs::rename(&writers, dir.join("Writers.json")).expect("another name");
    let renamed = named();
    copy("read-missing.json", "read-missing.json");
    let sets = [first, changed, renamed, named()];
    assert_eq!(sets.each_ref().map(|set| set.count), [3, 3, 3, 4]);
    let digests: HashSet<String> = sets.into_iter().map(|set: CaseSet| set.digest).collect();
    assert_eq!(digests.len(), 4, "{digests:?}");
    let cases = load_cases(&dir).expect("they load");
    let report = run(&mut ScriptedProvider::new(), &cases, "case-set");
    assert_eq!(json!(report).get("case_set"), Some(&Value::Null));
}

/// Two sets of two files, whose lines read alike where a line feed inside a name stands as one, have two digests, each that
/// of the lines which the page of `CaseSet::digest` states. Rejects a digest over the names as they stand, and one that
/// writes the line feed in another way than the page.
#[cfg(target_os = "linux")]
#[test]
fn a_line_feed_in_a_file_s_name_gives_no_other_set_the_same_digest() {
    use portable_conformance::{ScriptedProvider, run_dir};
    use sha2::Digest as _;

    let base = scratch("cases-names");
    let [first, second, third] = ["denied.json", "find-limit.json", "writers.json"]
        .map(|file| std::fs::read(fixtures_dir().join(file)).expect("a case file"));
    let sum = |text: &[u8]| format!("{:x}", sha2::Sha256::digest(text));
    let behind_b = format!("b.json\n{}  c.json", sum(&third));
    let behind_a = format!("a.json\n{}  b.json", sum(&second));
    let sets = [
        [("a.json", &first), (&behind_b, &second)],
        [(&behind_a, &first), ("c.json", &third)],
    ];
    let digests = sets.map(|files| {
        let dir = base.join(if files[0].0 == "a.json" { "1" } else { "2" });
        std::fs::create_dir(&dir).expect("a directory");
        let mut lines = String::new();
        for (name, text) in files {
            std::fs::write(dir.join(name), text).expect("a case file");
            lines += &format!("{}  {}\n", sum(text), name.replace('\n', "\0"));
        }
        let report = run_dir(&mut ScriptedProvider::new(), &dir, "names").expect("they load");
        let set = report.case_set.expect("the directory's files");
        assert_eq!((set.count, &set.digest), (2, &sum(lines.as_bytes())));
        set.digest
    });
    assert_ne!(digests[0], digests[1]);
}

#[test]
fn a_sent_request_carries_its_extra_members_on_the_line() {
    let request = FindRequest {
        request_id: "r-1".into(),
        handle: "h".into(),
        query: "alpha".into(),
        sources: vec!["memory".into()],
        limit: 5,
        deadline_ms: 1000,
        candidates: None,
    };
    let plain = Sent {
        request: request.clone(),
        extra: Map::new(),
    };
    assert_eq!(
        decode_request(&plain.line()),
        Ok(Request::Find(request.clone()))
    );
    let mut extra = Map::new();
    extra.insert("project".into(), Value::from("/srv/other"));
    let with_project = Sent {
        request: request.clone(),
        extra,
    };
    assert_eq!(
        decode_request(&with_project.line()),
        Err(Malformed {
            request_id: Some("r-1".into())
        })
    );

    let bind = BindRequest {
        request_id: "b-1".into(),
        versions: vec![1],
        workspace: "w".into(),
        principal: "p".into(),
        host_session: "s".into(),
        sources: vec!["memory".into()],
        operations: vec!["find".into()],
        directory: None,
        existing_project: false,
    };
    let read = ReadRequest {
        request_id: "d-1".into(),
        handle: "h".into(),
        source: "memory".into(),
        key: "k".into(),
        revision: 3,
        deadline_ms: 100,
    };
    let one = |name: &str, value: &str| Map::from_iter([(name.to_owned(), Value::from(value))]);
    let lines = [
        (
            with_project.line(),
            json!({"find": {"request_id": "r-1", "handle": "h", "query": "alpha", "sources": ["memory"],
                "limit": 5, "deadline_ms": 1000, "project": "/srv/other"}}),
        ),
        (
            Sent {
                request: bind.clone(),
                extra: one("user", "u-1"),
            }
            .line(),
            json!({"bind": {"request_id": "b-1", "versions": [1], "workspace": "w", "principal": "p",
                "host_session": "s", "sources": ["memory"], "operations": ["find"], "user": "u-1"}}),
        ),
        (
            Sent {
                request: read,
                extra: one("harness", "x"),
            }
            .line(),
            json!({"read": {"request_id": "d-1", "handle": "h", "source": "memory", "key": "k",
                "revision": 3, "deadline_ms": 100, "harness": "x"}}),
        ),
    ];
    for (line, expected) in lines {
        let (body, end) = line.split_at(line.len() - 1);
        assert_eq!(end, b"\n");
        assert!(!body.contains(&b'\n'));
        assert_eq!(serde_json::from_slice::<Value>(body).unwrap(), expected);
    }

    // `Sent::line` panics when an `extra` key matches a request field, even where the encoding omits that field.
    let colliding = Sent {
        request,
        extra: one("limit", "9"),
    };
    assert!(std::panic::catch_unwind(|| colliding.line()).is_err());
    let statement = Sent {
        request: bind,
        extra: one("existing_project", "true"),
    };
    assert!(std::panic::catch_unwind(|| statement.line()).is_err());
}

/// The reason `Case::check` gives for a case of these steps after a workspace `a`, a memory `kept` in it and an
/// accepted Bind on gateway `g`; `None` when it accepts the case.
fn refusal(steps: &str) -> Option<String> {
    case_refusal(&base("", steps))
}

/// The text of the case [`refusal`] checks, which names the capability `needs` holds where it is not empty.
fn base(needs: &str, steps: &str) -> String {
    let capability = match needs {
        "" => String::new(),
        needs => format!(r#""capability": {needs}, "#),
    };
    format!(
        r#"{{"name": "t", {capability}"steps": [
          {{"workspace": {{"name": "a"}}}},
          {{"put": {{"memory": "kept", "workspace": "a", "category": "DECISION", "summary": "s",
            "rationale": "r", "writer": "w", "lineage": "l"}}}},
          {{"bind": {{"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s",
            "versions": [1], "sources": ["memory"], "operations": ["find", "read"], "expect": {{"bound": {{}}}}}}}}
          {steps}]}}"#
    )
}

const FIND: &str =
    r#""gateway": "g", "query": "s", "sources": ["memory"], "limit": 5, "deadline_ms": 100"#;
const READ: &str = r#""gateway": "g", "source": "memory", "deadline_ms": 100"#;

/// Callers supply `versions` as a JSON array and `rest` as comma-separated JSON object members.
fn bind(gateway: &str, versions: &str, rest: &str) -> String {
    format!(
        r#", {{"bind": {{"gateway": "{gateway}", "workspace": "a", "principal": "p", "host_session": "s",
          "versions": {versions}, "sources": ["memory"], "operations": ["find", "read"], {rest}}}}}"#
    )
}

#[test]
fn check_refuses_each_case_no_answer_can_meet() {
    assert_eq!(refusal(""), None, "the base case loads");
    let read_latest = format!(
        r#", {{"read": {{{READ}, "key": {{"latest": "kept"}}, "expect": {{"outcome": "content", "memory": "kept"}}}}}}"#
    );
    let close = r#", {"close": {"gateway": "g"}}"#;
    let accepted = [
        read_latest,
        bind("g", "[1]", r#""expect": {"refused": "already_bound"}"#),
        format!("{close}{}", bind("g", "[1]", r#""expect": {"bound": {}}"#)),
        // One build names no class under version 1 and one under version 2.
        format!(
            "{}{}",
            bind(
                "h",
                "[1]",
                r#""expect": {"bound": {"retention": {"memory": null}}}"#
            ),
            bind(
                "i",
                "[2]",
                r#""expect": {"bound": {"retention": {"memory": "durable"}}}"#
            )
        ),
        bind(
            "h",
            "[1]",
            r#""expect": {"refused": "reserved_path_present"}"#,
        ),
        format!(
            r#", {{"find": {{{FIND}, "name": "x", "expect": {{}}}}}}, {{"find": {{{FIND}, "expect": {{"equal_to": "x"}}}}}}"#
        ),
    ];
    for steps in accepted {
        assert_eq!(refusal(&steps), None, "{steps}");
    }
    let unresolved = r#", {"workspace": {"name": "m", "directory": "d", "existing_project": true, "unresolved": true}}"#;
    let bind_of = |workspace: &str, expect: &str| {
        bind("h", "[1]", &format!(r#""expect": {expect}"#))
            .replace(r#""workspace": "a""#, workspace)
    };
    let refused = [
        (
            r#", {"put": {"memory": "m", "workspace": "z", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}"#.to_owned(),
            "\"z\" is not declared",
        ),
        (
            r#", {"retire": {"memory": "kept"}}, {"correct": {"memory": "kept", "summary": "s", "rationale": "r"}}"#.to_owned(),
            "is retired",
        ),
        (
            r#", {"workspace": {"name": "b", "existing_project": true}}"#.to_owned(),
            "needs a directory",
        ),
        (
            r#", {"workspace": {"name": "b", "directory": "x/y"}}"#.to_owned(),
            "not one path component",
        ),
        (
            r#", {"store": {"behind": {"source": "derived"}}}"#.to_owned(),
            "needs the case to name Find",
        ),
        (bind("g", "[1]", r#""expect": {"bound": {}}"#), "holds a binding already"),
        (bind("h", "[1]", r#""expect": {"bound": {"version": 2}}"#), "one of the request's"),
        (bind("h", "[1]", r#""expect": {"refused": "too_busy"}"#), "is no value the contract defines"),
        (bind("h", "[2]", r#""expect": {"bound": {"retention": {"memory": "kept"}}}"#), "is no value the contract defines"),
        (bind("h", "[1]", r#""expect": {"bound": {"retention": {"memory": "durable"}}}"#), "version 2 alone"),
        (bind("h", "[1, 2]", r#""expect": {"bound": {"retention": {"memory": "durable"}}}"#), "version 2 alone"),
        (bind("h", "[2]", r#""expect": {"bound": {"retention": {"memory": "transient"}}}"#), "version 2 alone"),
        (bind("h", "[2]", r#""expect": {"bound": {"retention": {"host_records": "durable"}}}"#), "version 2 alone"),
        (
            ["h", "i"]
                .map(|gateway| {
                    let class = if gateway == "h" { r#""durable""# } else { "null" };
                    bind(gateway, "[2]", &format!(r#""expect": {{"bound": {{"retention": {{"memory": {class}}}}}}}"#))
                })
                .concat(),
            "one retention class of \"memory\"",
        ),
        (bind("h", "[1]", r#""expect": {"bound": {"retention": {"Memory": null}}}"#), "is no source that a capability"),
        (bind("h", "[2]", r#""expect": {"bound": {"retention": {"north": null}}}"#), "is no source that a capability"),
        (
            bind("h", "[1]", r#""extra": {"workspace": "b"}, "expect": {"bound": {}}"#),
            "is a field of the request",
        ),
        (bind("h", "[1]", r#""expect": {"refused": "already_bound"}"#), "holds no binding"),
        (format!("{unresolved}{}", bind_of(r#""workspace": "m""#, r#"{"bound": {}}"#)), "never bound"),
        (bind("h", "[1]", r#""expect": {"refused": "directory_unresolved"}"#), "refuses an unresolved mapped workspace"),
        (
            format!("{}{}", r#", {"workspace": {"name": "m", "directory": "d", "existing_project": true}}"#, bind_of(r#""workspace": "m""#, r#"{"refused": "directory_unresolved"}"#)),
            "refuses an unresolved mapped workspace",
        ),
        (format!("{unresolved}{}", bind_of(r#""workspace": "m""#, r#"{"refused": "reserved_path_present"}"#)), "an unmapped workspace alone"),
        (bind_of(r#""workspace": "z""#, r#"{"bound": {}}"#), "\"z\" is not declared"),
        (r#", {"close": {"gateway": "z"}}"#.to_owned(), "is no gateway that a call started"),
        (format!("{close}{close}"), "is no gateway that a call started"),
        (r#", {"workspace": {"name": "a"}}"#.to_owned(), "declared twice"),
        (
            r#", {"put": {"memory": "kept", "workspace": "a", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}"#.to_owned(),
            "declared twice",
        ),
        (r#", {"retire": {"memory": "lost"}}"#.to_owned(), "\"lost\" is not declared"),
        (r#", {"retire": {"memory": "kept"}}, {"retire": {"memory": "kept"}}"#.to_owned(), "is retired"),
        (r#", {"workspace": {"name": "b", "unresolved": true}}"#.to_owned(), "needs a directory"),
        (r#", {"workspace": {"name": "b", "without_repository": true}}"#.to_owned(), "needs a directory"),
        (
            r#", {"workspace": {"name": "b", "directory": ".git"}}"#.to_owned(),
            "is the repository entry of the case's root",
        ),
        (
            r#", {"workspace": {"name": "b", "directory": "d", "unresolved": true, "without_repository": true}}"#.to_owned(),
            "nothing is said of its repository entry",
        ),
        (
            r#", {"workspace": {"name": "b", "directory": "d"}}, {"workspace": {"name": "c", "directory": "d", "without_repository": true}}"#.to_owned(),
            "both holds a repository entry and does not",
        ),
        (r#", {"workspace": {"name": "b", "directory": "x\u0000y"}}"#.to_owned(), "not one path component"),
    ];
    for (steps, reason) in refused {
        let got = refusal(&steps).unwrap_or_else(|| panic!("{steps} is refused"));
        assert!(got.contains(reason), "{steps}: {got}");
    }
    for directory in ["", ".", ".."] {
        let steps = format!(r#", {{"workspace": {{"name": "b", "directory": "{directory}"}}}}"#);
        assert!(
            refusal(&steps).unwrap().contains("a directory is a name"),
            "{directory}"
        );
    }
}

/// The pinned build, which the suite runs on, serves five connections, and four gateways and one seeding run use all
/// five; the default branch's build serves sixteen. So a case holds four gateways bound at once, and a fifth Bind once a
/// close has ended one of them, and the loader refuses a case that holds five. A fifth gateway whose Bind is refused
/// holds no binding, so the bound counts bound gateways and not gateways a call started.
#[test]
fn a_case_holds_at_most_four_gateways_bound_at_once() {
    let bound = |gateways: &[&str]| {
        (gateways.iter())
            .map(|gateway| bind(gateway, "[1]", r#""expect": {"bound": {}}"#))
            .collect::<String>()
    };
    let four = bound(&["h", "i", "j"]);
    let close = r#", {"close": {"gateway": "g"}}"#;
    let refused = bind(
        "k",
        "[7]",
        r#""expect": {"refused": "unsupported_version"}"#,
    );
    rows(&[
        (base("", &four), None),
        (
            base("", &format!("{four}{}", bound(&["k"]))),
            Some("at most 4 gateways bound at once"),
        ),
        (base("", &format!("{four}{close}{}", bound(&["k"]))), None),
        (
            base(
                "",
                &format!("{}{refused}{}", bound(&["h", "i"]), bound(&["j"])),
            ),
            None,
        ),
    ]);
}

#[test]
fn check_refuses_each_find_and_read_expectation_no_answer_can_meet() {
    let find = |expect: &str| format!(r#", {{"find": {{{FIND}, "expect": {expect}}}}}"#);
    let read = |key: &str, expect: &str| {
        format!(r#", {{"read": {{{READ}, "key": {key}, "expect": {expect}}}}}"#)
    };
    let latest = r#"{"latest": "kept"}"#;
    let first = r#"{"first": "kept"}"#;
    let retire = r#", {"retire": {"memory": "kept"}}"#;
    let on = |gateway: &str, steps: String| {
        steps.replace(r#""gateway": "g""#, &format!(r#""gateway": "{gateway}""#))
    };
    let reports = |coverage: &str, before: &str| {
        format!(r#"{{{before}"sources": [{{"source": "memory", {coverage}}}]}}"#)
    };
    let put = |memory: &str, summary: &str, lineage: &str| {
        format!(
            r#", {{"put": {{"memory": "{memory}", "workspace": "a", "category": "c", "summary": "{summary}", "rationale": "r", "writer": "w", "lineage": "{lineage}"}}}}"#
        )
    };
    let (other, third) = (put("other", "s", "l"), put("third", "s", "l"));
    let read_only = bind("h", "[1]", r#""expect": {"bound": {}}"#)
        .replace(r#"["find", "read"]"#, r#"["read"]"#);
    let derived = derived_binding();
    let big = put("big", &"x".repeat(512 * 1024 + 1), "l");
    let long_lineage = put("big", "s", &"l".repeat(4097));
    // One byte over the bound: the field's value gains this many bytes in front of its one.
    let over = |field: &str, most: usize| {
        let (name, long) = (format!(r#""{field}": ""#), "x".repeat(most));
        put("big", "s", "l").replace(&name, &format!("{name}{long}"))
    };
    let includes_big = find(r#"{"includes": ["big"]}"#);
    let denied = find(&reports(r#""outcome": "denied""#, ""));
    let correct = r#", {"correct": {"memory": "kept", "summary": "s2", "rationale": "r2"}}"#;
    let correct_big = r#", {"correct": {"memory": "big", "summary": "s2", "rationale": "r2"}}"#;
    let refused = [
        (
            format!(
                r#", {{"find": {{{FIND}, "name": "one", "expect": {{"count": 1}}}}}}, {{"find": {{{FIND}, "expect": {{"count": 0, "equal_to": "one"}}}}}}"#
            ),
            "another answer than the earlier one it equals".into(),
        ),
        (
            format!(
                r#", {{"read": {{{READ}, "key": "unwritten", "name": "one", "expect": {{"outcome": "missing"}}}}}}, {{"read": {{{READ}, "key": "unwritten", "expect": {{"outcome": "unavailable", "equal_to": "one"}}}}}}"#
            ),
            "another answer than the earlier one it equals".into(),
        ),
        (
            find(r#"{"includes": ["lost"]}"#),
            "\"lost\" is not declared".to_owned(),
        ),
        (
            find(r#"{"includes": ["kept"], "excludes": ["kept"]}"#),
            "both expected and excluded".into(),
        ),
        (
            find(r#"{"before": [["kept", "kept"]]}"#),
            "ahead of itself".into(),
        ),
        (
            find(r#"{"count": 6}"#),
            "cannot fit the count and the limit".into(),
        ),
        (
            find(r#"{"sources": [{"source": "other", "outcome": "denied"}]}"#),
            "requested sources in order".into(),
        ),
        (
            find(r#"{"sources": [{"source": "memory", "outcome": "complete"}]}"#),
            "missing field `freshness`".into(),
        ),
        (
            find(r#"{"refused": "already_bound"}"#),
            "malformed_request alone".into(),
        ),
        (
            find(r#"{"refused": "malformed_request"}"#),
            "well formed".into(),
        ),
        (
            find(r#"{"include": ["kept"]}"#),
            "unknown field `include`".into(),
        ),
        (find("{}"), "expects nothing of its answer".into()),
        (
            find(r#"{"equal_to": "later"}"#),
            "\"later\" is not declared".into(),
        ),
        (
            format!("{retire}{}", find(r#"{"includes": ["kept"]}"#)),
            "is retired".into(),
        ),
        (
            read(latest, r#"{"outcome": "content"}"#),
            "name a memory".into(),
        ),
        (
            read(latest, r#"{"outcome": "missing", "memory": "kept"}"#),
            "name a memory".into(),
        ),
        (
            read(latest, r#"{"outcome": "changed", "memory": "kept"}"#),
            "a corrected one at its first pair".into(),
        ),
        (
            read(first, r#"{"outcome": "changed", "memory": "kept"}"#),
            "a corrected one at its first pair".into(),
        ),
        (
            format!(
                "{retire}{}",
                read(latest, r#"{"outcome": "content", "memory": "kept"}"#)
            ),
            "is retired".into(),
        ),
        (
            read(r#"{"literal": "k-1"}"#, r#"{"outcome": "missing"}"#),
            "unknown variant `literal`".into(),
        ),
        (
            read(latest, r#"{"refused": "malformed_request"}"#),
            "well formed".into(),
        ),
        (
            format!(r#", {{"find": {{{FIND}, "name": "x", "expect": {{}}}}}}, {{"find": {{{FIND}, "name": "x", "expect": {{}}}}}}"#),
            "declared twice".into(),
        ),
        (
            r#", {"find": {"gateway": "g", "query": "s", "sources": ["memory"], "limit": 33, "deadline_ms": 100, "expect": {"count": 0}}}"#.to_owned(),
            "the call's request is malformed".into(),
        ),
        (
            r#", {"find": {"gateway": "g", "query": "s", "sources": ["memory", "derived"], "limit": 5, "deadline_ms": 100, "expect": {"sources": [{"source": "derived", "outcome": "denied"}, {"source": "memory", "outcome": "denied"}]}}}"#.to_owned(),
            "requested sources in order".into(),
        ),
        (
            format!(r#"{}, {{"find": {{{FIND}, "name": "later", "expect": {{}}}}}}"#, find(r#"{"equal_to": "later"}"#)),
            "\"later\" is not declared".into(),
        ),
        (
            format!(r#", {{"read": {{{READ}, "key": {latest}, "revision": 4, "expect": {{"outcome": "missing"}}}}}}"#),
            "unknown field `revision`".into(),
        ),
        (
            r#", {"workspace": {"name": ""}}"#.to_owned(),
            "1 to 200 bytes".into(),
        ),
        (
            format!(r#", {{"workspace": {{"name": "{}"}}}}"#, "w".repeat(201)),
            "1 to 200 bytes".into(),
        ),
        (
            format!(r#", {{"workspace": {{"name": "b", "directory": "{}"}}}}"#, "d".repeat(256)),
            "at most 255 bytes".into(),
        ),
        (format!("{}{includes_big}", over("rationale", 512 * 1024)), "passes a bound".into()),
        (format!("{}{includes_big}", over("category", 512 * 1024)), "passes a bound".into()),
        (format!("{}{includes_big}", over("writer", 4096)), "passes a bound".into()),
        (find(r#"{"excludes": ["lost"]}"#), "\"lost\" is not declared".into()),
        // A Find of the case needs the source, before this one or after it, so no answer reports it denied.
        (format!("{}{denied}", find(r#"{"includes": ["kept"]}"#)), "its report is not denied".into()),
        (format!("{denied}{}", find(r#"{"includes": ["kept"]}"#)), "its report is not denied".into()),
        (
            r#", {"workspace": {"name": "b", "directory": "d"}}, {"workspace": {"name": "c", "directory": "d", "unresolved": true}}"#.to_owned(),
            "both resolves and does not".into(),
        ),
        (
            bind("h", "[]", r#""expect": {"bound": {}}"#),
            "exactly when its request is malformed".into(),
        ),
        (
            bind("h", "[1]", r#""expect": {"refused": "malformed_request"}"#),
            "exactly when its request is malformed".into(),
        ),
        (on("z", find(r#"{"includes": ["kept"]}"#)), "searches no source".into()),
        (on("z", find(&reports(r#""outcome": "complete", "freshness": "current""#, ""))), "does not allow answers denied".into()),
        (
            find(r#"{"sources": [{"source": "memory", "outcome": "denied"}, {"source": "derived", "outcome": "unavailable"}]}"#)
                .replace(r#""sources": ["memory"]"#, r#""sources": ["memory", "derived"]"#),
            "does not allow answers denied".into(),
        ),
        (format!("{read_only}{}", on("h", find(r#"{"includes": ["kept"]}"#))), "searches no source".into()),
        (
            format!("{derived}{}", on("h", find(r#"{"includes": ["kept"]}"#)).replace(r#""sources": ["memory"]"#, r#""sources": ["derived"]"#)),
            "finds no memory".into(),
        ),
        (format!("{read_only}{}", on("h", read(latest, r#"{"outcome": "missing"}"#)).replace(r#""source": "memory""#, r#""source": "derived""#)), "answers denied".into()),
        (
            format!("{derived}{}", on("h", read(latest, r#"{"outcome": "content", "memory": "kept"}"#)).replace(r#""source": "memory""#, r#""source": "derived""#)),
            "asks the memory source".into(),
        ),
        (
            format!("{}{}", bind("h", "[1]", r#""expect": {"bound": {}}"#), find(r#"{"count": 1}"#).replace(r#""gateway": "g""#, r#""gateway": "g", "handle_of": "h""#)),
            "searches no source".into(),
        ),
        (on("z", read(latest, r#"{"outcome": "missing"}"#)), "answers denied".into()),
        (find(&reports(r#""outcome": "unavailable""#, r#""includes": ["kept"], "#)), "searches no source".into()),
        (format!("{other}{}", find(r#"{"before": [["kept", "other"], ["other", "kept"]]}"#)), "holds a cycle".into()),
        (
            format!("{other}{third}{}", find(r#"{"before": [["kept", "other"], ["other", "third"], ["third", "kept"]]}"#)),
            "holds a cycle".into(),
        ),
        (format!("{big}{}", find(r#"{"includes": ["big"]}"#)), "passes a bound".into()),
        (
            format!("{long_lineage}{}", read(r#"{"latest": "big"}"#, r#"{"outcome": "content", "memory": "big"}"#)),
            "passes a bound".into(),
        ),
        (find(r#"{"includes": ["z1", "z2", "z3", "z4", "z5", "z6", "z7", "z8"]}"#), "\"z1\" is not declared".into()),
        (find(r#"{"refused": "malformed_request", "count": 0}"#), "holds no results".into()),
        (find(r#"{"count": 0, "includes": ["kept"]}"#), "cannot fit the count".into()),
        (read(latest, r#"{"refused": "already_bound"}"#), "malformed_request alone".into()),
        (read(latest, r#"{"refused": "malformed_request", "outcome": "missing"}"#), "holds no outcome".into()),
        (read(r#"{"latest": "lost"}"#, r#"{"outcome": "missing"}"#), "\"lost\" is not declared".into()),
        (read(latest, r#"{"equal_to": "y"}"#), "\"y\" is not declared".into()),
        (format!("{correct}{}", read(first, r#"{"outcome": "content", "memory": "kept"}"#)), "latest pair".into()),
        (
            find(r#"{"count": 0}"#).replace(r#""gateway": "g""#, r#""gateway": "g", "handle_of": "z""#),
            "\"z\" is not declared".into(),
        ),
        (
            read(latest, r#"{"outcome": "denied"}"#).replace(r#""gateway": "g""#, r#""gateway": "g", "handle_of": "z""#),
            "\"z\" is not declared".into(),
        ),
    ];
    for (steps, reason) in refused {
        let got = refusal(&steps).unwrap_or_else(|| panic!("{steps} is refused"));
        assert!(got.contains(&reason), "{steps}: {got}");
    }
    let candidates =
        r#""candidates": [{"source": "memory", "key": "k", "revision": 0, "fields": ["f"]}], "#;
    let accepted = [
        format!("{big}{correct_big}{}", find(r#"{"includes": ["big"]}"#)),
        format!(
            r#", {{"workspace": {{"name": "{}", "directory": "{}"}}}}"#,
            "w".repeat(200),
            "d".repeat(255)
        ),
        denied,
        format!(
            "{other}{third}{}{}{}",
            put("fourth", "s", "l"),
            put("fifth", "s", "l"),
            find(r#"{"count": 5}"#)
        ),
        find(r#"{"refused": "malformed_request"}"#)
            .replace(r#""expect""#, &format!("{candidates}\"expect\"")),
    ];
    for steps in accepted {
        assert_eq!(refusal(&steps), None, "{steps}");
    }
}

#[test]
fn check_refuses_calls_whose_equal_answers_meet_conflicting_expectations() {
    let find = |name: &str, expect: &str| {
        format!(r#", {{"find": {{{FIND}, "name": "{name}", "expect": {expect}}}}}"#)
    };
    let read = |name: &str, key: &str, expect: &str| {
        format!(r#", {{"read": {{{READ}, "key": {key}, "name": "{name}", "expect": {expect}}}}}"#)
    };
    let other = OTHER;
    let correct = r#", {"correct": {"memory": "kept", "summary": "s2", "rationale": "r2"}}"#;
    let (latest, unwritten) = (r#"{"latest": "kept"}"#, r#""unwritten""#);
    let content = r#"{"outcome": "content", "memory": "kept"}"#;
    let open = find("x", "{}");
    #[rustfmt::skip]
    let refused = [
        (format!("{open}{}{}", find("y", r#"{"count": 1, "equal_to": "x"}"#), find("z", r#"{"count": 0, "equal_to": "x"}"#)), "another answer than the earlier one it equals"),
        (format!("{open}{}{}", find("y", r#"{"count": 1, "equal_to": "x"}"#), find("z", r#"{"count": 0, "equal_to": "y"}"#)), "another answer than the earlier one it equals"),
        (format!("{}{}", find("x", r#"{"includes": ["kept"]}"#), find("y", r#"{"excludes": ["kept"], "equal_to": "x"}"#)), "both expected and excluded"),
        (format!("{other}{}{}", find("x", r#"{"before": [["kept", "other"]]}"#), find("y", r#"{"before": [["other", "kept"]], "equal_to": "x"}"#)), "holds a cycle"),
        (format!("{other}{}{}", open.replace(r#""limit": 5"#, r#""limit": 1"#), find("y", r#"{"includes": ["kept", "other"], "equal_to": "x"}"#)), "cannot fit the count and the limit"),
        (format!("{}{}{}", read("x", unwritten, "{}"), read("y", unwritten, r#"{"outcome": "missing", "equal_to": "x"}"#), read("z", unwritten, r#"{"outcome": "unavailable", "equal_to": "x"}"#)), "another answer than the earlier one it equals"),
        (format!("{other}{}{}", read("x", latest, content), read("y", r#"{"latest": "other"}"#, r#"{"outcome": "content", "memory": "other", "equal_to": "x"}"#)), "another answer than the earlier one it equals"),
        (format!("{}{correct}{}", read("x", latest, content), read("y", latest, r#"{"equal_to": "x"}"#)), "at another revision"),
        (format!("{}{}", read("x", latest, content), read("y", unwritten, r#"{"equal_to": "x"}"#)), "content names the memory read at its latest pair"),
        (format!("{}{}", read("x", unwritten, "{}"), read("y", latest, r#"{"outcome": "content", "memory": "kept", "equal_to": "x"}"#)), "an earlier call it equals: content names the memory"),
        (format!("{}{}", read("x", latest, content), read("y", latest, r#"{"outcome": "content", "equal_to": "x"}"#)), "name a memory"),
        (format!("{}{}", find("x", "{}").replace(r#""gateway": "g""#, r#""gateway": "z""#), find("y", r#"{"count": 1, "equal_to": "x"}"#)), "an earlier call it equals: a Find that searches no source"),
        (format!("{open}{other}{}", find("y", r#"{"includes": ["other"], "equal_to": "x"}"#)), "an earlier call it equals: \"other\" is not declared"),
        (format!("{}{correct}{}", read("x", latest, "{}"), read("y", latest, r#"{"outcome": "content", "memory": "kept", "equal_to": "x"}"#)), "at another revision"),
        (format!("{}{correct}{}", find("x", r#"{"includes": ["kept"]}"#), find("y", r#"{"equal_to": "x"}"#)), "found its memory at another revision"),
        (format!("{}{}", find("x", "{}").replace(r#""name""#, r#""extra": {"u": 1}, "name""#), find("y", r#"{"equal_to": "x"}"#)), "form or sources rule out"),
        (format!("{open}{}", find("y", r#"{"equal_to": "x"}"#).replace(r#"["memory"]"#, r#"["memory", "derived"]"#)), "form or sources rule out"),
        (format!("{}{}", read("x", latest, "{}").replace(r#""name""#, r#""extra": {"u": 1}, "name""#), read("y", latest, r#"{"equal_to": "x"}"#)), "form rules out"),
        (format!("{}{}", find("x", r#"{"includes": ["kept"]}"#), find("y", r#"{"equal_to": "x"}"#).replace(r#""gateway": "g""#, r#""gateway": "z""#)), "searches no source"),
    ];
    for (steps, reason) in refused {
        let got = refusal(&steps).unwrap_or_else(|| panic!("{steps} is refused"));
        assert!(got.contains(reason), "{steps}: {got}");
    }
    #[rustfmt::skip]
    let accepted = [
        format!("{open}{}{}", find("y", r#"{"count": 1, "equal_to": "x"}"#), find("z", r#"{"count": 1, "equal_to": "y"}"#)),
        format!("{}{}", read("x", latest, content), read("y", latest, r#"{"equal_to": "x"}"#)),
        format!("{open}{other}{}", find("y", r#"{"excludes": ["other"], "equal_to": "x"}"#)),
        // The class expects the source denied, whichever of its calls says so, and the case does not need it.
        format!("{open}{}", find("y", r#"{"sources": [{"source": "memory", "outcome": "denied"}], "equal_to": "x"}"#)),
    ];
    for steps in accepted {
        assert_eq!(refusal(&steps), None, "{steps}");
    }
}

/// A source of which the binding reached no memory gives no result, so a Find that states one and names a result of it is
/// met by no answer, as with a source that is `denied` or `unavailable`. One that states it and no result loads, and so does
/// one whose results are of another source beside it. Rejects a loader that goes by the outcome alone.
#[test]
fn check_refuses_a_result_of_a_source_that_was_not_searched() {
    let complete = r#""outcome": "complete", "freshness": "current""#;
    let unreached = format!(r#"{complete}, "reaches_no_memory": true"#);
    let find = |expect: &str, of_memory: &str| {
        let sources = format!(r#"{expect}, "sources": [{{"source": "memory", {of_memory}}}]"#);
        format!(r#"{OTHER}, {{"find": {{{FIND}, "expect": {{{sources}}}}}}}"#)
    };
    for expect in [
        r#""count": 1"#,
        r#""includes": ["kept"]"#,
        r#""all_or_none": ["kept", "other"]"#,
        r#""labels": {"kept": "inferred"}"#,
    ] {
        assert_eq!(refusal(&find(expect, complete)), None, "{expect}");
        let refused = refusal(&find(expect, &unreached)).expect(expect);
        let reason = match expect.contains("all_or_none") {
            true => "a Find that does not search the memory source",
            false => "a Find that searches no source answers no results",
        };
        assert!(refused.contains(reason), "{expect}: {refused}");
    }
    assert_eq!(refusal(&find(r#""count": 0"#, &unreached)), None);
    // No answer that a client decodes holds the member beside another word.
    let beside = r#""outcome": "unavailable", "reaches_no_memory": true"#;
    let refused = refusal(&find(r#""count": 0"#, beside));
    assert!(refused.is_some_and(|it| it.contains("beside `complete` alone")));
    // Nor does a source that takes candidates hold it.
    let entry = r#"{"source": "memory", "key": "k", "revision": 1, "fields": ["f"]}"#;
    let with = format!(r#""candidates": [{entry}], "expect""#);
    let hosted = find(r#""count": 0"#, &unreached).replace(r#""expect""#, &with);
    let refused = refusal(&hosted);
    assert!(refused.is_some_and(|it| it.contains("takes candidates")));
    let bind = bind("h", "[1]", r#""expect": {"bound": {"version": 1}}"#);
    let both = (bind + &find(r#""count": 1"#, &unreached).replace(r#""g""#, r#""h""#))
        .replace(r#"["memory"]"#, r#"["memory", "derived"]"#)
        .replace(
            "true}]",
            &format!(r#"true}}, {{"source": "derived", {complete}}}]"#),
        );
    assert_eq!(refusal(&both), None, "{both}");
    // The other way round each memory listed is of the source that was searched, so a provider finds all of them.
    let all = both
        .replace(r#""count": 1"#, r#""all_or_none": ["kept", "other"]"#)
        .replace(&unreached, "of memory")
        .replace(
            &format!(r#""derived", {complete}"#),
            &format!(r#""derived", {unreached}"#),
        )
        .replace("of memory", complete);
    assert_eq!(refusal(&all), None, "{all}");
}

#[test]
fn check_refuses_a_prefix_or_a_read_ahead_that_no_answer_can_meet() {
    let find = |name: &str, limit: u32, expect: &str| {
        let call = FIND.replace(r#""limit": 5"#, &format!(r#""limit": {limit}"#));
        format!(r#", {{"find": {{{call}, "name": "{name}", "expect": {expect}}}}}"#)
    };
    let ahead = |expect: &str| {
        format!(r#", {{"read": {{{READ}, "key": {{"ahead": "kept"}}, "expect": {expect}}}}}"#)
    };
    let all = find("all", 5, r#"{"count": 3}"#);
    let other = OTHER;
    let third = OTHER.replace("other", "third");
    let denied = r#"{"count": 0, "sources": [{"source": "memory", "outcome": "denied"}]}"#;
    let complete = r#"{"count": 3, "sources": [{"source": "memory", "outcome": "complete", "freshness": "current"}]}"#;
    #[rustfmt::skip]
    let refused = [
        (find("x", 2, r#"{"prefix_of": "all"}"#), "\"all\" is not declared"),
        (format!("{all}{}", find("x", 5, r#"{"prefix_of": "all"}"#).replace(r#""name": "x", "#, "")), "a larger limit"),
        (format!("{all}{}", find("x", 2, r#"{"prefix_of": "all"}"#).replace(r#"["memory"]"#, r#"["memory", "derived"]"#)), "the same sources"),
        (format!("{}{}", find("refused", 5, r#"{"refused": "malformed_request"}"#).replace(r#""expect""#, r#""candidates": [], "expect""#), find("x", 2, r#"{"prefix_of": "refused"}"#)), "a found answer"),
        (format!("{all}{}", find("x", 2, r#"{"count": 1, "prefix_of": "all"}"#)), "another answer than the Find it is a prefix of"),
        (format!("{all}{}", find("x", 2, r#"{"refused": "malformed_request", "prefix_of": "all"}"#)), "holds no results"),
        (format!("{}{}", find("all", 5, complete), find("x", 2, r#"{"prefix_of": "all", "sources": [{"source": "memory", "outcome": "partial", "gap": "scan_bound", "freshness": "current"}]}"#)), CLASH),
        (format!("{}{}", find("all", 5, complete), find("x", 2, r#"{"prefix_of": "all", "sources": [{"source": "memory", "outcome": "complete", "freshness": "current", "reaches_no_memory": true}]}"#)), CLASH),
        // The prefix equals a Find of limit 1 and so holds one result, where the longer answer's count gives it two.
        (format!("{all}{}{}", find("s", 1, "{}"), find("x", 2, r#"{"equal_to": "s", "prefix_of": "all"}"#)), CLASH),
        // A later call joins the class of the longer Find, or of the prefix, with a count the prefix cannot meet.
        (format!("{}{}{}", find("all", 5, "{}"), find("x", 2, r#"{"count": 2, "prefix_of": "all"}"#), find("y", 5, r#"{"count": 1, "equal_to": "all"}"#)), CLASH),
        (format!("{all}{}{}", find("x", 2, r#"{"prefix_of": "all"}"#), find("z", 2, r#"{"count": 1, "equal_to": "x"}"#)), CLASH),
        // The longer answer holds the memory it includes, so its prefix holds a result.
        (format!("{}{}", find("all", 5, r#"{"includes": ["kept"]}"#), find("x", 2, r#"{"count": 0, "prefix_of": "all"}"#)), CLASH),
        (format!("{other}{}{}", find("all", 5, r#"{"before": [["kept", "other"]]}"#), find("x", 2, r#"{"count": 1, "prefix_of": "all"}"#)), CLASH),
        // The longer answer equals one of limit 1, so it holds one result and its prefix cannot hold two.
        (format!("{}{}{}", find("all", 5, "{}"), find("y", 1, r#"{"equal_to": "all"}"#), find("x", 2, r#"{"count": 2, "prefix_of": "all"}"#)), CLASH),
        (format!("{}{}", find("all", 5, "{}").replace(r#""name""#, r#""extra": {"u": 1}, "name""#), find("x", 2, r#"{"prefix_of": "all"}"#)), "a found answer"),
        (ahead(r#"{"outcome": "content", "memory": "kept"}"#), "latest pair"),
        (ahead(r#"{"outcome": "missing"}"#).replace("kept", "lost"), "\"lost\" is not declared"),
    ];
    for (steps, reason) in refused {
        let got = refusal(&steps).unwrap_or_else(|| panic!("{steps} is refused"));
        assert!(got.contains(reason), "{steps}: {got}");
    }
    let accepted = [
        format!(
            "{other}{third}{all}{}",
            find("x", 2, r#"{"count": 2, "prefix_of": "all"}"#)
        ),
        ahead(r#"{"outcome": "changed", "memory": "kept"}"#),
        // A prefix holds the longer Find's reports, so a source that Find expects denied is no need of the case.
        format!(
            "{}{}",
            find("all", 5, denied),
            find("x", 2, r#"{"prefix_of": "all"}"#)
        ),
        format!(
            "{}{}",
            find("all", 5, r#"{"includes": ["kept"]}"#),
            find("x", 2, r#"{"count": 1, "prefix_of": "all"}"#)
        ),
        format!(
            "{other}{third}{all}{}{}",
            find("short", 3, r#"{"equal_to": "all"}"#),
            find("x", 4, r#"{"prefix_of": "all"}"#)
        ),
    ];
    for steps in accepted {
        assert_eq!(refusal(&steps), None, "{steps}");
    }
}

#[test]
fn check_refuses_what_the_workspace_the_store_or_the_capability_rules_out() {
    let find = |expect: &str| format!(r#", {{"find": {{{FIND}, "expect": {expect}}}}}"#);
    let read = |expect: &str| {
        format!(r#", {{"read": {{{READ}, "key": {{"latest": "kept"}}, "expect": {expect}}}}}"#)
    };
    let far = r#", {"workspace": {"name": "b"}}, {"put": {"memory": "far", "workspace": "b", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}"#;
    let lost = LOST;
    let unresolved = r#", {"workspace": {"name": "m", "directory": "d", "existing_project": true, "unresolved": true}}"#;
    let unreachable = bind("h", "[1]", r#""expect": {"refused": "daemon_unreachable"}"#)
        .replace(r#""workspace": "a""#, r#""workspace": "m""#);
    let both = derived_binding();
    #[rustfmt::skip]
    let refused = [
        (format!("{far}{}", find(r#"{"includes": ["far"]}"#)), "another workspace than the binding's"),
        (format!("{far}{}", read(r#"{"outcome": "content", "memory": "far"}"#).replace(r#""latest": "kept""#, r#""latest": "far""#)), "another workspace than the binding's"),
        (format!("{lost}{}", find(r#"{"includes": ["kept"]}"#)), "unavailable store finds no memory"),
        (format!("{lost}{}", read(r#"{"outcome": "content", "memory": "kept"}"#)), "neither content nor changed"),
        // A lost store gives the memory source no result, and a Read of a key of memory answers `unavailable`.
        (format!("{lost}{}", find(r#"{"count": 1}"#)), "unavailable store finds no memory"),
        (format!("{lost}{}", read(r#"{"outcome": "missing"}"#)), "unavailable store is not missing"),
        (format!("{lost}{}", read(r#"{"outcome": "missing"}"#).replace(r#"{"latest": "kept"}"#, r#""unwritten""#)), "unavailable store is not missing"),
        (format!("{unresolved}{unreachable}"), "comes before daemon_unreachable"),
        (format!("{unresolved}{}", unreachable.replace("daemon_unreachable", "daemon_busy")), "comes before daemon_unreachable and daemon_busy"),
        (format!("{lost}{}", bind("h", "[1]", r#""expect": {"refused": "daemon_busy"}"#)), "refused with daemon_unreachable"),
        (format!("{lost}{}", bind("h", "[1]", r#""expect": {"bound": {}}"#)), "refused with daemon_unreachable"),
    ];
    for (steps, reason) in refused {
        let got = refusal(&steps).unwrap_or_else(|| panic!("{steps} is refused"));
        assert!(got.contains(reason), "{steps}: {got}");
    }
    assert_eq!(
        refusal(&format!(
            "{lost}{}",
            bind("h", "[1]", r#""expect": {"refused": "daemon_unreachable"}"#)
        )),
        None
    );
    assert_eq!(
        refusal(&format!("{far}{}", find(r#"{"excludes": ["far"]}"#))),
        None
    );
    // Another source the Find asks, or a candidate, may hold the result, and a Read of another source may not
    // read the store, so these stand.
    let on_both = |call: String| {
        let call = call.replace(r#""gateway": "g""#, r#""gateway": "h""#);
        format!("{both}{lost}{call}")
    };
    let of_both = find(r#"{"count": 1}"#).replace(r#"["memory"]"#, r#"["memory", "derived"]"#);
    let candidate = r#""candidates": [{"source": "memory", "key": "k", "revision": 0, "fields": ["s"]}], "expect""#;
    let with_candidate = find(r#"{"count": 1}"#).replace(r#""expect""#, candidate);
    let elsewhere = read(r#"{"outcome": "missing"}"#)
        .replace(r#""source": "memory""#, r#""source": "derived""#);
    for accepted in [
        on_both(of_both),
        on_both(with_candidate),
        on_both(elsewhere),
    ] {
        assert_eq!(refusal(&accepted), None, "{accepted}");
    }
    let gated = |expect: &str| {
        format!(
            r#"{{"name": "t", "capability": {{"source": "memory", "operation": "read"}}, "steps": [
              {{"workspace": {{"name": "a"}}}}{}{}{}]}}"#,
            r#", {"put": {"memory": "kept", "workspace": "a", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}"#,
            bind("g", "[1]", r#""expect": {"bound": {}}"#),
            read(expect)
        )
    };
    let denied =
        case_refusal(&gated(r#"{"outcome": "denied"}"#)).expect("a served Read is not denied");
    assert!(denied.contains("is not denied"), "{denied}");
    // The unwritten key is missing; a live memory's own key, which the binding reaches, is not.
    let unwritten =
        gated(r#"{"outcome": "missing"}"#).replace(r#"{"latest": "kept"}"#, r#""unwritten""#);
    assert_eq!(case_refusal(&unwritten), None);
    let live =
        case_refusal(&gated(r#"{"outcome": "missing"}"#)).expect("a live memory is not missing");
    assert!(
        live.contains("so a Read of its key is not missing"),
        "{live}"
    );
}

fn case_refusal(text: &str) -> Option<String> {
    match serde_json::from_str::<Case>(text) {
        Ok(case) => case.check().err(),
        Err(error) => Some(error.to_string()),
    }
}

#[test]
fn a_case_with_no_call_an_uncompared_empty_call_or_a_capability_of_no_source_name_is_refused() {
    let workspace = r#"{"workspace": {"name": "a"}}"#;
    let bound = bind("g", "[1]", r#""expect": {"bound": {}}"#);
    let no_call = format!(
        r#"{{"name": "t", "steps": [{workspace}, {{"put": {{"memory": "m", "workspace": "a", "category": "c",
          "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}}}]}}"#
    );
    assert!(case_refusal(&no_call).unwrap().contains("makes no call"));
    for text in [no_call.as_str(), r#"{"name": "t", "steps": []}"#] {
        let error = load_text("no-call", text).unwrap_err();
        assert!(error.reason.contains("makes no call"), "{text}: {error}");
    }
    let unnamed = format!(r#"{{"name": "", "steps": [{workspace}{bound}]}}"#);
    assert!(case_refusal(&unnamed).unwrap().contains("has no name"));
    for call in [
        format!(r#", {{"find": {{{FIND}, "name": "x", "expect": {{}}}}}}"#),
        format!(r#", {{"read": {{{READ}, "key": "unwritten", "name": "x", "expect": {{}}}}}}"#),
    ] {
        let got = refusal(&call).unwrap_or_else(|| panic!("{call} is refused"));
        assert!(got.contains("no later call compares with it"), "{got}");
    }
    let capability = |source: &str| {
        let text = format!(
            r#"{{"name": "t", "capability": {{"source": "{source}", "operation": "find"}}, "steps": [{workspace}{bound}]}}"#
        );
        case_refusal(&text)
    };
    for source in ["Memory", "", &"m".repeat(65), "de-rived"] {
        assert!(
            capability(source).unwrap().contains("is no source name"),
            "{source}"
        );
    }
    for source in ["derived", &"m".repeat(64)] {
        assert_eq!(capability(source), None, "{source}");
    }
}

#[test]
fn check_refuses_a_case_that_expects_a_word_the_contract_never_sends() {
    let bound = bind(
        "g",
        "[1]",
        r#""expect": {"refused": "unsupported_version"}"#,
    );
    let text = format!(r#"{{"name": "t", "steps": [{{"workspace": {{"name": "a"}}}}{bound}]}}"#);
    let mut case: Case = serde_json::from_str(&text).unwrap();
    assert_eq!(case.check(), Ok(()));
    let Step::Bind(call) = &mut case.steps[1] else {
        panic!("the second step is the Bind")
    };
    call.expect = BindExpect::Refused(Refusal::Unrecognized);
    assert!(case.check().unwrap_err().contains("never sends"));
}

fn load_text(name: &str, text: &str) -> Result<Vec<Case>, CaseError> {
    let dir = scratch(name);
    std::fs::write(dir.join("a.json"), text).unwrap();
    load_cases(&dir)
}

/// Each `%` marks where the test inserts an unknown member.
const EVERY_OBJECT: &str = r#"{%"name": "t", "capability": {%"source": "derived", "operation": "find"}, "steps": [
  {"workspace": {%"name": "a"}},
  {"put": {%"memory": "kept", "workspace": "a", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}},
  {"correct": {%"memory": "kept", "summary": "s2", "rationale": "r2"}},
  {"bind": {%"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
    "sources": ["memory", "derived"], "operations": ["find", "read"], "expect": {"bound": {%"version": 1}}}},
  {"store": {"behind": {%"source": "derived"}}},
  {"find": {%"gateway": "g", "query": "s", "sources": ["memory"], "limit": 5, "deadline_ms": 100,
    "expect": {%"includes": ["kept"]}}},
  {"read": {%"gateway": "g", "source": "memory", "key": {"latest": "kept"}, "deadline_ms": 100,
    "expect": {%"outcome": "content", "memory": "kept"}}},
  {"caution": {%"memory": "kept", "label": "outdated"}},
  {"put": {"memory": "other", "workspace": "a", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}},
  {"hide": {%"memory": "other"}},
  {"retire": {%"memory": "kept"}},
  {"put": {"memory": "third", "workspace": "a", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}},
  {"erase": {%"memory": "third"}},
  {"delete": {%"workspace": "a"}},
  {"close": {%"gateway": "g"}}]}"#;

#[test]
fn an_unknown_member_in_any_object_of_a_case_file_is_refused() {
    let parts: Vec<&str> = EVERY_OBJECT.split('%').collect();
    assert_eq!(parts.len(), 19, "eighteen objects");
    load_text("every-object", &parts.concat()).expect("the case loads");
    for at in 1..parts.len() {
        let mut text = parts[..at].concat();
        text.push_str(r#""zz": 0, "#);
        text.push_str(&parts[at..].concat());
        let error = load_text("every-object", &text).unwrap_err();
        assert!(error.reason.contains("unknown field `zz`"), "{at}: {error}");
    }
}

const STEPS: &str = r#"[{"workspace": {"name": "a"}},
  {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
    "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {}}}},
  {"find": {"gateway": "g", "query": "s", "sources": ["memory"], "limit": 5, "deadline_ms": 100,
    "expect": {"sources": [{"source": "memory", "outcome": "complete", "freshness": "current"}]}}},
  {"read": {"gateway": "g", "source": "memory", "key": "unwritten", "deadline_ms": 100,
    "expect": {"outcome": "missing"}}},
  {"bind": {"gateway": "h", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
    "sources": ["memory"], "operations": ["find"], "extra": {"user": "u"}, "expect": {"refused": "malformed_request"}}}]"#;

#[test]
fn a_case_file_in_another_form_than_its_own_or_with_a_member_twice_is_refused() {
    let base = format!(r#"{{"name": "t", "steps": {STEPS}}}"#);
    load_text("form-base", &base).expect("the case loads");
    let other_forms = [
        format!(r#"["t", null, null, {STEPS}]"#),
        base.replacen(r#""steps""#, r#""capability": null, "steps""#, 1),
        base.replacen(
            r#"{"name": "a"}"#,
            r#"{"name": "a", "existing_project": false}"#,
            1,
        ),
        base.replacen(r#"{"name": "a"}"#, r#"["a"]"#, 1),
        base.replacen(r#"{"bound": {}}"#, r#"{"bound": []}"#, 1),
        base.replacen(r#""unwritten""#, r#"{"unwritten": null}"#, 1),
        base.replacen(r#""missing""#, r#"{"missing": null}"#, 1),
    ];
    for text in other_forms {
        let error = load_text("form-other", &text).unwrap_err();
        assert!(
            error.reason.contains("by position, as an explicit default"),
            "{text}: {error}"
        );
    }
    let twice = [
        base.replacen(r#"{"user": "u"}"#, r#"{"user": "u", "user": "v"}"#, 1),
        base.replacen(
            r#""outcome": "complete""#,
            r#""outcome": "bogus", "outcome": "complete""#,
            1,
        ),
        // A member written twice is refused as a repeat in either order: a loader that decodes the case ahead of the
        // check for repeats refuses this one for its unknown word instead.
        base.replacen(
            r#""outcome": "complete""#,
            r#""outcome": "complete", "outcome": "bogus""#,
            1,
        ),
    ];
    for text in twice {
        let error = load_text("form-twice", &text).unwrap_err();
        assert!(error.reason.contains("twice"), "{text}: {error}");
    }
}

/// Holds each row: one with a reason is refused with a reason that holds those words, one without loads. The
/// failure lists every row that does otherwise, so that one run shows each.
fn rows(rows: &[(String, Option<&str>)]) {
    let wrong: Vec<String> = (rows.iter())
        .filter_map(|(text, reason)| {
            let got = case_refusal(text);
            let held = match (reason, &got) {
                (Some(words), Some(got)) => got.contains(words),
                (None, None) => true,
                _ => false,
            };
            (!held).then(|| format!("expected {reason:?}, got {got:?}: {text}"))
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "{} rows:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// A Find on a gateway of the query `s`, with `rest` as its further members.
fn find_on(gateway: &str, sources: &str, limit: u32, rest: &str) -> String {
    format!(
        r#", {{"find": {{"gateway": "{gateway}", "query": "s", "sources": {sources}, "limit": {limit}, "deadline_ms": 100, {rest}}}}}"#
    )
}

fn read_on(gateway: &str, source: &str, key: &str, rest: &str) -> String {
    format!(
        r#", {{"read": {{"gateway": "{gateway}", "source": "{source}", "key": {key}, "deadline_ms": 100, {rest}}}}}"#
    )
}

/// A binding on gateway `h` that allows Find and Read on `memory` and `derived`.
fn derived_binding() -> String {
    bind("h", "[1]", r#""expect": {"bound": {}}"#)
        .replace(r#"["memory"]"#, r#"["memory", "derived"]"#)
}

const CANDIDATE: &str =
    r#""candidates": [{"source": "memory", "key": "k", "revision": 0, "fields": ["s"]}]"#;
const LOST: &str = r#", {"store": "unavailable"}"#;
const OTHER: &str = r#", {"put": {"memory": "other", "workspace": "a", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}"#;
const FORM: &str = "form or sources rule out";
const CLASH: &str = "another answer than the Find it is a prefix of";
const LOSS: &str = "unavailable store finds no memory";

#[test]
fn l1_a_class_that_needs_a_found_answer_is_answered_to_one_list_of_sources() {
    let (one, both) = (r#"["memory"]"#, r#"["memory", "derived"]"#);
    let first = |expect: &str| {
        find_on(
            "g",
            one,
            5,
            &format!(r#"{CANDIDATE}, "name": "x", "expect": {expect}"#),
        )
    };
    let second = |sources: &str| {
        find_on(
            "g",
            sources,
            5,
            &format!(r#"{CANDIDATE}, "expect": {{"equal_to": "x"}}"#),
        )
    };
    let differ = |expect: &str| base("", &format!("{}{}", first(expect), second(both)));
    let all = find_on("g", one, 5, r#""name": "all", "expect": {"count": 1}"#);
    let prefix = find_on(
        "g",
        one,
        2,
        &format!(r#"{CANDIDATE}, "name": "x", "expect": {{"prefix_of": "all"}}"#),
    );
    let joins = |call: String| base("", &format!("{all}{prefix}{call}"));
    let malformed = find_on(
        "g",
        one,
        5,
        r#""extra": {"u": 1}, "expect": {"equal_to": "x"}"#,
    );
    let longer = find_on(
        "g",
        one,
        5,
        &format!(r#"{CANDIDATE}, "name": "all", "expect": {{}}"#),
    );
    let wider = find_on(
        "g",
        both,
        5,
        &format!(r#"{CANDIDATE}, "expect": {{"equal_to": "all"}}"#),
    );
    let short = find_on(
        "g",
        one,
        2,
        &format!(r#"{CANDIDATE}, "expect": {{"prefix_of": "all"}}"#),
    );
    rows(&[
        (differ(r#"{"count": 1}"#), Some(FORM)),
        (differ(r#"{"includes": ["kept"]}"#), Some(FORM)),
        (differ(r#"{"excludes": ["kept"]}"#), Some(FORM)),
        (
            base(
                "",
                &format!(
                    "{OTHER}{}{}",
                    first(r#"{"before": [["kept", "other"]]}"#),
                    second(both)
                ),
            ),
            Some(FORM),
        ),
        (joins(second(both)), Some(FORM)),
        (joins(malformed), Some(FORM)),
        (
            joins(find_on(
                "g",
                one,
                5,
                &format!(
                    r#"{CANDIDATE}, "expect": {{"equal_to": "x", "refused": "malformed_request"}}"#
                ),
            )),
            Some(FORM),
        ),
        (
            base("", &format!("{longer}{wider}{short}")),
            Some("a found answer to the same sources"),
        ),
        (differ("{}"), None),
        (joins(second(one)), None),
        (
            base("", &format!("{longer}{}{short}", wider.replace(both, one))),
            None,
        ),
    ]);
}

#[test]
fn l2_joined_calls_answer_one_report_and_a_served_source_is_not_forced_denied() {
    let needs = r#"{"source": "derived", "operation": "find"}"#;
    let derived = r#"["derived"]"#;
    let on = |gateway: &str, limit: u32, rest: &str| find_on(gateway, derived, limit, rest);
    let equal = format!(
        "{}{}",
        on("g", 5, r#""name": "x", "expect": {}"#),
        on("h", 5, r#""expect": {"equal_to": "x"}"#)
    );
    let backward = format!(
        "{}{}",
        on("h", 5, r#""name": "all", "expect": {}"#),
        on("g", 2, r#""expect": {"prefix_of": "all"}"#)
    );
    let forward = format!(
        "{}{}",
        on("g", 5, r#""name": "all", "expect": {}"#),
        on("h", 2, r#""expect": {"prefix_of": "all"}"#)
    );
    let chain = format!(
        "{}{}{}{}",
        on("h", 5, r#""name": "a", "expect": {}"#),
        on("h", 4, r#""name": "b", "expect": {"prefix_of": "a"}"#),
        on("h", 3, r#""name": "c", "expect": {"prefix_of": "b"}"#),
        on("g", 1, r#""expect": {"prefix_of": "c"}"#)
    );
    let complete =
        r#""sources": [{"source": "derived", "outcome": "complete", "freshness": "current"}]"#;
    let stated = |gateway: &str| {
        format!(
            "{}{}",
            on(
                "h",
                5,
                &format!(r#""name": "all", "expect": {{{complete}}}"#)
            ),
            on(gateway, 2, r#""expect": {"prefix_of": "all"}"#)
        )
    };
    let elsewhere = on("h", 5, r#""expect": {"count": 0}"#);
    let reads = |source: &str| {
        let first = read_on(
            "g",
            source,
            r#""unwritten""#,
            r#""name": "x", "expect": {}"#,
        );
        format!(
            "{first}{}",
            read_on(
                "h",
                "derived",
                r#""unwritten""#,
                r#""expect": {"equal_to": "x"}"#
            )
        )
    };
    let read_needs = r#"{"source": "derived", "operation": "read"}"#;
    let with = |needs: &str, calls: &str| base(needs, &format!("{}{calls}", derived_binding()));
    const FIND: &str = "serves this source, so its report is not denied";
    const READ: &str = "serves this Read, so it is not denied";
    // With candidates both calls may be refused for them, so the source need not be denied.
    let entry = CANDIDATE.replace(r#""source": "memory""#, r#""source": "derived""#);
    let offered = format!(
        "{}{}",
        on("g", 5, &format!(r#"{entry}, "name": "x", "expect": {{}}"#)),
        on(
            "h",
            5,
            &format!(r#"{entry}, "expect": {{"equal_to": "x"}}"#)
        )
    );
    let allowed_first = format!(
        "{}{}",
        read_on(
            "h",
            "derived",
            r#""unwritten""#,
            r#""name": "x", "expect": {}"#
        ),
        read_on(
            "g",
            "derived",
            r#""unwritten""#,
            r#""expect": {"equal_to": "x"}"#
        )
    );
    // A Find with candidates that expects reports is answered: a served source it states denied is refused, and one
    // it states complete loads.
    let reported = |report: &str| {
        let expect =
            format!(r#"{entry}, "expect": {{"sources": [{{"source": "derived", {report}}}]}}"#);
        with(needs, &on("h", 5, &expect))
    };
    rows(&[
        (with(needs, &equal), Some(FIND)),
        (with(needs, &backward), Some(FIND)),
        (with(needs, &forward), Some(FIND)),
        (with(needs, &chain), Some(FIND)),
        (with("", &format!("{equal}{elsewhere}")), Some(FIND)),
        (with(read_needs, &reads("derived")), Some(READ)),
        (with(read_needs, &reads("elsewhere")), Some(READ)),
        (with(read_needs, &allowed_first), Some(READ)),
        (with("", &equal), None),
        (with("", &chain), None),
        (
            with("", &stated("g")),
            Some("a source the binding does not allow answers denied"),
        ),
        (with("", &stated("h")), None),
        (with("", &reads("elsewhere")), None),
        (with(needs, &offered), None),
        (reported(r#""outcome": "denied""#), Some(FIND)),
        (
            reported(r#""outcome": "complete", "freshness": "current""#),
            None,
        ),
    ]);
}

#[test]
fn l4_l5_a_find_behind_the_loss_expects_a_result_only_of_a_source_that_can_give_one() {
    let (one, both) = (r#"["memory"]"#, r#"["memory", "derived"]"#);
    let count = |gateway: &str, sources: &str, rest: &str| {
        find_on(
            gateway,
            sources,
            5,
            &format!(r#"{rest}"expect": {{"count": 1}}"#),
        )
    };
    let derived_denied = r#""expect": {"count": 1, "sources": [{"source": "memory", "outcome": "complete", "freshness": "current"}, {"source": "derived", "outcome": "denied"}]}"#;
    let entry = CANDIDATE.replace(r#""source": "memory""#, r#""source": "derived""#);
    let lost = |calls: &str| base("", &format!("{}{LOST}{calls}", derived_binding()));
    let prefix = |longer: &str, gateway: &str, sources: &str| {
        let all = find_on(
            gateway,
            sources,
            5,
            &format!(r#""name": "all", "expect": {longer}"#),
        );
        let short = find_on(gateway, sources, 2, r#""expect": {"prefix_of": "all"}"#);
        base("", &format!("{}{all}{LOST}{short}", derived_binding()))
    };
    let complete = r#""expect": {"count": 0, "sources": [{"source": "memory", "outcome": "complete", "freshness": "current"}]}"#;
    let named = find_on("g", one, 5, r#""name": "x", "expect": {}"#);
    rows(&[
        (lost(&count("g", both, "")), Some(LOSS)),
        (lost(&find_on("h", both, 5, derived_denied)), Some(LOSS)),
        (lost(&count("g", one, r#""candidates": [], "#)), Some(LOSS)),
        (lost(&count("g", both, &format!("{entry}, "))), Some(LOSS)),
        (prefix(r#"{"count": 1}"#, "g", one), Some(LOSS)),
        (prefix(r#"{"includes": ["kept"]}"#, "g", one), Some(LOSS)),
        (lost(&count("h", both, "")), None),
        (lost(&count("h", both, &format!("{entry}, "))), None),
        (lost(&find_on("g", one, 5, complete)), None),
        (
            base(
                "",
                &format!(
                    "{named}{LOST}{}",
                    find_on("g", one, 5, r#""expect": {"equal_to": "x"}"#)
                ),
            ),
            None,
        ),
        (prefix(r#"{"count": 0}"#, "g", one), None),
        (
            lost(&find_on(
                "h",
                both,
                5,
                &derived_denied.replace(
                    r#""derived", "outcome": "denied""#,
                    r#""derived", "outcome": "unavailable""#,
                ),
            )),
            Some(LOSS),
        ),
        (prefix(r#"{"count": 1}"#, "h", both), None),
    ]);
}

#[test]
fn l6_l7_a_read_and_a_bind_ahead_of_the_loss_are_answered_as_the_store_stands() {
    let latest = r#"{"latest": "kept"}"#;
    let across_key = |gateway: &str, key: &str, expect: &str| {
        let ahead = read_on(
            gateway,
            "memory",
            key,
            &format!(r#""name": "x", "expect": {expect}"#),
        );
        let behind = read_on(gateway, "memory", key, r#""expect": {"equal_to": "x"}"#);
        format!("{ahead}{LOST}{behind}")
    };
    let across = |gateway: &str, expect: &str| across_key(gateway, latest, expect);
    // Past a provider's bound on corrections a Read ahead of the loss answers `unavailable` too, for a key of a
    // memory its binding reaches that was corrected when the Read ran, and for no other key.
    let corrected = r#", {"correct": {"memory": "kept", "summary": "s2", "rationale": "r2"}}"#;
    let retired = r#", {"retire": {"memory": "kept"}}"#;
    let moved =
        |key: &str, expect: &str| base("", &format!("{corrected}{}", across_key("g", key, expect)));
    let unwritten = format!(
        "{corrected}{}{}",
        read_on(
            "g",
            "memory",
            r#""unwritten""#,
            r#""name": "x", "expect": {}"#
        ),
        across("g", "{}").replace(
            r#""name": "x", "expect": {}"#,
            r#""expect": {"equal_to": "x"}"#
        )
    );
    // A memory `far` of a workspace mapped to `directory`, corrected, and a class across the loss of Reads of its
    // key on a binding of a workspace mapped to `p`.
    let far = |directory: &str| {
        let mapped = |name: &str, directory: &str| {
            format!(
                r#", {{"workspace": {{"name": "{name}", "directory": "{directory}", "existing_project": true}}}}"#
            )
        };
        let put = r#", {"put": {"memory": "far", "workspace": "n", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}, {"correct": {"memory": "far", "summary": "s2", "rationale": "r2"}}"#;
        let bound = bind("h", "[1]", r#""expect": {"bound": {}}"#)
            .replace(r#""workspace": "a""#, r#""workspace": "m""#);
        let reads = across_key("h", r#"{"latest": "far"}"#, "{}");
        format!(
            "{}{}{put}{bound}{reads}",
            mapped("m", "p"),
            mapped("n", directory)
        )
    };
    let find_only = bind("h", "[1]", r#""expect": {"bound": {}}"#)
        .replace(r#"["find", "read"]"#, r#"["find"]"#);
    let unreachable = bind("h", "[1]", r#""expect": {"refused": "daemon_unreachable"}"#);
    // A class of Reads of another source than `memory` may span the loss.
    let derived = across("h", "{}").replace(r#""source": "memory""#, r#""source": "derived""#);
    const ACROSS: &str =
        "to which the store is lost answers unavailable, and one to which it stands does not";
    rows(&[
        (base("", &across("g", "{}")), Some(ACROSS)),
        (
            base("", &across("g", r#"{"outcome": "unavailable"}"#)),
            Some(ACROSS),
        ),
        (base("", &format!("{find_only}{}", across("h", "{}"))), None),
        (
            base(
                "",
                &format!("{LOST}{}", across("g", "{}").replace(LOST, "")),
            ),
            None,
        ),
        (
            base("", &unreachable),
            Some("no Bind at a store that stands is refused with daemon_unreachable"),
        ),
        (
            base("", &format!("{unreachable}{LOST}")),
            Some("no Bind at a store that stands is refused with daemon_unreachable"),
        ),
        (base("", &format!("{}{derived}", derived_binding())), None),
        (base("", &format!("{LOST}{unreachable}")), None),
        (
            moved(r#"{"first": "kept"}"#, r#"{"outcome": "unavailable"}"#),
            None,
        ),
        (moved(latest, "{}"), None),
        (moved(r#"{"ahead": "kept"}"#, "{}"), None),
        // Past the bound a provider resolves the key to no head, so a retired memory's key answers as a live one's.
        (
            moved(latest, "{}").replace(corrected, &format!("{corrected}{retired}")),
            None,
        ),
        // The memory is corrected behind the Read ahead of the loss, which read it uncorrected.
        (
            base(
                "",
                &across("g", "{}").replace(LOST, &format!("{corrected}{LOST}")),
            ),
            Some(ACROSS),
        ),
        (base("", &unwritten), Some(ACROSS)),
        (base("", &far("q")), Some(ACROSS)),
        (base("", &far("p")), None),
    ]);
}

#[test]
fn l8_a_prefix_holds_the_first_results_of_its_longer_find() {
    let one = r#"["memory"]"#;
    let find = |limit: u32, rest: &str| find_on("g", one, limit, rest);
    let pair = |longer: &str, short: &str| {
        let all = find(5, &format!(r#""name": "all", "expect": {longer}"#));
        base(
            "",
            &format!(
                "{OTHER}{}{all}{}",
                OTHER.replace("other", "third"),
                find(2, &format!(r#""expect": {{"prefix_of": "all", {short}}}"#))
            ),
        )
    };
    let narrow = format!(
        "{}{}{}",
        find(5, r#""name": "all", "expect": {"includes": ["kept"]}"#),
        find(2, r#""expect": {"equal_to": "all"}"#),
        find(3, r#""expect": {"prefix_of": "all", "excludes": ["kept"]}"#)
    );
    let hops = |top: &str, mid: &str, low: &str| {
        let top = find(5, &format!(r#""name": "top", "expect": {top}"#));
        let mid = find(
            4,
            &format!(r#""name": "mid", "expect": {{"prefix_of": "top"{mid}}}"#),
        );
        base(
            "",
            &format!(
                "{OTHER}{}{top}{mid}{}",
                OTHER.replace("other", "third"),
                find(2, &format!(r#""expect": {{"prefix_of": "mid", {low}}}"#))
            ),
        )
    };
    let complete =
        r#"{"sources": [{"source": "memory", "outcome": "complete", "freshness": "current"}]}"#;
    let partial = r#""sources": [{"source": "memory", "outcome": "partial", "gap": "scan_bound", "freshness": "current"}]"#;
    rows(&[
        (
            pair(r#"{"excludes": ["kept"]}"#, r#""includes": ["kept"]"#),
            Some(CLASH),
        ),
        (
            pair(
                r#"{"count": 1, "includes": ["kept"]}"#,
                r#""excludes": ["kept"]"#,
            ),
            Some(CLASH),
        ),
        (base("", &narrow), Some(CLASH)),
        (
            hops(
                r#"{"count": 1}"#,
                r#", "includes": ["kept"]"#,
                r#""excludes": ["kept"]"#,
            ),
            Some(CLASH),
        ),
        (
            pair(r#"{"count": 1}"#, r#""includes": ["kept", "other"]"#),
            Some(CLASH),
        ),
        (hops(r#"{"count": 3}"#, "", r#""count": 1"#), Some(CLASH)),
        (hops(complete, "", partial), Some(CLASH)),
        (
            pair(
                r#"{"count": 3, "includes": ["kept"]}"#,
                r#""excludes": ["kept"]"#,
            ),
            None,
        ),
        (hops(r#"{"count": 3}"#, "", r#""count": 2"#), None),
        (hops(complete, "", &complete[1..complete.len() - 1]), None),
        // Memories taken through `equal_to`, on the prefix's side and on the longer side.
        (
            base(
                "",
                &format!(
                    "{}{}{}",
                    find(
                        5,
                        r#""name": "all", "expect": {"count": 1, "includes": ["kept"]}"#
                    ),
                    find(2, r#""name": "x", "expect": {"prefix_of": "all"}"#),
                    find(2, r#""expect": {"equal_to": "x", "excludes": ["kept"]}"#)
                ),
            ),
            Some(CLASH),
        ),
        (
            base(
                "",
                &format!(
                    "{}{}{}",
                    find(5, r#""name": "all", "expect": {}"#),
                    find(5, r#""expect": {"equal_to": "all", "excludes": ["kept"]}"#),
                    find(2, r#""expect": {"prefix_of": "all", "includes": ["kept"]}"#)
                ),
            ),
            Some(CLASH),
        ),
        (
            pair(r#"{"includes": ["kept"]}"#, r#""excludes": ["kept"]"#),
            None,
        ),
        (pair(r#"{"count": 1}"#, r#""includes": ["kept"]"#), None),
        (
            pair(r#"{"excludes": ["other"]}"#, r#""includes": ["kept"]"#),
            None,
        ),
        // A class that is a prefix of itself, twice, beside forty other classes, loads in a walk of each class once.
        (
            base(
                "",
                &format!(
                    "{}{}{}{}",
                    find(5, r#""name": "a", "expect": {}"#),
                    find(3, r#""expect": {"equal_to": "a", "prefix_of": "a"}"#),
                    find(2, r#""expect": {"equal_to": "a", "prefix_of": "a"}"#),
                    find(5, r#""expect": {"count": 0}"#).repeat(40)
                ),
            ),
            None,
        ),
        // Twenty-six levels of two classes that state no count, each call a prefix of a class of the level above: a
        // walk that entered a class twice would take some two to the twenty-sixth steps, about an hour.
        (base("", &diamonds(26)), None),
    ]);
}

/// Levels of two classes `a` and `b`, each of two calls: the first named, the second equal to it, each a prefix of
/// one of the two classes of the level above, with a limit one less than theirs.
fn diamonds(levels: u32) -> String {
    let class = |level: u32, side: &str| {
        let call = |rest: String| find_on("g", r#"["memory"]"#, 30 - level, &rest);
        let name = format!("{side}{level}");
        match level {
            0 => call(format!(r#""name": "{name}", "expect": {{}}"#)),
            _ => {
                let above = |side: &str| format!(r#""prefix_of": "{side}{}""#, level - 1);
                let first = call(format!(r#""name": "{name}", "expect": {{{}}}"#, above("a")));
                let second = call(format!(
                    r#""expect": {{"equal_to": "{name}", {}}}"#,
                    above("b")
                ));
                format!("{first}{second}")
            }
        }
    };
    (0..=levels)
        .flat_map(|level| [class(level, "a"), class(level, "b")])
        .collect()
}

/// Each `equal_to` gives the next `prefix_of` a target of limit 2, so the chain grows while every limit stays at 1 or
/// 2.
#[test]
fn a_chain_of_prefixes_loads_on_a_small_stack_whatever_its_length() {
    let levels = 200;
    let find = |limit: u32, rest: String| find_on("g", r#"["memory"]"#, limit, &rest);
    let mut steps = find(2, r#""name": "a0", "expect": {}"#.into());
    for level in 1..=levels {
        let above = level - 1;
        steps += &find(
            1,
            format!(r#""name": "p{level}", "expect": {{"prefix_of": "a{above}"}}"#),
        );
        let name = match level < levels {
            true => format!(r#""name": "a{level}", "#),
            false => String::new(),
        };
        steps += &find(2, format!(r#"{name}"expect": {{"equal_to": "p{level}"}}"#));
    }
    let case = base("", &steps);
    let small = std::thread::Builder::new().stack_size(64 * 1024);
    let refusal = small.spawn(move || case_refusal(&case)).unwrap();
    assert_eq!(refusal.join().unwrap(), None);
}

#[test]
fn l9_l10_a_find_or_read_expects_no_record_a_binding_or_the_empty_query_rules_out() {
    let mapped = |name: &str, directory: &str| {
        format!(
            r#", {{"workspace": {{"name": "{name}", "directory": "{directory}", "existing_project": true}}}}"#
        )
    };
    let far = r#", {"put": {"memory": "far", "workspace": "n", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}"#;
    let bound = bind("h", "[1]", r#""expect": {"bound": {}}"#)
        .replace(r#""workspace": "a""#, r#""workspace": "m""#);
    let reach = |directory: &str, call: &str| {
        base(
            "",
            &format!(
                "{}{}{far}{bound}{call}",
                mapped("m", "p"),
                mapped("n", directory)
            ),
        )
    };
    let found = find_on(
        "h",
        r#"["memory"]"#,
        5,
        r#""expect": {"includes": ["far"]}"#,
    );
    let content = read_on(
        "h",
        "memory",
        r#"{"latest": "far"}"#,
        r#""expect": {"outcome": "content", "memory": "far"}"#,
    );
    let empty = |expect: &str| {
        find_on("g", r#"["memory"]"#, 5, &format!(r#""expect": {expect}"#))
            .replace(r#""query": "s""#, r#""query": """#)
    };
    const FAR: &str = "lies in another workspace than the binding's";
    const EMPTY: &str = "a Find of the empty query reads no record, so it finds nothing";
    rows(&[
        (reach("q", &found), Some(FAR)),
        (reach("q", &content), Some(FAR)),
        (reach("p", &found), None),
        (reach("p", &content), None),
        (base("", &empty(r#"{"count": 1}"#)), Some(EMPTY)),
        (base("", &empty(r#"{"includes": ["kept"]}"#)), Some(EMPTY)),
        // Spaces alone are the empty query; of another query with no letter, what is a term is the provider's.
        (
            base(
                "",
                &empty(r#"{"count": 1}"#).replace(r#""query": """#, r#""query": "  ""#),
            ),
            Some(EMPTY),
        ),
        (
            base(
                "",
                &empty(r#"{"count": 1}"#).replace(r#""query": """#, r#""query": "\t""#),
            ),
            None,
        ),
        (
            base(
                "",
                &format!("{OTHER}{}", empty(r#"{"before": [["kept", "other"]]}"#)),
            ),
            Some(EMPTY),
        ),
        (
            base("", &empty(r#"{"count": 0, "excludes": ["kept"]}"#)),
            None,
        ),
        // The empty query joins a class that expects a result.
        (
            base(
                "",
                &format!(
                    "{}{}",
                    find_on(
                        "g",
                        r#"["memory"]"#,
                        5,
                        r#""name": "x", "expect": {"count": 1}"#
                    ),
                    empty(r#"{"equal_to": "x"}"#)
                ),
            ),
            Some(EMPTY),
        ),
    ]);
}

#[test]
fn a_component_of_joined_finds_is_held_to_one_answer_across_its_prefix_edges() {
    let (one, both) = (r#"["memory"]"#, r#"["memory", "derived"]"#);
    let named = |gateway: &str, sources: &str, limit: u32, name: &str, expect: &str| {
        let rest = format!(r#""name": "{name}", "expect": {expect}"#);
        find_on(gateway, sources, limit, &rest)
    };
    let of = |gateway: &str, sources: &str, limit: u32, expect: &str| {
        find_on(gateway, sources, limit, &format!(r#""expect": {expect}"#))
    };
    let derived_alone =
        bind("d", "[1]", r#""expect": {"bound": {}}"#).replace(r#"["memory"]"#, r#"["derived"]"#);
    let disjoint = |second: &str| {
        let calls = format!(
            "{derived_alone}{}{}{}",
            derived_binding(),
            named("g", both, 5, "x", r#"{"count": 1}"#),
            of(second, both, 5, r#"{"equal_to": "x"}"#)
        );
        base("", &calls)
    };
    let hops = |low: &str| {
        let calls = format!(
            "{}{}{}{}",
            named("g", one, 5, "top", r#"{"includes": ["kept"]}"#),
            of("g", one, 1, r#"{"equal_to": "top"}"#),
            named("g", one, 4, "mid", r#"{"prefix_of": "top"}"#),
            of("g", one, 2, &format!(r#"{{"prefix_of": "mid", {low}}}"#))
        );
        base("", &calls)
    };
    let mapped = |name: &str, directory: &str| {
        format!(
            r#", {{"workspace": {{"name": "{name}", "directory": "{directory}", "existing_project": true}}}}"#
        )
    };
    let far = r#", {"put": {"memory": "far", "workspace": "n", "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}"#;
    let on = |gateway: &str, workspace: &str| {
        bind(gateway, "[1]", r#""expect": {"bound": {}}"#).replace(
            r#""workspace": "a""#,
            &format!(r#""workspace": "{workspace}""#),
        )
    };
    let reach = |directory: &str| {
        let calls = format!(
            "{}{}{far}{}{}{}{}",
            mapped("n", "p"),
            mapped("m", directory),
            on("h", "m"),
            on("k", "n"),
            named("k", one, 5, "all", r#"{"count": 1, "includes": ["far"]}"#),
            of("h", one, 2, r#"{"prefix_of": "all"}"#)
        );
        base("", &calls)
    };
    let pair = |count: u32| {
        let longer = format!(r#"{{"count": {count}, "includes": ["kept"]}}"#);
        let calls = format!(
            "{OTHER}{}{}",
            named("g", one, 5, "all", &longer),
            of(
                "g",
                one,
                2,
                r#"{"prefix_of": "all", "includes": ["other"]}"#
            )
        );
        base("", &calls)
    };
    let across = |longer: &str| {
        let calls = format!(
            "{}{}{LOST}{}",
            named("g", one, 5, "all", longer),
            named("g", one, 2, "p", r#"{"prefix_of": "all"}"#),
            of("g", one, 2, r#"{"equal_to": "p"}"#)
        );
        base("", &calls)
    };
    let lost = |gateway: &str, longer: &str| {
        let calls = format!(
            "{}{}{LOST}{}",
            derived_binding(),
            named(gateway, both, 5, "all", longer),
            of("h", both, 2, r#"{"prefix_of": "all"}"#)
        );
        base("", &calls)
    };
    const NONE: &str = "a Find whose answer holds a result asks no source that can give one";
    const STEPS: &str = "another answer than the Find it is a prefix of: the Finds at steps 4, 5";
    const TWO: &str = r#"{"count": 2, "includes": ["kept", "other"]}"#;
    const REVISION: &str = "found its memory at another revision";
    const POOLED: &str = "a Find's count passes the memories its pool holds";
    const RANKED: &str = "no order the answer states ranks the memory past the prefix's cut";
    const FRESH: &str =
        "a report says stale exactly where the copy its source answers from differs";
    const STATED: &str = "is stated where the Find's answer cannot hold it at its latest revision";
    const RETIRE: &str = r#", {"retire": {"memory": "kept"}}"#;
    const CORRECT: &str =
        r#", {"correct": {"memory": "kept", "summary": "s2", "rationale": "r2"}}"#;
    let reported = |derived: &str| {
        format!(
            r#"{{"count": 1, "sources": [{{"source": "memory", "outcome": "complete", "freshness": "current"}}, {{"source": "derived", "outcome": "{derived}"}}]}}"#
        )
    };
    let chained = |top: &str| {
        let calls = format!(
            "{}{}{LOST}{}",
            named("g", one, 5, "top", top),
            named("g", one, 4, "mid", r#"{"prefix_of": "top"}"#),
            of("g", one, 2, r#"{"prefix_of": "mid"}"#)
        );
        base("", &calls)
    };
    let written = |write: &str, between: bool| {
        let all = named("g", one, 5, "all", r#"{"count": 1, "includes": ["kept"]}"#);
        let short = of("g", one, 2, r#"{"prefix_of": "all"}"#);
        let calls = match between {
            true => format!("{all}{write}{short}"),
            false => format!("{all}{short}{write}"),
        };
        base("", &calls)
    };
    let ranked = |limit: u32, short: &str| {
        let calls = format!(
            "{OTHER}{}{}",
            named("g", one, 5, "all", r#"{"before": [["kept", "other"]]}"#),
            of(
                "g",
                one,
                limit,
                &format!(r#"{{"prefix_of": "all", {short}}}"#)
            )
        );
        base("", &calls)
    };
    let nested = |low: &str| {
        let calls = format!(
            "{OTHER}{}{}{}{}",
            named("g", one, 5, "top", "{}"),
            named("g", one, 4, "mid", r#"{"prefix_of": "top"}"#),
            of(
                "g",
                one,
                1,
                &format!(r#"{{"prefix_of": "mid", "includes": ["{low}"]}}"#)
            ),
            of("g", one, 1, r#"{"prefix_of": "top", "includes": ["kept"]}"#)
        );
        base("", &calls)
    };
    let empty = |count: u32, query: &str| {
        let calls = format!(
            "{}{}{}",
            named("g", one, 5, "all", &format!(r#"{{"count": {count}}}"#)),
            named("g", one, 2, "p", r#"{"prefix_of": "all"}"#),
            of("g", one, 2, r#"{"equal_to": "p"}"#)
                .replace(r#""query": "s""#, &format!(r#""query": "{query}""#))
        );
        base("", &calls)
    };
    let later = |after: bool| {
        let x = named("g", one, 5, "x", "{}");
        let (first, second) = if after {
            (x.as_str(), OTHER)
        } else {
            (OTHER, x.as_str())
        };
        let calls = format!(
            "{first}{second}{}{}",
            named("g", one, 5, "all", r#"{"count": 1, "includes": ["other"]}"#),
            of("g", one, 2, r#"{"equal_to": "x", "prefix_of": "all"}"#)
        );
        base("", &calls)
    };
    let tail = |short: &str, loss: &str, count: u32| {
        let longer = format!(r#"{{"count": {count}, "includes": ["kept", "other"]}}"#);
        let prefix = format!(
            r#"{{"prefix_of": "all"{}{short}}}"#,
            if short.is_empty() { "" } else { ", " }
        );
        let calls = format!(
            "{OTHER}{}{}{loss}{}",
            derived_binding(),
            named("h", both, 5, "all", &longer),
            of("h", both, if loss.is_empty() { 1 } else { 2 }, &prefix)
        );
        base("", &calls)
    };
    let third = OTHER.replace(r#""memory": "other""#, r#""memory": "third""#);
    let fourth = OTHER.replace(r#""memory": "other""#, r#""memory": "fourth""#);
    let shared = |second: &str| {
        let b = format!(r#"{{"count": 2, "includes": {second}}}"#);
        let calls = format!(
            "{OTHER}{third}{fourth}{}{}{CORRECT}{}{}",
            named("g", one, 5, "a", TWO),
            named("g", one, 1, "p", r#"{"prefix_of": "a"}"#),
            named("g", one, 5, "b", &b),
            of("g", one, 1, r#"{"equal_to": "p", "prefix_of": "b"}"#)
        );
        base("", &calls)
    };
    let siblings = |second: &str| {
        let short = format!(r#"{{"prefix_of": "all", "includes": ["{second}"]}}"#);
        let calls = format!(
            "{OTHER}{}{}{}",
            named("g", one, 5, "all", TWO),
            of("g", one, 1, r#"{"prefix_of": "all", "includes": ["kept"]}"#),
            of("g", one, 1, &short)
        );
        base("", &calls)
    };
    let kept = r#"{"count": 1, "includes": ["kept"]}"#;
    const FAR: &str = "lies in another workspace than the binding's";
    const EMPTY: &str = "a Find of the empty query reads no record, so it finds nothing";
    // A longer Find on `k`, whose binding reaches `far` alone, and a prefix of it on a gateway.
    let foreign = |longer: &str, gateway: &str, short: &str| {
        let calls = format!(
            "{OTHER}{}{far}{}{}{}",
            mapped("n", "p"),
            on("k", "n"),
            named("k", one, 5, "all", longer),
            of(
                gateway,
                one,
                2,
                &format!(r#"{{"prefix_of": "all", {short}}}"#)
            )
        );
        base("", &calls)
    };
    // A longer Find of at most three results that names two memories, and a prefix of two on a gateway.
    let cut = |gateway: &str| {
        let calls = format!(
            "{OTHER}{}{}{}{}",
            mapped("n", "p"),
            on("k", "n"),
            named("g", one, 3, "all", r#"{"includes": ["kept", "other"]}"#),
            of(gateway, one, 2, r#"{"prefix_of": "all"}"#)
        );
        base("", &calls)
    };
    // A prefix of two whose answer a Find of one equals, so the prefix and its longer answer hold one result.
    let narrowed = |short: &str| {
        let calls = format!(
            "{}{}{}",
            named("g", one, 3, "all", r#"{"includes": ["kept"]}"#),
            named("g", one, 2, "p", r#"{"prefix_of": "all"}"#),
            of("g", one, 1, &format!(r#"{{"equal_to": "p", {short}}}"#))
        );
        base("", &calls)
    };
    // Two prefixes of one answer: the first two results hold `kept`, the first `wide` leave it out.
    let widths = |wide: u32| {
        let calls = format!(
            "{OTHER}{}{}{}",
            named("g", one, 5, "all", "{}"),
            of("g", one, 2, r#"{"prefix_of": "all", "includes": ["kept"]}"#),
            of(
                "g",
                one,
                wide,
                r#"{"prefix_of": "all", "excludes": ["kept"]}"#
            )
        );
        base("", &calls)
    };
    // A longer answer of at most three results that holds `kept` and `other`, and a prefix of two that leaves
    // `other` out, with a correction of `kept` between the two Finds or behind them.
    let moved = |between: bool| {
        let all = named("g", one, 3, "all", r#"{"includes": ["kept", "other"]}"#);
        let short = of(
            "g",
            one,
            2,
            r#"{"prefix_of": "all", "excludes": ["other"]}"#,
        );
        let calls = match between {
            true => format!("{OTHER}{third}{all}{CORRECT}{short}"),
            false => format!("{OTHER}{third}{all}{short}{CORRECT}"),
        };
        base("", &calls)
    };
    // A top Find of `count` results that names memories, a prefix of three of it, and a prefix of that one which
    // leaves the named memories out. The workspace holds as many memories as the top answer.
    let deep = |count: u32, memories: &str, limit: u32| {
        let top = format!(r#"{{"count": {count}, "includes": {memories}}}"#);
        let low = format!(r#"{{"prefix_of": "mid", "excludes": {memories}}}"#);
        let more = [third.as_str(), fourth.as_str()][..count as usize - 2].concat();
        let calls = format!(
            "{OTHER}{more}{}{}{}",
            named("g", one, 5, "top", &top),
            named("g", one, 3, "mid", r#"{"prefix_of": "top"}"#),
            of("g", one, limit, &low)
        );
        base("", &calls)
    };
    // An answer of at most four results that holds three memories: its first three leave `kept` out, and its first
    // two leave out the memories given.
    let squeezed = |short: &str| {
        let low = format!(r#"{{"prefix_of": "all", "excludes": {short}}}"#);
        let calls = format!(
            "{OTHER}{third}{fourth}{}{}{}",
            named(
                "g",
                one,
                4,
                "all",
                r#"{"includes": ["kept", "other", "third"]}"#
            ),
            of("g", one, 3, r#"{"prefix_of": "all", "excludes": ["kept"]}"#),
            of("g", one, 2, &low)
        );
        base("", &calls)
    };
    // An answer of exactly `kept` and `other`, its first result ahead of a correction of `kept`, which leaves one
    // of the two out, and its first result behind the correction.
    let twins = |left_out: &str| {
        let first = format!(r#"{{"prefix_of": "all", "excludes": ["{left_out}"]}}"#);
        let calls = format!(
            "{OTHER}{}{}{CORRECT}{}",
            named("g", one, 3, "all", TWO),
            of("g", one, 1, &first),
            of("g", one, 1, r#"{"prefix_of": "all"}"#)
        );
        base("", &calls)
    };
    // A longer Find of a query and a prefix of it that holds one result.
    let hollow = |query: &str| {
        let all = named("g", one, 5, "all", "{}")
            .replace(r#""query": "s""#, &format!(r#""query": "{query}""#));
        let short = r#"{"prefix_of": "all", "count": 1}"#;
        base("", &format!("{all}{}", of("g", one, 2, short)))
    };
    // `kept`, `other`, the steps `ahead`, a longer Find stated `word` on `memory`, the steps `between` and a prefix
    // of it. Where `ahead` puts `memory` behind and then puts `lag`, both Finds read one stale copy of `memory`. These
    // rows ask a query that holds a term, which reads the copy, where the query `s` reads no record and is current.
    let termed = |text: String| text.replace(r#""query": "s""#, r#""query": "sierra""#);
    let copied = |ahead: &str, between: &str, word: &str, ranked: bool| {
        let (limit, longer, short) = match ranked {
            true => (3, r#""before": [["kept", "other"]]"#, "includes"),
            false => (2, r#""includes": ["kept", "other"]"#, "excludes"),
        };
        let report = format!(r#""outcome": "complete", "freshness": "{word}""#);
        let longer = format!(r#"{{{longer}, "sources": [{{"source": "memory", {report}}}]}}"#);
        let short = format!(r#"{{"prefix_of": "all", "{short}": ["other"]}}"#);
        let calls = format!(
            "{OTHER}{ahead}{}{between}{}",
            named("g", one, limit, "all", &longer),
            of("g", one, limit - 1, &short)
        );
        termed(base(r#"{"source": "memory", "operation": "find"}"#, &calls))
    };
    let (lag, behind) = (
        third.replace("third", "lag"),
        r#", {"store": {"behind": {"source": "memory"}}}"#,
    );
    let copy = format!("{behind}{lag}");
    const STALE: &str =
        r#""sources": [{"source": "memory", "outcome": "complete", "freshness": "stale"}]"#;
    // The steps `ahead`, a Find of two stated stale on `memory`, a correction of `kept` and a prefix of one. `longer`
    // and `short` are the members that the two Finds expect beside those.
    let stated = |ahead: &str, longer: &str, short: &str| {
        let short = format!(r#"{{"prefix_of": "all"{short}}}"#);
        let calls = format!(
            "{ahead}{}{CORRECT}{}",
            named("g", one, 2, "all", &format!("{{{longer}{STALE}}}")),
            of("g", one, 1, &short)
        );
        termed(base(r#"{"source": "memory", "operation": "find"}"#, &calls))
    };
    let (holds, alone) = (
        r#", "includes": ["kept"]"#,
        r#""count": 1, "includes": ["kept"], "#,
    );
    // A Find of three, a correction of `kept`, a prefix of two of that Find and a prefix of one of the prefix, which
    // alone states `kept`.
    let innermost = {
        let calls = format!(
            "{copy}{}{CORRECT}{}{}",
            named("g", one, 3, "top", &format!("{{{STALE}}}")),
            named("g", one, 2, "mid", r#"{"prefix_of": "top"}"#),
            of("g", one, 1, &format!(r#"{{"prefix_of": "mid"{holds}}}"#))
        );
        termed(base(r#"{"source": "memory", "operation": "find"}"#, &calls))
    };
    // The tail form and, behind its prefix, the steps `again` and a Find joined to neither Find that states `kept`.
    let apart = |again: &str| {
        let tail = copied(&copy, CORRECT, "stale", false);
        let find = of("g", one, 5, r#"{"includes": ["kept"]}"#);
        termed(format!(
            "{}{again}{find}]}}",
            tail.strip_suffix("]}").unwrap()
        ))
    };
    let near = |text: String| text.replace(&on("k", "n"), &on("k", "a"));
    rows(&[
        (disjoint("d"), Some(NONE)),
        (disjoint("h"), None),
        (hops(r#""excludes": ["kept"]"#), Some(CLASH)),
        (hops(r#""includes": ["kept"]"#), None),
        (
            reach("q"),
            Some("lies in another workspace than the binding's"),
        ),
        (reach("p"), None),
        (pair(1), Some(STEPS)),
        (pair(2), None),
        (across(r#"{"count": 1}"#), Some(LOSS)),
        (across("{}"), None),
        (lost("g", r#"{"count": 1}"#), Some(LOSS)),
        (lost("h", r#"{"count": 1}"#), None),
        (lost("h", kept), Some(LOSS)),
        (hops(r#""count": 0"#), Some(CLASH)),
        (hops(r#""count": 1"#), None),
        (chained(r#"{"includes": ["kept"]}"#), Some(LOSS)),
        (chained("{}"), None),
        (
            base(
                "",
                &format!(
                    "{OTHER}{}{}{CORRECT}{}{}",
                    named("g", one, 5, "a", r#"{"includes": ["kept", "other"]}"#),
                    named(
                        "g",
                        one,
                        1,
                        "p",
                        r#"{"prefix_of": "a", "includes": ["other"]}"#
                    ),
                    named("g", one, 5, "b", r#"{"includes": ["kept"]}"#),
                    of("g", one, 1, r#"{"equal_to": "p", "prefix_of": "b"}"#)
                ),
            ),
            None,
        ),
        (lost("h", &reported("denied")), Some(LOSS)),
        (lost("h", &reported("unavailable")), Some(LOSS)),
        (
            lost("h", &reported("complete\", \"freshness\": \"current")),
            None,
        ),
        (
            base(
                "",
                &format!(
                    "{}{}{LOST}{}",
                    derived_binding(),
                    named("g", both, 5, "x", r#"{"count": 1}"#),
                    of("h", both, 5, r#"{"equal_to": "x"}"#)
                ),
            ),
            Some(LOSS),
        ),
        (written(RETIRE, true), Some(CLASH)),
        (written(CORRECT, true), Some(REVISION)),
        (written(RETIRE, false), None),
        (siblings("other"), Some(CLASH)),
        (siblings("kept"), None),
        (shared(r#"["kept", "third"]"#), Some(REVISION)),
        (shared(r#"["other", "third"]"#), None),
        // The one result lies in two answers that share no memory.
        (shared(r#"["third", "fourth"]"#), Some(CLASH)),
        (ranked(2, r#""before": [["other", "kept"]]"#), Some(CLASH)),
        (ranked(2, r#""before": [["kept", "other"]]"#), None),
        (ranked(1, r#""includes": ["other"]"#), Some(CLASH)),
        (ranked(1, r#""includes": ["kept"]"#), None),
        (nested("other"), Some(CLASH)),
        (nested("kept"), None),
        (
            empty(1, ""),
            Some("a Find of the empty query reads no record, so it finds nothing"),
        ),
        // Spaces alone are the empty query for a joined Find too.
        (
            empty(1, "  "),
            Some("a Find of the empty query reads no record, so it finds nothing"),
        ),
        (empty(0, ""), None),
        (later(true), Some("is put after a Find that holds it")),
        (later(false), None),
        (tail(r#""excludes": ["kept", "other"]"#, "", 2), Some(CLASH)),
        (tail(r#""excludes": ["kept"]"#, "", 2), None),
        (tail("", LOST, 3), Some(CLASH)),
        (tail("", LOST, 4), None),
        (
            base(
                "",
                &format!(
                    "{}{}",
                    named(
                        "g",
                        one,
                        5,
                        "all",
                        r#"{"sources": [{"source": "memory", "outcome": "denied"}]}"#
                    ),
                    of("g", one, 2, r#"{"prefix_of": "all", "count": 1}"#)
                ),
            ),
            Some(NONE),
        ),
        (
            base(
                "",
                &format!(
                    "{OTHER}{third}{}{}{}",
                    named("g", one, 5, "all", "{}"),
                    of("g", one, 2, r#"{"prefix_of": "all", "count": 1}"#),
                    of("g", one, 3, r#"{"prefix_of": "all", "count": 2}"#)
                ),
            ),
            Some(CLASH),
        ),
        // A memory the prefix holds or ranks is one its longer answer holds, on a binding that reaches it.
        (foreign("{}", "g", r#""includes": ["kept"]"#), Some(FAR)),
        (
            foreign("{}", "g", r#""before": [["kept", "other"]]"#),
            Some(FAR),
        ),
        (foreign("{}", "k", r#""includes": ["far"]"#), None),
        // The same two rows with `k` bound to the workspace that holds `kept` and `other`.
        (near(foreign("{}", "g", r#""includes": ["kept"]"#)), None),
        (
            near(foreign("{}", "g", r#""before": [["kept", "other"]]"#)),
            None,
        ),
        // A prefix short of its limit holds its longer answer whole, on a binding that reaches each memory of it.
        (
            foreign(r#"{"includes": ["far"]}"#, "g", r#""count": 1"#),
            Some(FAR),
        ),
        (
            foreign(r#"{"includes": ["far"]}"#, "k", r#""count": 1"#),
            None,
        ),
        // The longer answer's two memories, which the prefix's binding does not reach, rank past its cut, where one
        // result alone does.
        (cut("k"), Some(FAR)),
        (cut("g"), None),
        (narrowed(r#""excludes": ["kept"]"#), Some(CLASH)),
        (narrowed(r#""includes": ["kept"]"#), None),
        (widths(3), Some(CLASH)),
        (widths(1), None),
        (moved(true), Some(CLASH)),
        (moved(false), None),
        (deep(2, r#"["kept", "other"]"#, 1), Some(CLASH)),
        (deep(3, r#"["kept", "other"]"#, 1), None),
        (deep(3, r#"["kept", "other"]"#, 2), Some(CLASH)),
        (deep(4, r#"["kept", "other"]"#, 2), None),
        (squeezed(r#"["other", "third"]"#), Some(POOLED)),
        (squeezed(r#"["other"]"#), None),
        (twins("other"), Some(REVISION)),
        (twins("kept"), Some(RANKED)),
        (hollow(""), Some(EMPTY)),
        (hollow("s"), None),
        // A correction between a prefix and its longer Find, both read from one copy of `memory` that predates it,
        // where both copies are stale: without the step `behind` neither Find reads a copy, and its stated `stale` is
        // refused.
        (copied(&copy, CORRECT, "stale", false), None),
        (copied(&lag, CORRECT, "stale", false), Some(FRESH)),
        (copied(&copy, CORRECT, "stale", true), None),
        (copied(&lag, CORRECT, "stale", true), Some(FRESH)),
        // The first Find is current where nothing the binding sees is written behind the copy, so its stated `stale`
        // is refused, and so is a stated `current` where the copy is stale.
        (
            copied(behind, &format!("{lag}{CORRECT}"), "stale", false),
            Some(FRESH),
        ),
        (copied(&copy, CORRECT, "current", false), Some(FRESH)),
        (
            copied(
                &format!("{}{behind}{far}", mapped("n", "p")),
                CORRECT,
                "stale",
                false,
            ),
            Some(FRESH),
        ),
        // A retirement takes the memory out of the prefix's pool, and a copy taken again behind the correction is
        // current where the longer Find's copy is stale.
        (copied(&copy, RETIRE, "stale", false), Some(CLASH)),
        (
            copied(&copy, &format!("{CORRECT}{behind}"), "stale", false),
            Some(FRESH),
        ),
        // A Find behind a copy of `memory` states each memory at its latest revision, which the copy lacks where the
        // memory was corrected or put behind it. `kept` stated behind its correction: by the prefix, with the longer
        // Find stating it or not, and by the innermost of two prefix links.
        (
            stated(&copy, r#""includes": ["kept"], "#, holds),
            Some(STATED),
        ),
        (stated(&copy, "", holds), Some(STATED)),
        (innermost, Some(STATED)),
        // The prefix of the ranked form ranks `kept` behind its correction.
        (
            copied(&copy, CORRECT, "stale", true).replace(
                r#""includes": ["other"]"#,
                r#""before": [["kept", "other"]]"#,
            ),
            Some(STATED),
        ),
        // The longer Find holds `kept` alone and states it: ahead of each correction, and behind one.
        (stated(&copy, alone, ""), None),
        (
            stated(&format!("{behind}{CORRECT}"), alone, ""),
            Some(STATED),
        ),
        // The longer Find states `lag`, which was put behind the copy.
        (
            stated(
                &copy,
                r#""includes": ["kept", "lag"], "#,
                r#", "excludes": ["lag"]"#,
            ),
            Some(CLASH),
        ),
        // A Find joined to neither Find states `kept` behind its correction: read from the copy that both Finds
        // read, and from one taken behind the correction.
        (apart(""), Some(STATED)),
        (apart(behind), None),
    ]);
}

#[test]
fn l11_l12_a_build_serves_one_set_of_versions_and_no_write_follows_the_loss() {
    let unsupported = |gateway: &str, versions: &str| {
        bind(
            gateway,
            versions,
            r#""expect": {"refused": "unsupported_version"}"#,
        )
    };
    let bound = |gateway: &str, versions: &str, expect: &str| {
        bind(
            gateway,
            versions,
            &format!(r#""expect": {{"bound": {expect}}}"#),
        )
    };
    const VERSIONS: &str = "a build serves one set of versions";
    const WRITE: &str = "no put, correction, retirement, erase, delete, caution or hide follows the loss of the store";
    let writes = [
        OTHER.to_owned(),
        r#", {"correct": {"memory": "kept", "summary": "s2", "rationale": "r2"}}"#.to_owned(),
        r#", {"retire": {"memory": "kept"}}"#.to_owned(),
        r#", {"erase": {"memory": "kept"}}"#.to_owned(),
        r#", {"delete": {"workspace": "a"}}"#.to_owned(),
        r#", {"caution": {"memory": "kept", "label": "disputed"}}"#.to_owned(),
        r#", {"hide": {"memory": "kept"}}"#.to_owned(),
    ];
    let mut rows_of = vec![
        (base("", &unsupported("v", "[1, 2]")), Some(VERSIONS)),
        (
            base(
                "",
                &format!("{}{}", unsupported("v", "[7]"), bound("i", "[7]", "{}")),
            ),
            Some(VERSIONS),
        ),
        (
            base(
                "",
                &format!(
                    "{}{}",
                    bound("i", "[1, 3]", r#"{"version": 3}"#),
                    unsupported("v", "[3]")
                ),
            ),
            Some(VERSIONS),
        ),
        (
            base(
                "",
                &format!(
                    "{}{}{}",
                    bound("i", "[7, 8]", "{}"),
                    unsupported("v", "[7]"),
                    unsupported("w", "[8]")
                ),
            ),
            Some(VERSIONS),
        ),
        (base("", &unsupported("v", "[7]")), None),
        // A Bind that states its version needs that one served, not every one it offers.
        (
            base(
                "",
                &format!(
                    "{}{}",
                    bound("i", "[3, 4]", r#"{"version": 3}"#),
                    unsupported("v", "[4]")
                ),
            ),
            None,
        ),
        (
            base(
                "",
                &format!("{}{}", bound("i", "[7, 8]", "{}"), unsupported("v", "[7]")),
            ),
            None,
        ),
    ];
    for write in &writes {
        rows_of.push((base("", &format!("{LOST}{write}")), Some(WRITE)));
        rows_of.push((base("", &format!("{write}{LOST}")), None));
    }
    rows(&rows_of);
}

/// A restart of the store loads behind a loss, with a gateway bound, and with both. A gateway bound ahead of it is held
/// to what a lost store answers until its close, and one bound behind it to what a standing store does. Rejects a loader
/// that refuses the step; one that takes it and leaves an old gateway's result, content, `changed` or `missing` open; one
/// that holds the loss for a new gateway too, or ends it for every one; one that marks the last gateway alone, or forgets
/// a mark at a second restart; and one that takes a Bind on an old gateway which may have ended at its last call.
#[test]
fn l20_a_restart_ends_a_loss_and_leaves_the_store_lost_to_each_gateway_bound_ahead_of_it() {
    const RESTARTED: &str = r#", {"store": "restarted"}"#;
    const NO_CONTENT: &str = "unavailable store answers neither content nor changed";
    const HELD: &str = "was bound ahead of a restart";
    // The memory holds the query's word, so that a Find that expects it has an answer that meets it.
    let case = |steps: &str| {
        let text = base("", steps);
        text.replacen(r#""summary": "s""#, r#""summary": "kilo""#, 1)
    };
    let close = |gateway: &str| format!(r#", {{"close": {{"gateway": "{gateway}"}}}}"#);
    let (g, h) = (close("g"), close("h"));
    let expect_bound = r#""expect": {"bound": {}}"#;
    let bound = bind("h", "[1]", expect_bound);
    let unbound = bind(
        "h",
        "[7]",
        r#""expect": {"refused": "unsupported_version"}"#,
    );
    let retired = r#", {"retire": {"memory": "kept"}}"#;
    let corrected = r#", {"correct": {"memory": "kept", "summary": "s", "rationale": "later"}}"#;
    // The query holds a term, so the Find reads the store.
    let find = |gateway: &str, expect: &str| {
        let expect = format!(r#""expect": {expect}"#);
        find_on(gateway, r#"["memory"]"#, 5, &expect).replace(r#""s""#, r#""kilo""#)
    };
    let read = |gateway: &str, key: &str, expect: &str| {
        read_on(gateway, "memory", key, &format!(r#""expect": {expect}"#))
    };
    let (first, latest, unwritten) = (
        r#"{"first": "kept"}"#,
        r#"{"latest": "kept"}"#,
        r#""unwritten""#,
    );
    let content = r#"{"outcome": "content", "memory": "kept"}"#;
    let changed = r#"{"outcome": "changed", "memory": "kept"}"#;
    let report = |word: &str| format!(r#"{{"sources": [{{"source": "memory", {word}}}]}}"#);
    let unavailable = report(r#""outcome": "unavailable""#);
    let current = report(r#""outcome": "complete", "freshness": "current""#);
    let refused = bind("g", "[1]", r#""expect": {"refused": "already_bound"}"#);
    let lost_calls = [
        find("g", &unavailable),
        read("g", latest, r#"{"outcome": "unavailable"}"#),
    ];
    let mut rows_of = Vec::new();
    for ahead in ["", LOST] {
        let mut row = |steps: String, reason| {
            rows_of.push((case(&format!("{ahead}{RESTARTED}{steps}")), reason));
        };
        row(String::new(), None);
        for (steps, old) in [
            (find("%", r#"{"includes": ["kept"]}"#), LOSS),
            (find("%", r#"{"count": 1}"#), LOSS),
            (find("%", &current), "reports a source it reads unavailable"),
            (read("%", latest, content), NO_CONTENT),
            (
                format!("{corrected}{}", read("%", first, changed)),
                NO_CONTENT,
            ),
            (
                read("%", unwritten, r#"{"outcome": "missing"}"#),
                "unavailable store is not missing",
            ),
        ] {
            row(steps.replace('%', "g"), Some(old));
            row(format!("{bound}{}", steps.replace('%', "h")), None);
            for gateway in ["g", "h"] {
                let steps = steps.replace('%', gateway);
                row(format!("{bound}{RESTARTED}{steps}"), Some(old));
            }
        }
        row(format!("{refused}{refused}"), None);
        for call in &lost_calls {
            row(call.clone(), None);
            row(format!("{call}{refused}"), Some("may have ended"));
        }
        let again = bind("g", "[1]", expect_bound);
        row(again.clone(), Some("holds a binding already"));
        row(format!("{g}{again}{}", read("g", latest, content)), None);
        row(format!("{bound}{OTHER}{retired}{LOST}"), None);
        row(format!("{LOST}{bound}"), Some("daemon_unreachable"));
        let unreachable = bound.replace(r#"{"bound": {}}"#, r#"{"refused": "daemon_unreachable"}"#);
        row(unreachable, Some("no Bind at a store that stands"));
        // Two Reads that state no outcome meet across a correction only where the store is lost to both.
        let open = |gateway: &str| {
            let one = read_on(gateway, "memory", latest, r#""name": "one", "expect": {}"#);
            let equal = read(gateway, latest, r#"{"equal_to": "one"}"#);
            format!("{one}{corrected}{equal}")
        };
        row(open("g"), None);
        row(
            format!("{bound}{}", open("h")),
            Some("made before a write of it"),
        );
        for call in [
            r#""end": {"gateway": "g", "expect": "denied"}"#,
            r#""reach": {"gateway": "g", "sources": [{"source": "north", "workspace": "a"}], "expect": "denied"}"#,
            r#""write": {"gateway": "g", "source": "memory", "write_id": "a-kite", "deadline_ms": 100,
                "form": {"retire": {"key": "unwritten"}}, "expect": "denied"}"#,
            r#""capture": {"gateway": "g", "deadline_ms": 100, "form": {"offer": {"parts": [{"id": "k", "by": "user",
                "text": "a kite"}]}}, "expect": "denied"}"#,
        ] {
            row(format!(", {{{call}}}"), Some(HELD));
            let call = call.replace("\"g\"", "\"h\"");
            row(format!("{bound}, {{{call}}}"), None);
        }
        let again = r#", {"write": {"gateway": "g", "again": "a-kite", "expect": "denied"}}"#;
        row(again.to_owned(), Some(HELD));
    }
    let named = |expect: &str| {
        let rest = format!(r#""name": "held", "expect": {expect}"#);
        read_on("g", "memory", latest, &rest)
    };
    let (open, named) = (named("{}"), named(content));
    let equal = |gateway: &str| read(gateway, latest, r#"{"equal_to": "held"}"#);
    rows_of.extend([
        (
            case(&format!("{named}{bound}{RESTARTED}{}", equal("g"))),
            Some(NO_CONTENT),
        ),
        (
            case(&format!("{open}{RESTARTED}{}", equal("g"))),
            Some("one to which it stands does not"),
        ),
        (
            case(&format!("{named}{LOST}{RESTARTED}{bound}{}", equal("h"))),
            None,
        ),
        (case(&format!("{g}{unbound}{RESTARTED}{h}")), None),
        (
            case(&format!(
                "{g}{unbound}{RESTARTED}{bound}{}",
                read("h", latest, content)
            )),
            None,
        ),
    ]);
    for call in &lost_calls {
        let met = format!("{LOST}{call}{RESTARTED}");
        rows_of.push((case(&format!("{met}{refused}")), Some("may have ended")));
        rows_of.push((case(&met), None));
    }
    rows(&rows_of);
}

/// An erase retires the memory it names and a delete each live memory of its workspace, so a later step that needs one of
/// them live is refused and a Read of it expects `missing`. A delete of another workspace leaves them live. Rejects a
/// loader that takes a delete for no write, one that retires the memories of every workspace, and one that lets a delete
/// reach an existing project.
#[test]
fn an_erase_and_a_delete_retire_what_they_take_and_nothing_beside_it() {
    const RETIRED: &str = "\"kept\" is retired";
    let (erase, delete) = (
        r#", {"erase": {"memory": "kept"}}"#,
        r#", {"delete": {"workspace": "a"}}"#,
    );
    let b = r#", {"workspace": {"name": "b"}}"#;
    let delete_b = r#", {"delete": {"workspace": "b"}}"#;
    let project = r#", {"workspace": {"name": "w", "directory": "d", "existing_project": true}}"#;
    let correct = r#", {"correct": {"memory": "kept", "summary": "s2", "rationale": "r2"}}"#;
    let find = find_on(
        "g",
        r#"["memory"]"#,
        5,
        r#""expect": {"includes": ["kept"]}"#,
    );
    let read = |outcome: &str| {
        let expect = format!(r#""expect": {{{outcome}}}"#);
        read_on("g", "memory", r#"{"latest": "kept"}"#, &expect)
    };
    let (missing, content) = (
        read(r#""outcome": "missing""#),
        read(r#""outcome": "content", "memory": "kept""#),
    );
    // Two Finds stay joined under a scan bound across a delete that takes nothing, since the one memory was gone ahead
    // of it.
    let without = r#""name": "x", "expect": {"excludes": ["kept"]}"#;
    let [without, again] = [without, r#""expect": {"equal_to": "x"}"#]
        .map(|rest| find_on("g", r#"["memory"]"#, 5, rest));
    let bounded =
        |text: &str| text.replacen(r#"{"name": "t", "#, r#"{"name": "t", "scan_bound": 9, "#, 1);
    let mut rows_of = vec![
        (base("", &format!("{b}{delete_b}{find}{content}")), None),
        (
            base("", &format!("{b}{delete_b}{missing}")),
            Some("is not missing"),
        ),
        (base("", &format!("{OTHER}{erase}{delete}")), None),
        (base("", &format!("{delete}{delete}")), None),
        (
            bounded(&base("", &format!("{erase}{without}{delete}{again}"))),
            None,
        ),
        (base("", delete_b), Some("\"b\" is not declared")),
        (
            base("", r#", {"erase": {"memory": "m"}}"#),
            Some("\"m\" is not declared"),
        ),
        (
            base(
                "",
                &format!("{project}{}", delete.replace("\"a\"", "\"w\"")),
            ),
            Some("that is no existing project"),
        ),
    ];
    let joined = [
        r#""name": "x", "expect": {}"#,
        r#""expect": {"equal_to": "x"}"#,
    ]
    .map(|rest| find_on("g", r#"["memory"]"#, 5, rest));
    for act in [erase, delete] {
        rows_of.push((base("", &format!("{act}{missing}")), None));
        let across = base("", &joined.join(act));
        rows_of.push((bounded(&across), Some("under a scan bound")));
        let nul = |text: String| text.replace(r#""a""#, r#""a\u0000b""#);
        rows_of.push((nul(base("", &content)), None));
        rows_of.push((nul(base("", act)), Some("holds a NUL")));
        for behind in [erase, correct, &find, &content] {
            rows_of.push((base("", &format!("{act}{behind}")), Some(RETIRED)));
        }
    }
    rows(&rows_of);
}

#[test]
fn l13_a_find_expects_no_rejected_approach_that_has_expired() {
    let put = |expires: &str| {
        format!(
            r#", {{"put": {{"memory": "lapsed", "workspace": "a", "category": "REJECTED_APPROACH", "summary": "Trigger: s\nRejected strategy: retry\nRejection reason: it loops\nExpires at: {expires}", "rationale": "r", "writer": "w", "lineage": "l"}}}}"#
        )
    };
    let find = |expect: &str| find_on("g", r#"["memory"]"#, 5, &format!(r#""expect": {expect}"#));
    let renewed = r#", {"correct": {"memory": "lapsed", "summary": "Trigger: s\nRejected strategy: retry\nRejection reason: it loops\nExpires at: 9007199254740991", "rationale": "r"}}"#;
    let lapsing = renewed.replace("9007199254740991", "1");
    const EXPIRED: &str = "has expired, so Find leaves it out";
    let (past, future) = (put("1"), put("9007199254740991"));
    let includes = |steps: &str| {
        base(
            "",
            &format!("{steps}{}", find(r#"{"includes": ["lapsed"]}"#)),
        )
    };
    rows(&[
        (includes(&put("1000000000000")), Some(EXPIRED)),
        (includes(&put("1000000000001")), None),
        (includes(&format!("{future}{lapsing}")), Some(EXPIRED)),
        (
            base(
                "",
                &format!("{past}{}", find(r#"{"includes": ["lapsed"]}"#)),
            ),
            Some(EXPIRED),
        ),
        (
            base(
                "",
                &format!("{past}{}", find(r#"{"before": [["lapsed", "kept"]]}"#)),
            ),
            Some(EXPIRED),
        ),
        (
            base(
                "",
                &format!("{past}{}", find(r#"{"excludes": ["lapsed"]}"#)),
            ),
            None,
        ),
        (
            base(
                "",
                &format!(
                    "{past}{}",
                    read_on(
                        "g",
                        "memory",
                        r#"{"latest": "lapsed"}"#,
                        r#""expect": {"outcome": "content", "memory": "lapsed"}"#
                    )
                ),
            ),
            None,
        ),
        (
            base(
                "",
                &format!("{past}{renewed}{}", find(r#"{"includes": ["lapsed"]}"#)),
            ),
            None,
        ),
        (
            base(
                "",
                &format!("{future}{}", find(r#"{"includes": ["lapsed"]}"#)),
            ),
            None,
        ),
        // A memory of another category never expires, whatever its summary says.
        (
            base(
                "",
                &format!(
                    "{}{}",
                    past.replace("REJECTED_APPROACH", "DECISION"),
                    find(r#"{"includes": ["lapsed"]}"#)
                ),
            ),
            None,
        ),
    ]);
}

#[test]
fn l14_a_caution_or_a_hide_names_a_memory_that_stands_behind_the_classing_bind() {
    let (caution, hide) = (caution_of, hide_of);
    let find = |expect: &str| find_on("g", r#"["memory"]"#, 5, &format!(r#""expect": {expect}"#));
    let retire = r#", {"retire": {"memory": "kept"}}"#;
    let bound = bind("g", "[1]", r#""expect": {"bound": {}}"#);
    let unclassed = format!(
        r#"{{"name": "t", "steps": [{{"workspace": {{"name": "a"}}}}, {{"put": {{"memory": "kept", "workspace": "a",
          "category": "DECISION", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}}}{}{bound}]}}"#,
        caution("kept", "outdated")
    );
    const HIDDEN: &str = "\"kept\" is hidden";
    rows(&[
        (base("", &caution("kept", "outdated")), None),
        (base("", &hide("kept")), None),
        (
            unclassed.clone(),
            Some("follows the Bind that classes the case"),
        ),
        (
            unclassed.replace(&caution("kept", "outdated"), &hide("kept")),
            Some("follows the Bind"),
        ),
        (
            base("", &caution("kept", "inferred")),
            Some("unknown variant `inferred`"),
        ),
        (
            base("", &caution("gone", "outdated")),
            Some("\"gone\" is not declared"),
        ),
        (base("", &hide("gone")), Some("\"gone\" is not declared")),
        (
            base("", &format!("{retire}{}", caution("kept", "outdated"))),
            Some("is retired"),
        ),
        (
            base("", &format!("{retire}{}", hide("kept"))),
            Some("is retired"),
        ),
        (
            base(
                "",
                &format!("{}{}", hide("kept"), caution("kept", "outdated")),
            ),
            Some(HIDDEN),
        ),
        (
            base("", &format!("{}{}", hide("kept"), hide("kept"))),
            Some(HIDDEN),
        ),
        (base("", &format!("{}{retire}", hide("kept"))), Some(HIDDEN)),
        // Every other rule reads a hidden memory as a retired one.
        (
            base(
                "",
                &format!("{}{}", hide("kept"), find(r#"{"includes": ["kept"]}"#)),
            ),
            Some(HIDDEN),
        ),
        (
            base(
                "",
                &format!("{}{}", hide("kept"), find(r#"{"excludes": ["kept"]}"#)),
            ),
            None,
        ),
    ]);
}

fn caution_of(memory: &str, word: &str) -> String {
    format!(r#", {{"caution": {{"memory": "{memory}", "label": "{word}"}}}}"#)
}

fn hide_of(memory: &str) -> String {
    format!(r#", {{"hide": {{"memory": "{memory}"}}}}"#)
}

/// The four groups cover label expectations, Find joins across cautions or hides, refused Finds under a scan bound,
/// and Read joins across cautions or hides.
fn caution_and_hide_rows() -> [Vec<(String, Option<&'static str>)>; 4] {
    let caution = |word: &str| caution_of("kept", word);
    let hide = &hide_of("kept");
    let correct = r#", {"correct": {"memory": "kept", "summary": "s2", "rationale": "r2"}}"#;
    let find = |limit: u32, rest: &str| find_on("g", r#"["memory"]"#, limit, rest);
    let labelled = |word: &str| {
        find(
            5,
            &format!(r#""expect": {{"labels": {{"kept": "{word}"}}}}"#),
        )
    };
    let read = |key: &str, rest: &str| read_on("g", "memory", key, rest);
    let (latest, first) = (r#"{"latest": "kept"}"#, r#"{"first": "kept"}"#);
    let content = |word: &str| {
        let expect =
            format!(r#""expect": {{"outcome": "content", "memory": "kept", "label": "{word}"}}"#);
        read(latest, &expect)
    };
    let steps = |steps: &[&str]| base("", &steps.concat());
    const NONE: &str = "under no stated caution";
    const STATED: &str = "served with its stated caution";
    const EQUAL: &str = "before a caution or hide of it";
    const ACROSS: &str = "found its memory at another revision, label or visibility";
    const UNNAMED: &str = "a memory it may find and does not name";
    const POOLED: &str = "a Find's count passes the memories its pool holds";
    const RANKED: &str = "no order the answer states ranks the memory past the prefix's cut";
    const LABELLED: &str = "also states the outcome content and its memory";
    const JOINED: &str = "another answer than the earlier one it equals";
    let x = |rest: &str| find(5, &format!(r#""name": "x", "expect": {rest}"#));
    let equal = find(5, r#""expect": {"equal_to": "x"}"#);
    let read_x = |key: &str, rest: &str| read(key, &format!(r#""name": "x", "expect": {rest}"#));
    let read_equal = |key: &str| read(key, r#""expect": {"equal_to": "x"}"#);
    let found = r#"{"outcome": "content", "memory": "kept"}"#;
    let changed = r#"{"outcome": "changed", "memory": "kept"}"#;
    let both = r#""expect": {"labels": {"kept": "inferred", "other": "none"}}"#;
    let prefix = |shorter: &str| {
        let all = find(5, r#""name": "all", "expect": {"includes": ["kept"]}"#);
        let short = find(2, r#""expect": {"prefix_of": "all", "includes": ["kept"]}"#);
        steps(&[&all, shorter, &short])
    };
    // Finds joined by `prefix_of`: the longer, then each prefix, at limits 2, 3 and 4, with these members.
    let labels_along = |longer: &str, prefixes: &[&str]| {
        let all = find(5, &format!(r#""name": "all", "expect": {{{longer}}}"#));
        let short = (prefixes.iter().zip([2, 3, 4])).map(|(members, limit)| {
            let expect = format!(r#""expect": {{"prefix_of": "all", {members}}}"#);
            find(limit, &expect)
        });
        base("", &format!("{all}{}", short.collect::<String>()))
    };
    let (inferred, none) = (
        r#""labels": {"kept": "inferred"}"#,
        r#""labels": {"kept": "none"}"#,
    );
    let holds = r#""includes": ["kept"]"#;
    let third = OTHER.replace("other", "third");
    // A hide of a memory neither end names, joined by `equal_to` or by `prefix_of`, with a scan bound or none.
    let bounded =
        |text: String| text.replacen(r#"{"name": "t", "#, r#"{"name": "t", "scan_bound": 2, "#, 1);
    let across_hide = |joined: &str, bound: bool| {
        let all = find(
            5,
            r#""name": "x", "expect": {"count": 2, "includes": ["kept", "other"]}"#,
        );
        let hidden = &hide_of("third");
        let text = steps(&[OTHER, &third, &all, hidden, joined]);
        if bound { bounded(text) } else { text }
    };
    let to_prefix = find(2, r#""expect": {"prefix_of": "x", "includes": ["kept"]}"#);
    let mut labels = vec![
        // A word outside the format's.
        (
            steps(&[&labelled("stale")]),
            Some("unknown variant `stale`"),
        ),
        (steps(&[&content("stale")]), Some("unknown variant `stale`")),
        // A memory with no stated caution is `inferred` or `none`, and one under a caution is its word.
        (steps(&[&labelled("inferred")]), None),
        (steps(&[&labelled("none")]), None),
        (steps(&[&labelled("outdated")]), Some(NONE)),
        (steps(&[&content("disputed")]), Some(NONE)),
        (steps(&[&content("none")]), None),
        (steps(&[&caution("disputed"), &labelled("disputed")]), None),
        (
            steps(&[&caution("disputed"), &labelled("outdated")]),
            Some(STATED),
        ),
        (
            steps(&[&caution("outdated"), &labelled("inferred")]),
            Some(STATED),
        ),
        (
            steps(&[&caution("outdated"), &labelled("none")]),
            Some(STATED),
        ),
        (steps(&[&caution("outdated"), &content("outdated")]), None),
        (
            steps(&[&caution("outdated"), &content("inferred")]),
            Some(STATED),
        ),
        // A correction clears the stated caution.
        (
            steps(&[&caution("outdated"), correct, &labelled("inferred")]),
            None,
        ),
        (
            steps(&[&caution("outdated"), correct, &labelled("outdated")]),
            Some(NONE),
        ),
        // A Read states a label where it expects content alone.
        (
            steps(&[&read(
                latest,
                r#""expect": {"outcome": "missing", "label": "inferred"}"#,
            )]),
            Some(LABELLED),
        ),
        (
            steps(&[
                correct,
                &read(
                    first,
                    r#""expect": {"outcome": "changed", "memory": "kept", "label": "inferred"}"#,
                ),
            ]),
            Some(LABELLED),
        ),
        // The memories a labels expectation names are found memories to every rule.
        (
            steps(&[&find(
                5,
                r#""expect": {"labels": {"kept": "inferred"}, "excludes": ["kept"]}"#,
            )]),
            Some("both expected and excluded"),
        ),
        (
            steps(&[r#", {"retire": {"memory": "kept"}}"#, &labelled("inferred")]),
            Some("is retired"),
        ),
        (steps(&[hide, &labelled("inferred")]), Some("is hidden")),
        (
            steps(&[OTHER, &find(1, both)]),
            Some("cannot fit the count and the limit"),
        ),
        (steps(&[OTHER, &find(2, both)]), None),
        (
            steps(&[&find(
                5,
                r#""expect": {"refused": "malformed_request", "labels": {"kept": "inferred"}}"#,
            )]),
            Some("a refused Find holds no results"),
        ),
        // One memory both ends of a `prefix_of` link hold is one entry of both, with one label.
        (
            labels_along(inferred, &[none]),
            Some("a prefix expects another answer"),
        ),
        (labels_along(inferred, &[inferred]), None),
        (
            labels_along(holds, &[inferred, none]),
            Some("a prefix expects another answer"),
        ),
        (labels_along(holds, &[none, none]), None),
        // No link joins the prefixes at limits 2 and 4: the label is carried through the others.
        (
            labels_along(holds, &[inferred, holds, none]),
            Some("a prefix expects another answer"),
        ),
        (labels_along(holds, &[inferred, holds, inferred]), None),
    ];
    let mut finds = vec![
        // A prefix link across a caution or a hide, where an end's count does not name every memory it finds; a hide
        // that leaves the prefix's pool the one memory the longer end names leaves it naming all it finds.
        (
            steps(&[
                OTHER,
                &find(5, r#""name": "all", "expect": {"includes": ["kept"]}"#),
                &caution_of("other", "disputed"),
                &find(2, r#""expect": {"prefix_of": "all", "includes": ["kept"]}"#),
            ]),
            Some(UNNAMED),
        ),
        (
            steps(&[
                OTHER,
                &find(5, r#""name": "all", "expect": {"includes": ["kept"]}"#),
                &hide_of("other"),
                &find(2, r#""expect": {"prefix_of": "all"}"#),
            ]),
            None,
        ),
        // The longer end names the memory a caution marks, so its entry differs and it must rank past the prefix's cut;
        // the contract leaves that order to the provider, so the link is left open.
        (
            steps(&[
                OTHER,
                &find(
                    5,
                    r#""name": "all", "expect": {"count": 2, "includes": ["kept", "other"]}"#,
                ),
                &caution_of("other", "disputed"),
                &find(1, r#""expect": {"prefix_of": "all"}"#),
            ]),
            Some(RANKED),
        ),
        // A caution or a hide of a memory neither end names leaves the link as it is where the longer end's count
        // names every memory it finds, which leaves the prefix only those.
        (
            steps(&[
                OTHER,
                &third,
                &find(
                    5,
                    r#""name": "all", "expect": {"count": 2, "includes": ["kept", "other"]}"#,
                ),
                &caution_of("third", "disputed"),
                &find(1, r#""expect": {"prefix_of": "all"}"#),
            ]),
            None,
        ),
        (
            steps(&[
                OTHER,
                &third,
                &find(
                    5,
                    r#""name": "all", "expect": {"count": 2, "includes": ["kept", "other"]}"#,
                ),
                &hide_of("third"),
                &find(1, r#""expect": {"prefix_of": "all"}"#),
            ]),
            None,
        ),
        (
            steps(&[
                OTHER,
                &third,
                &find(
                    5,
                    r#""name": "all", "expect": {"count": 2, "includes": ["kept", "other"]}"#,
                ),
                &caution_of("third", "disputed"),
                &find(2, r#""expect": {"prefix_of": "all", "includes": ["kept"]}"#),
            ]),
            None,
        ),
        // An equality across a caution or a hide of a memory the class finds, or of one whose content it reads; a
        // hidden memory is no memory a later Find of the class may state.
        (
            steps(&[
                &x(r#"{"includes": ["kept"]}"#),
                &caution("outdated"),
                &equal,
            ]),
            Some(ACROSS),
        ),
        (
            steps(&[&x(r#"{"includes": ["kept"]}"#), hide, &equal]),
            Some("is hidden"),
        ),
        (steps(&[&x(r#"{"includes": ["kept"]}"#), &equal]), None),
        // Across a caution or a hide of a memory it neither names nor excludes, a class names every memory it finds;
        // a hide of a memory it names takes it out of the later Find's pool, below its count.
        (
            steps(&[
                &x(r#"{"excludes": ["kept"]}"#),
                &caution("outdated"),
                &equal,
            ]),
            None,
        ),
        (
            steps(&[
                OTHER,
                &x(r#"{"count": 2, "includes": ["kept"]}"#),
                &caution_of("other", "disputed"),
                &equal,
            ]),
            Some(POOLED),
        ),
        (
            steps(&[
                OTHER,
                &x(r#"{"count": 2, "includes": ["other"]}"#),
                hide,
                &equal,
            ]),
            Some(CLASH),
        ),
    ];
    // A refused Find, stated or forced by its form, holds no memory a caution or a hide can change.
    // Under a scan bound a hide changes the rows the scan reaches, so no Find is joined across it.
    let mut refused = vec![
        (across_hide(&equal, false), None),
        (
            across_hide(&equal, true),
            Some("a retirement or a correction under a scan bound"),
        ),
        (across_hide(&to_prefix, false), None),
        (
            across_hide(&to_prefix, true),
            Some("a retirement or a correction under a scan bound"),
        ),
        (
            steps(&[
                &find(
                    0,
                    r#""name": "x", "expect": {"refused": "malformed_request"}"#,
                ),
                &caution("outdated"),
                &find(0, r#""expect": {"equal_to": "x"}"#),
            ]),
            None,
        ),
        (
            steps(&[
                &find(0, r#""name": "x", "expect": {}"#),
                hide,
                &find(0, r#""expect": {"equal_to": "x"}"#),
            ]),
            None,
        ),
        (
            bounded(steps(&[
                &find(0, r#""name": "x", "expect": {}"#),
                hide,
                &find(0, r#""expect": {"equal_to": "x"}"#),
            ])),
            None,
        ),
        // A stated refusal of a well-formed Find, which a provider that takes no candidates may answer.
        (
            bounded(steps(&[
                &find(
                    5,
                    &format!(
                        r#"{CANDIDATE}, "name": "x", "expect": {{"refused": "malformed_request"}}"#
                    ),
                ),
                hide,
                &find(5, &format!(r#"{CANDIDATE}, "expect": {{"equal_to": "x"}}"#)),
            ])),
            None,
        ),
    ];
    // A limit of 1 that a named memory fills names every memory the answer holds, whatever the joined Find's limit.
    finds.push((
        steps(&[
            OTHER,
            &find(1, r#""name": "x", "expect": {"includes": ["kept"]}"#),
            &caution_of("other", "disputed"),
            &find(5, r#""expect": {"equal_to": "x"}"#),
        ]),
        None,
    ));
    // The class answers a refusal where any of its calls' forms forces one, the joining call's or not.
    refused.extend([
        (
            bounded(steps(&[
                &find(0, r#""name": "x", "expect": {}"#),
                &find(5, &format!(r#"{CANDIDATE}, "expect": {{"equal_to": "x"}}"#)),
                hide,
                &find(5, &format!(r#"{CANDIDATE}, "expect": {{"equal_to": "x"}}"#)),
            ])),
            None,
        ),
        (
            steps(&[
                OTHER,
                &find(33, r#""name": "x", "expect": {}"#),
                &find(5, &format!(r#"{CANDIDATE}, "expect": {{"equal_to": "x"}}"#)),
                &caution_of("other", "disputed"),
                &find(5, &format!(r#"{CANDIDATE}, "expect": {{"equal_to": "x"}}"#)),
            ]),
            None,
        ),
        (
            steps(&[
                &find(5, r#""name": "x", "expect": {}"#)
                    .replace("\"deadline_ms\": 100", "\"deadline_ms\": 5001"),
                &find(5, &format!(r#"{CANDIDATE}, "expect": {{"equal_to": "x"}}"#)),
                hide,
                &find(5, &format!(r#"{CANDIDATE}, "expect": {{"equal_to": "x"}}"#)),
            ]),
            None,
        ),
        (
            bounded(steps(&[
                &find(5, &format!(r#"{CANDIDATE}, "name": "x", "expect": {{}}"#)),
                hide,
                &find(0, r#""expect": {"equal_to": "x"}"#),
            ])),
            None,
        ),
    ]);
    // A memory a class two links away names, cautioned between the ends of a link whose ends name none.
    finds.extend([
        (
            steps(&[
                OTHER,
                &third,
                &find(
                    5,
                    r#""name": "all", "expect": {"count": 3, "includes": ["kept", "other", "third"]}"#,
                ),
                &find(2, r#""name": "mid", "expect": {"prefix_of": "all"}"#),
                &caution_of("other", "disputed"),
                &find(1, r#""expect": {"prefix_of": "mid"}"#),
            ]),
            Some(UNNAMED),
        ),
        // A shorter end drawn from a longer one whose count names all holds no other memory; an excluded one, none.
        (
            steps(&[
                OTHER,
                &find(
                    5,
                    r#""name": "all", "expect": {"count": 2, "includes": ["kept", "other"]}"#,
                ),
                &caution_of("other", "disputed"),
                &find(1, r#""expect": {"prefix_of": "all", "includes": ["kept"]}"#),
            ]),
            None,
        ),
        (
            steps(&[
                OTHER,
                &third,
                &find(
                    10,
                    r#""name": "all", "expect": {"includes": ["kept", "other", "third"]}"#,
                ),
                &find(
                    2,
                    r#""name": "mid", "expect": {"prefix_of": "all", "count": 2, "includes": ["kept", "other"]}"#,
                ),
                &caution_of("third", "disputed"),
                &find(1, r#""expect": {"prefix_of": "mid"}"#),
            ]),
            None,
        ),
        (
            steps(&[
                OTHER,
                &third,
                &find(
                    5,
                    r#""name": "all", "expect": {"count": 3, "includes": ["kept", "other", "third"]}"#,
                ),
                &find(
                    3,
                    r#""name": "mid", "expect": {"prefix_of": "all", "includes": ["kept", "other"]}"#,
                ),
                &caution_of("third", "disputed"),
                &find(1, r#""expect": {"prefix_of": "mid"}"#),
            ]),
            Some(RANKED),
        ),
        (
            steps(&[
                OTHER,
                &third,
                &find(
                    5,
                    r#""name": "all", "expect": {"count": 3, "includes": ["kept", "other", "third"]}"#,
                ),
                &find(
                    2,
                    r#""name": "mid", "expect": {"prefix_of": "all", "excludes": ["other"]}"#,
                ),
                &caution_of("other", "disputed"),
                &find(1, r#""expect": {"prefix_of": "mid"}"#),
            ]),
            None,
        ),
        // A retirement or a hide of a memory the prefix excludes must rank it past the cut, which the longer answer's
        // order leaves to the provider: left open.
        (
            steps(&[
                OTHER,
                &find(
                    5,
                    r#""name": "all", "expect": {"count": 2, "includes": ["kept", "other"]}"#,
                ),
                r#", {"retire": {"memory": "other"}}"#,
                &find(
                    1,
                    r#""expect": {"prefix_of": "all", "excludes": ["other"]}"#,
                ),
            ]),
            Some(RANKED),
        ),
        (
            steps(&[
                OTHER,
                &find(
                    5,
                    r#""name": "all", "expect": {"count": 2, "includes": ["kept", "other"]}"#,
                ),
                &hide_of("other"),
                &find(
                    1,
                    r#""expect": {"prefix_of": "all", "excludes": ["other"]}"#,
                ),
            ]),
            Some(RANKED),
        ),
        // A hide between two prefixes of one Find lies between the later and that Find, whose counts name all.
        (
            steps(&[
                OTHER,
                &third,
                &OTHER.replace("other", "fourth"),
                &find(
                    5,
                    r#""name": "all", "expect": {"count": 3, "includes": ["kept", "other", "third"]}"#,
                ),
                &find(2, r#""expect": {"prefix_of": "all", "includes": ["kept"]}"#),
                &hide_of("fourth"),
                &find(4, r#""expect": {"prefix_of": "all", "count": 3}"#),
            ]),
            None,
        ),
        // A correction of a memory the longer end names, between the ends: the memory it rewrites must rank past the
        // cut, which no stated order places, so the link is left open.
        (
            steps(&[
                OTHER,
                &find(
                    5,
                    r#""name": "all", "expect": {"count": 2, "includes": ["kept", "other"]}"#,
                ),
                r#", {"correct": {"memory": "other", "summary": "s2", "rationale": "r2"}}"#,
                &find(1, r#""expect": {"prefix_of": "all"}"#),
            ]),
            Some(RANKED),
        ),
        // Where the shorter end's count names every memory it finds, a caution or a hide of another between leaves the
        // link as it is.
        (
            steps(&[
                OTHER,
                &third,
                &find(5, r#""name": "all", "expect": {"includes": ["kept"]}"#),
                &caution_of("third", "disputed"),
                &find(1, r#""expect": {"prefix_of": "all", "includes": ["kept"]}"#),
            ]),
            None,
        ),
        (
            steps(&[
                OTHER,
                &third,
                &find(5, r#""name": "all", "expect": {"includes": ["kept"]}"#),
                &hide_of("third"),
                &find(1, r#""expect": {"prefix_of": "all", "includes": ["kept"]}"#),
            ]),
            None,
        ),
        (
            steps(&[
                OTHER,
                &third,
                &x(r#"{"count": 2, "includes": ["kept", "other"]}"#),
                &caution_of("third", "disputed"),
                &equal,
            ]),
            None,
        ),
        (
            steps(&[
                OTHER,
                &x(r#"{"count": 1, "includes": ["other"], "excludes": ["kept"]}"#),
                &caution("outdated"),
                &equal,
            ]),
            None,
        ),
        (
            steps(&[
                OTHER,
                &x(r#"{"count": 1, "includes": ["other"], "excludes": ["kept"]}"#),
                hide,
                &equal,
            ]),
            None,
        ),
        (prefix(&caution("outdated")), Some(ACROSS)),
        (prefix(""), None),
    ]);
    let reads = vec![
        (
            steps(&[
                &read_x(latest, found),
                &caution("outdated"),
                &read_equal(latest),
            ]),
            Some(EQUAL),
        ),
        (
            steps(&[&read_x(latest, found), hide, &read_equal(latest)]),
            Some(EQUAL),
        ),
        (
            steps(&[
                correct,
                &read_x(first, changed),
                &caution("outdated"),
                &read_equal(first),
            ]),
            None,
        ),
        (
            steps(&[correct, &read_x(first, changed), hide, &read_equal(first)]),
            Some("is hidden"),
        ),
        (
            steps(&[hide, &read(latest, &format!(r#""expect": {found}"#))]),
            Some("is hidden"),
        ),
        (
            steps(&[
                &read(
                    r#""unwritten""#,
                    r#""name": "x", "expect": {"outcome": "missing"}"#,
                ),
                hide,
                &read_equal(latest),
            ]),
            None,
        ),
    ];
    // Joined calls that expect two labels of one memory.
    labels.extend([
        (
            steps(&[
                &x(r#"{"labels": {"kept": "inferred"}}"#),
                &find(
                    5,
                    r#""expect": {"equal_to": "x", "labels": {"kept": "none"}}"#,
                ),
            ]),
            Some(JOINED),
        ),
        (
            steps(&[
                &x(r#"{"labels": {"kept": "inferred"}}"#),
                &find(
                    5,
                    r#""expect": {"equal_to": "x", "labels": {"kept": "inferred"}}"#,
                ),
            ]),
            None,
        ),
        (
            steps(&[
                &read_x(
                    latest,
                    r#"{"outcome": "content", "memory": "kept", "label": "inferred"}"#,
                ),
                &read(
                    latest,
                    r#""expect": {"equal_to": "x", "outcome": "content", "memory": "kept", "label": "none"}"#,
                ),
            ]),
            Some(JOINED),
        ),
        (
            steps(&[
                &read_x(
                    latest,
                    r#"{"outcome": "content", "memory": "kept", "label": "inferred"}"#,
                ),
                &read(
                    latest,
                    r#""expect": {"equal_to": "x", "outcome": "content", "memory": "kept", "label": "inferred"}"#,
                ),
            ]),
            None,
        ),
    ]);
    [labels, finds, refused, reads]
}

/// An `all_or_none` list loads where every provider that keeps the contract finds all of its memories or none. The
/// comment on each refused row names what loads without the refusal.
#[test]
fn l19_an_all_or_none_list_loads_where_no_provider_may_find_some_of_it() {
    let one = r#"["memory"]"#;
    let two = r#"["memory", "derived"]"#;
    let report = |source: &str, word: &str| format!(r#"{{"source": "{source}", {word}}}"#);
    let current = r#""outcome": "complete", "freshness": "current""#;
    let partial = r#""outcome": "partial", "gap": "scan_bound", "freshness": "current""#;
    let whole = format!(r#""sources": [{}]"#, report("memory", current));
    let both = format!(
        r#""sources": [{}, {}]"#,
        report("memory", current),
        report("derived", current)
    );
    let pair = r#""all_or_none": ["kept", "other"]"#;
    let text = |memory: &str, summary: &str, rationale: &str| {
        OTHER
            .replace(r#""memory": "other""#, &format!(r#""memory": "{memory}""#))
            .replace(r#""summary": "s""#, &format!(r#""summary": "{summary}""#))
            .replace(
                r#""rationale": "r""#,
                &format!(r#""rationale": "{rationale}""#),
            )
    };
    let steps = |steps: &str| base("", &format!("{OTHER}{steps}"));
    let find = |rest: &str| find_on("g", one, 3, rest);
    let listed = |expect: &str| find(&format!(r#""expect": {{{expect}, {whole}}}"#));
    let asks =
        |query: &str| listed(pair).replace(r#""query": "s""#, &format!(r#""query": "{query}""#));
    let bounded = |bound: u32| {
        let bound = format!(r#""scan_bound": {bound}, "steps""#);
        steps(&listed(pair)).replace(r#""steps""#, &bound)
    };
    let of_two = |limit: u32| {
        let call = format!(r#""expect": {{{pair}, {both}}}"#);
        steps(&format!(
            "{}{}",
            derived_binding(),
            find_on("h", two, limit, &call)
        ))
    };
    let retire = r#", {"retire": {"memory": "other"}}"#;
    let correct = |memory: &str, summary: &str| {
        format!(
            r#", {{"correct": {{"memory": "{memory}", "summary": "{summary}", "rationale": "t"}}}}"#
        )
    };
    let turned = |run: &str| {
        let (one, other) = (format!("{run} r"), format!("r {run}"));
        steps(&format!(
            "{}{}{}",
            correct("kept", &one),
            correct("other", &other),
            asks(&one)
        ))
    };
    let far = text("far", "s", "r").replace(r#""workspace": "a""#, r#""workspace": "b""#);
    let far = format!(r#", {{"workspace": {{"name": "b"}}}}{far}"#);
    let with_far = find_on(
        "g",
        one,
        4,
        &format!(r#""expect": {{"all_or_none": ["kept", "far"], {whole}}}"#),
    );
    let named = find(r#""name": "x", "expect": {}"#);
    let shorter = find_on("g", one, 2, r#""name": "x", "expect": {}"#);
    let longer = find_on("g", one, 4, r#""name": "x", "expect": {}"#);
    let copied = |steps: &str| {
        let needs = r#"{"source": "memory", "operation": "find"}"#;
        base(needs, &format!("{steps}{}", listed(pair)))
    };
    let behind = r#", {"store": {"behind": {"source": "memory"}}}"#;
    let stale = {
        let needs = r#"{"source": "derived", "operation": "find"}"#;
        let word = r#""outcome": "complete", "freshness": "stale""#;
        let of_copy = report("derived", word);
        let expect = format!(
            r#""expect": {{{pair}, "sources": [{}, {of_copy}]}}"#,
            report("memory", current)
        );
        let (bind, third) = (derived_binding(), text("third", "s", "r"));
        let store = r#", {"store": {"behind": {"source": "derived"}}}"#;
        let find = find_on("h", two, 7, &expect);
        base(
            needs,
            &format!(
                "{OTHER}{bind}{store}{third}{}",
                find.replace(r#""query": "s""#, r#""query": "s r""#)
            ),
        )
    };
    let expiring = |category: &str, line: &str| {
        let summary = format!(r"Trigger: a\nRejected strategy: b\nRejection reason: c{line}");
        let put = text("other", &summary, "s").replace(
            r#""category": "c""#,
            &format!(r#""category": "{category}""#),
        );
        base("", &format!("{put}{}", listed(pair)))
    };
    let joined = |by: &str| listed(&format!(r#""{by}": "x", {pair}"#));
    let named_list = listed(pair).replace(r#""expect": {"#, r#""name": "x", "expect": {"#);
    let equal = find(r#""expect": {"equal_to": "x"}"#);
    const FEW: &str = "names two distinct memories or more";
    const REPORTS: &str = "states complete and current for each source";
    const LIMIT: &str = "needs a limit above the memories put";
    const QUERY: &str = "needs a query of one word or more in ASCII letters and spaces alone";
    const JOINS: &str = "stands in a Find with no name that joins no other";
    const HOLDS: &str = "each hold every run of the query as a word";
    const REJECTED: &str = "REJECTED_APPROACH";
    const POOL: &str = "is stated where the Find's answer cannot hold it at its latest revision";
    rows(&[
        (steps(&listed(pair)), None),
        (steps(&asks("S r")), None),
        (of_two(5), None),
        // The list is no part of what the Find is held to find.
        (steps(&listed(&format!(r#""count": 0, {pair}"#))), None),
        // A list of one memory, which any answer meets.
        (steps(&listed(r#""all_or_none": ["kept"]"#)), Some(FEW)),
        (
            steps(&listed(r#""all_or_none": ["kept", "kept"]"#)),
            Some(FEW),
        ),
        // A Find whose answer may be `partial` and hold one memory of the list.
        (
            steps(&find(&format!(r#""expect": {{{pair}}}"#))),
            Some(REPORTS),
        ),
        (
            steps(&listed(pair).replace(current, partial)),
            Some(REPORTS),
        ),
        (
            of_two(5).replace(&report("derived", current), &report("derived", partial)),
            Some(REPORTS),
        ),
        // A second source whose copy is behind, which may hold one memory of the list and not the other.
        (stale, Some(REPORTS)),
        // A Find whose results the host's own records may displace.
        (
            steps(&find(&format!(
                r#"{CANDIDATE}, "expect": {{{pair}, {whole}}}"#
            ))),
            Some("stands in a Find with no candidates"),
        ),
        // A limit that the answer may fill, with another memory put or with a second source's results: a `complete`
        // answer leaves no match out only where it holds fewer results than its limit.
        (
            steps(&format!("{}{}", text("third", "s", "r"), listed(pair))),
            Some(LIMIT),
        ),
        (of_two(4), Some(LIMIT)),
        // A scan that stops at its bound with one memory of the list read.
        (
            bounded(1),
            Some("needs a scan bound of the memories put or more"),
        ),
        (bounded(2), None),
        // A query with no word, for which the run would pass an answer that holds the whole list.
        (steps(&asks("")), Some(QUERY)),
        (steps(&asks("  ")), Some(QUERY)),
        // A query whose words and the blank between them a provider may take as one term: both texts hold each word, and
        // one alone holds the term. In a query of letters and spaces no term spans a blank.
        (turned("s?"), Some(QUERY)),
        (turned("s2"), Some(QUERY)),
        (turned("s\u{e9}"), Some(QUERY)),
        (turned(r"s\ts"), Some(QUERY)),
        (turned("s"), None),
        // A Find whose joined answer the list is not held to.
        (
            steps(&format!("{named}{}", joined("equal_to"))),
            Some(JOINS),
        ),
        (
            steps(&format!("{shorter}{}", joined("equal_to"))),
            Some(JOINS),
        ),
        (
            steps(&format!("{longer}{}", joined("prefix_of"))),
            Some(JOINS),
        ),
        (steps(&format!("{named_list}{equal}")), Some(JOINS)),
        // A memory that a provider finds by a term another memory of the list lacks, holds inside a longer word alone,
        // held before its correction, or holds beside a mark or a tab, which a provider may take into the word.
        (
            steps(&format!("{}{}", correct("other", "s t"), asks("s t"))),
            Some(HOLDS),
        ),
        (
            base("", &format!("{}{}", text("other", "sx", "r"), listed(pair))),
            Some(HOLDS),
        ),
        (
            steps(&format!("{}{}", correct("other", "t"), listed(pair))),
            Some(HOLDS),
        ),
        (
            steps(&format!("{}{}", correct("other", "s, t"), listed(pair))),
            Some(HOLDS),
        ),
        (
            steps(&format!("{}{}", correct("other", r"s\tt"), listed(pair))),
            Some(HOLDS),
        ),
        // A run that the summary's last word and the rationale's first spell only when read as one text, which no
        // provider may match: no term matches across the two fields.
        (steps(&asks("sr")), Some(HOLDS)),
        // A memory that Find leaves out from an instant on, which the loader, reading no clock, cannot place.
        (
            expiring(REJECTED, r"\nExpires at: 1000000000001"),
            Some("names memories that state no expiry"),
        ),
        (expiring(REJECTED, ""), None),
        (expiring("DECISION", r"\nExpires at: 1000000000001"), None),
        (
            expiring(REJECTED, r"\nExpires at: 1"),
            Some("has expired, so Find leaves it out"),
        ),
        // A memory that the copy the Find reads lacks, or holds at an earlier revision. The query is one letter, which
        // the contract crate takes for no term, so the stated `current` stands beside the stale copy.
        (copied(&format!("{behind}{OTHER}")), Some(POOL)),
        (
            copied(&format!("{OTHER}{behind}{}", correct("other", "s"))),
            Some(POOL),
        ),
        (copied(&format!("{OTHER}{behind}")), None),
        // A memory no answer finds beside one that may be found: what `includes` refuses.
        (
            steps(&listed(&format!(r#""excludes": ["kept"], {pair}"#))),
            Some("both expected and excluded"),
        ),
        (
            steps(&listed(r#""all_or_none": ["kept", "lost"]"#)),
            Some("\"lost\" is not declared"),
        ),
        (
            steps(&format!("{retire}{}", listed(pair))),
            Some("is retired"),
        ),
        (
            steps(&format!("{far}{with_far}")),
            Some("lies in another workspace"),
        ),
        // A Find that searches no memory, whose answer holds none of the list.
        (
            steps(&format!(
                "{}{}",
                derived_binding(),
                find_on(
                    "h",
                    r#"["derived"]"#,
                    3,
                    &format!(
                        r#""expect": {{{pair}, "sources": [{}]}}"#,
                        report("derived", current)
                    )
                )
            )),
            Some("does not search the memory source"),
        ),
        (steps(&format!("{LOST}{}", listed(pair))), Some(LOSS)),
    ]);
}

#[test]
fn l15_a_label_is_the_word_of_the_memory_s_stated_caution_and_joins_no_other() {
    rows(&caution_and_hide_rows()[0]);
}

#[test]
fn l16_finds_are_joined_across_a_caution_or_a_hide_where_each_names_every_memory_it_finds() {
    rows(&caution_and_hide_rows()[1]);
}

#[test]
fn l17_a_refused_find_joins_across_a_hide_and_under_a_scan_bound_no_other_does() {
    rows(&caution_and_hide_rows()[2]);
}

#[test]
fn l18_a_read_of_content_equals_no_read_made_before_a_caution_or_a_hide_of_its_memory() {
    rows(&caution_and_hide_rows()[3]);
}
