//! CF2: the manifest of the contract's release, `release/contract-release.json`, against the checkout the run stands in, and
//! its pinned build against the suite, against the versions and the program that the manifest names, and against what the
//! contract says of its connections and of a data root it refuses. Nothing is rebuilt.

use std::io::Write as _;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::sync::Once;
use std::time::{SystemTime, UNIX_EPOCH};

use portable_conformance::{ScriptedProvider, run_dir, run_release_1};
use portable_contract::CONTRACT_VERSION;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const MANIFEST: &str = "release/contract-release.json";
const PACKAGE: &str = "crates/portable-conformance";
const HOST_REVISION: &str = "release-check";

/// The SHA-256 of the pinned build's own `eidnara-host`, as this line prints it at the repository's root:
/// `base32 -d release/contract-build-linux-x64-gnu.tar.xz.b32 | tar -xJO build/payload/bin/eidnara-host | sha256sum`.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
const PROGRAM: &str = "18d4e5c6d6b0c4ae67a976e70f1a1646f3621bbbd827d082f2acb13fa7c382e0";

/// The root of the checkout that the run stands in, the nearest directory from the working one up that holds this crate,
/// which the run names once on its standard error, a passing one too. Cargo runs a test in its package's directory, and
/// it takes one that another checkout compiled for fresh, so a path fixed at the build can name that other checkout.
fn repository() -> PathBuf {
    static NAMED: Once = Once::new();
    let from = std::env::current_dir().expect("the working directory");
    let holds = |root: &&Path| root.join(PACKAGE).join("Cargo.toml").is_file();
    let root = from.ancestors().find(holds).unwrap_or_else(|| {
        let from = from.display();
        panic!("{from} stands in no checkout of the release: run the check in one")
    });
    let root = root.canonicalize().expect("the repository's root");
    let named = format!("the release check reads the checkout {}\n", root.display());
    NAMED.call_once(|| drop(std::io::stderr().write_all(named.as_bytes())));
    root
}

fn manifest(root: &Path) -> Value {
    let text = std::fs::read(root.join(MANIFEST)).expect("the release manifest");
    serde_json::from_slice(&text).expect("the release manifest is JSON")
}

fn sha256(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|cause| format!("gives {:?}", cause.kind()))?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH);
        let nanos = nanos.expect("a time past the epoch").as_nanos();
        let name = format!("release-{name}-{}-{nanos:x}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let mut directory = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut directory, 0o700);
        directory.create(&path).expect("a scratch directory");
        Self(path.canonicalize().expect("the scratch directory"))
    }
}

/// Removes the directory, but where a daemon may still run on the data root in it, which the tests of the pinned build lay
/// at one of these two places: there a provider's drop leaves its own directory, and names both on standard error.
impl Drop for Scratch {
    fn drop(&mut self) {
        let left = |data: &str| self.0.join(data).join("portable-conformance").try_exists();
        if !["", "p/d"].iter().any(|data| left(data).unwrap_or(true)) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

fn plain(named: &Value) -> Result<&Path, String> {
    let named = named.as_str().filter(|named| !named.is_empty());
    let named = Path::new(named.ok_or("names no path")?);
    let plain = (named.components()).all(|part| matches!(part, Component::Normal(_)));
    plain.then_some(named).ok_or("leaves its root".to_owned())
}

/// `part` resolves `named` under `root` and requires a file or a directory that contains a file.
fn part(root: &Path, named: &Value) -> Result<PathBuf, String> {
    fn holds_a_file(path: &Path) -> bool {
        let entries = || std::fs::read_dir(path).into_iter().flatten().flatten();
        std::fs::symlink_metadata(path).is_ok_and(|meta| {
            meta.is_file() || meta.is_dir() && entries().any(|entry| holds_a_file(&entry.path()))
        })
    }
    let real = root.join(plain(named)?).canonicalize();
    let real = real.map_err(|cause| format!("gives {:?}", cause.kind()))?;
    if !real.starts_with(root) {
        return Err("leaves its root".to_owned());
    }
    let holds = holds_a_file(&real);
    holds.then_some(real).ok_or("holds no file".to_owned())
}

/// Holds `named`, `<file>#<anchor>`, to a file inside `root` with a heading outside its code fences whose anchor on the
/// page is that one.
fn install(root: &Path, named: &Value) -> Result<(), String> {
    let named = named.as_str().ok_or("names no path")?;
    let (path, anchor) = named.split_once('#').ok_or("names no anchor")?;
    let text = std::fs::read_to_string(part(root, &json!(path))?)
        .map_err(|cause| format!("gives {:?}", cause.kind()))?;
    // A fence is closed by a line of its own sign alone, at least as long as the one that opened it.
    let mut fence = None::<(char, usize)>;
    let heads = text.lines().any(|line| {
        let text = line.trim_start();
        let sign = text.chars().next().filter(|sign| matches!(sign, '`' | '~'));
        let behind = sign.map_or(text, |sign| text.trim_start_matches(sign));
        let (sign, signs) = (sign.unwrap_or(' '), text.len() - behind.len());
        match fence {
            None if signs >= 3 => fence = Some((sign, signs)),
            Some((opened, least)) => {
                if sign == opened && signs >= least && behind.trim().is_empty() {
                    fence = None;
                }
                return false;
            }
            None => {}
        }
        let title = line.trim_start_matches('#');
        let level = line.len() - title.len();
        fence.is_none()
            && (1..=6).contains(&level)
            && title.starts_with(' ')
            && anchor_of(title) == anchor
    });
    heads.then_some(()).ok_or("names no heading".to_owned())
}

/// The anchor GitHub gives a heading: its letters in lower case, a hyphen for each space, and no other punctuation than
/// `-` and `_`.
fn anchor_of(title: &str) -> String {
    (title.trim().to_lowercase().chars())
        .filter(|letter| letter.is_alphanumeric() || matches!(letter, ' ' | '-' | '_'))
        .map(|letter| if letter == ' ' { '-' } else { letter })
        .collect()
}

/// What the manifest of the checkout at `root` gets wrong, a line for each fault. The cases a build that lists
/// `memory` alone leaves unserved are read from a run of the scripted provider that lists the same.
fn faults(root: &Path) -> Vec<String> {
    let manifest = manifest(root);
    let mut faults = Vec::new();
    if manifest["contract_version"] != json!(CONTRACT_VERSION.to_string()) {
        faults.push("contract_version is another".to_owned());
    }
    for name in [
        "contract",
        "fixtures",
        "reference_client",
        "conformance_tests",
    ] {
        if let Err(fault) = part(root, &manifest[name]) {
            faults.push(format!("{name} {fault}"));
        }
    }
    if let Err(fault) = install(root, &manifest["install"]) {
        faults.push(format!("install {fault}"));
    }
    match part(root, &manifest["build"]["path"]) {
        Err(fault) => faults.push(format!("build {fault}")),
        Ok(path) if !path.is_file() => faults.push("build is no file".to_owned()),
        Ok(path) => match sha256(&path) {
            Err(fault) => faults.push(format!("build {fault}")),
            Ok(sum) if manifest["build"]["sha256"] != sum => {
                faults.push("build has another SHA-256".to_owned());
            }
            Ok(_) => {}
        },
    }
    for name in ["launcher", "payload_dir"] {
        if let Err(fault) = plain(&manifest["build"][name]) {
            faults.push(format!("build {name} {fault}"));
        }
    }
    if let Ok(fixtures) = part(root, &manifest["fixtures"]) {
        let mut provider = ScriptedProvider::memory_only();
        let report = run_dir(&mut provider, &fixtures, HOST_REVISION).expect("the cases load");
        if manifest["not_served"] != json!(report.not_served) {
            faults.push(format!("not_served is not {}", json!(report.not_served)));
        }
    }
    faults
}

#[test]
fn the_release_manifest_names_what_the_checkout_holds() {
    let root = repository();
    assert_eq!(faults(&root), Vec::<String>::new());
    let own = root.join(PACKAGE);
    let manifest = manifest(&root);
    for (name, path) in [
        ("contract", root.join("docs/portable-contract.md")),
        ("fixtures", own.join("fixtures")),
        ("reference_client", own.join("examples/reference_client.rs")),
        ("conformance_tests", own),
    ] {
        let path = path.canonicalize().map_err(|cause| cause.to_string());
        assert_eq!(part(&root, &manifest[name]), path, "{name}");
    }
    let install = "README.md#the-contract-releases-pinned-build";
    assert_eq!(manifest["install"], install);
    // The cases that the suite runs for the release are those that the manifest names, in the report's own form.
    let (mut provider, fixtures) = (ScriptedProvider::new(), root.join(PACKAGE).join("fixtures"));
    let report = run_release_1(&mut provider, &fixtures, HOST_REVISION);
    let report = report.expect("the release's cases load");
    assert!(report.passed);
    assert_eq!(json!(report.case_set), manifest["case_set"]);
}

/// A copy at `root` of what the manifest names, whose build file holds `build` and has its sum in the manifest.
fn plant(root: &Path, build: &[u8]) {
    let from = repository();
    let mut manifest = manifest(&from);
    manifest["build"]["sha256"] = json!(format!("{:x}", Sha256::digest(build)));
    let own = Path::new(PACKAGE);
    let mut files = vec!["README.md".into(), "docs/portable-contract.md".into()];
    files.extend(["Cargo.toml", "examples/reference_client.rs"].map(|file| own.join(file)));
    let cases = std::fs::read_dir(from.join(own).join("fixtures")).expect("the case files");
    files.extend(cases.map(|case| own.join("fixtures").join(case.expect("a file").file_name())));
    for file in files {
        let copy = root.join(&file);
        std::fs::create_dir_all(copy.parent().expect("a directory")).expect("a directory");
        std::fs::copy(from.join(&file), copy).expect("a file's copy");
    }
    std::fs::create_dir(root.join("release")).expect("a directory");
    std::fs::write(root.join(MANIFEST), manifest.to_string()).expect("the manifest");
    std::fs::write(build_file(root), build).expect("the build file");
}

/// The build file of the planted checkout at `root`.
fn build_file(root: &Path) -> PathBuf {
    root.join(manifest(root)["build"]["path"].as_str().expect("a path"))
}

/// Whether the tests of this file that `named` names pass where they run in `directory`, and what they say.
fn checked(directory: &Path, named: &str, scratch: &Scratch) -> (bool, String) {
    let mut run = Command::new(std::env::current_exe().expect("this program"));
    run.arg(named).current_dir(directory);
    let ran = run.env("TMPDIR", &scratch.0).output();
    let ran = ran.expect("the check runs");
    let said = [ran.stdout, ran.stderr].concat();
    let said = String::from_utf8_lossy(&said).into_owned();
    (ran.status.success(), said)
}

/// The check judges the checkout that it is run in and names it, sound or not, also inside another checkout, and fails
/// outside of each. Rejects a root fixed at the build, as it was, which says `ok` of the copy whose build file has another
/// sum; one that falls back to it in no checkout; the outermost checkout; and an answer that names none.
#[test]
fn the_check_reads_the_checkout_that_it_is_run_in_and_names_it() {
    let check = "the_release_manifest_names_what_the_checkout_holds";
    let scratch = Scratch::new("run");
    let (outer, root) = (&scratch.0, scratch.0.join("inner"));
    for root in [outer, &root] {
        plant(root, b"MFRGG");
    }
    let named = format!("reads the checkout {}\n", root.display());
    let (passed, said) = checked(&root.join(PACKAGE), check, &scratch);
    assert!(passed && said.contains(&named), "{said}");
    std::fs::write(build_file(&root), b"MFRGH").expect("a changed byte");
    let (passed, said) = checked(&root.join(PACKAGE), check, &scratch);
    let fault = "build has another SHA-256";
    assert!(
        !passed && said.contains(fault) && said.contains(&named),
        "{said}"
    );
    let nowhere = outer.ancestors().last().expect("the root directory");
    let (passed, said) = checked(nowhere, check, &scratch);
    assert!(!passed && said.contains("stands in no checkout"), "{said}");
}

/// Each planted fault of a manifest over a small checkout is named, and the checkout without one has none.
#[test]
fn a_manifest_with_one_fault_fails_the_check() {
    let scratch = Scratch::new("manifest");
    let outside = scratch.0.join("outside");
    std::fs::write(&outside, b"a file outside").expect("a file outside");
    let root = scratch.0.join("checkout");
    for directory in ["release", "fixtures", "empty/below", "linked"] {
        std::fs::create_dir_all(root.join(directory)).expect("a directory");
    }
    let cases = repository().join(PACKAGE).join("fixtures");
    for case in std::fs::read_dir(cases).expect("the case files") {
        let case = case.expect("a case file");
        let copy = root.join("fixtures").join(case.file_name());
        std::fs::copy(case.path(), copy).expect("a case file's copy");
    }
    std::fs::write(root.join("build.b32"), b"MFRGG").expect("a build file");
    let guide = "# A guide\n\n```bash\n# a comment\n```\n\n````\n```\n# A long fence\n````\n\n~~~\n# A tilde fence\n~~~\n\n```\n~~~\n# A mixed fence\n```\n\n## The build's start\n";
    std::fs::write(root.join("guide.md"), guide).expect("the install text");
    // `printf MFRGG | sha256sum`
    let pin = "d6ec0367e3b311a901d60c8fb99c3ce7397ba348eb1fff51e88db0f5ee9910e9";
    #[cfg(unix)]
    for link in ["link", "linked/file"] {
        std::os::unix::fs::symlink(&outside, root.join(link)).expect("a link that leaves");
    }
    let sound = json!({
        "contract_version": "1",
        "contract": "build.b32",
        "fixtures": "fixtures",
        "reference_client": "build.b32",
        "conformance_tests": "fixtures",
        "install": "guide.md#the-builds-start",
        "not_served": manifest(&repository())["not_served"],
        "build": {"path": "build.b32", "sha256": pin, "launcher": "build/launcher", "payload_dir": "build"},
    });
    let with = |pointer: &str, value: Value| {
        let mut planted = sound.clone();
        *planted.pointer_mut(pointer).expect("a member") = value;
        std::fs::write(root.join(MANIFEST), planted.to_string()).expect("the manifest");
        faults(&root)
    };
    assert_eq!(with("/contract_version", json!("1")), Vec::<String>::new());

    let absolute = outside.to_str().expect("a UTF-8 path");
    let own = root.join("build.b32");
    let own = own.to_str().expect("a UTF-8 path");
    let mut one_less = sound["not_served"].clone();
    let dropped = one_less.as_array_mut().expect("a list").pop();
    let mut one_more = sound["not_served"].clone();
    (one_more.as_array_mut().expect("a list")).push(dropped.expect("a case that is not served"));
    // Two lists of the report's own length: one names another case, one another capability for the same case.
    let mut another_case = sound["not_served"].clone();
    another_case[0]["case"] = json!("a case the set does not hold");
    let mut another_capability = sound["not_served"].clone();
    another_capability[0]["capability"]["source"] = json!("memory");
    for (pointer, value, fault) in [
        (
            "/contract_version",
            json!(""),
            "contract_version is another",
        ),
        (
            "/contract_version",
            json!("2"),
            "contract_version is another",
        ),
        ("/contract", json!(""), "contract names no path"),
        ("/contract", json!("../outside"), "contract leaves its root"),
        ("/contract", json!(absolute), "contract leaves its root"),
        #[cfg(unix)]
        (
            "/reference_client",
            json!("link"),
            "reference_client leaves its root",
        ),
        #[cfg(unix)]
        (
            "/conformance_tests",
            json!("linked"),
            "conformance_tests holds no file",
        ),
        (
            "/conformance_tests",
            json!("empty"),
            "conformance_tests holds no file",
        ),
        ("/fixtures", json!("missing"), "fixtures gives NotFound"),
        ("/install", json!("guide.md"), "install names no anchor"),
        (
            "/install",
            json!("guide.md#the-start"),
            "install names no heading",
        ),
        (
            "/install",
            json!("guide.md#a-comment"),
            "install names no heading",
        ),
        (
            "/install",
            json!("guide.md#a-long-fence"),
            "install names no heading",
        ),
        (
            "/install",
            json!("guide.md#a-tilde-fence"),
            "install names no heading",
        ),
        (
            "/install",
            json!("guide.md#a-mixed-fence"),
            "install names no heading",
        ),
        (
            "/install",
            json!("missing.md#the-builds-start"),
            "install gives NotFound",
        ),
        (
            "/install",
            json!("../outside#the-builds-start"),
            "install leaves its root",
        ),
        ("/build/path", json!("../outside"), "build leaves its root"),
        ("/build/path", json!(own), "build leaves its root"),
        ("/build/path", json!("fixtures"), "build is no file"),
        ("/build/sha256", json!(""), "build has another SHA-256"),
        (
            "/build/launcher",
            json!(null),
            "build launcher names no path",
        ),
        (
            "/build/launcher",
            json!("../launcher"),
            "build launcher leaves its root",
        ),
        (
            "/build/payload_dir",
            json!(""),
            "build payload_dir names no path",
        ),
        ("/not_served", one_less, "not_served is not"),
        ("/not_served", one_more, "not_served is not"),
        ("/not_served", another_case, "not_served is not"),
        ("/not_served", another_capability, "not_served is not"),
    ] {
        let named = with(pointer, value.clone());
        assert!(
            matches!(named.as_slice(), [named] if named.starts_with(fault)),
            "{pointer} {value}: {named:?}"
        );
    }
    let mut without = sound.clone();
    without
        .as_object_mut()
        .expect("a manifest")
        .remove("install");
    std::fs::write(root.join(MANIFEST), without.to_string()).expect("the manifest");
    assert_eq!(faults(&root), ["install names no path"]);
    std::fs::write(root.join("build.b32"), b"MFRGH").expect("a changed byte");
    assert_eq!(
        with("/contract_version", json!("1")),
        ["build has another SHA-256"]
    );
}

/// C3 on the pinned build itself: the real-build provider decodes and unpacks it, and the suite passes against it,
/// with the cases the manifest lists, and no other, not served.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn the_pinned_build_passes_the_suite_but_the_cases_the_manifest_lists() {
    use portable_conformance::BuildProvider;
    let root = repository();
    let manifest = manifest(&root);
    let fixtures = part(&root, &manifest["fixtures"]).expect("the case files");
    let data = Scratch::new("data");
    let mut provider = BuildProvider::from_release(&root, &data.0).expect("the pinned build");
    let report = run_dir(&mut provider, &fixtures, HOST_REVISION).expect("the cases load");
    provider.stop().expect("the daemon stops");
    let failed: Vec<_> = (report.cases.iter())
        .filter(|case| matches!(case.result, portable_conformance::CaseResult::Fail { .. }))
        .collect();
    assert!(
        report.passed,
        "{failed:#?} {:?}",
        report.listed_but_not_served
    );
    assert_eq!(json!(report.not_served), manifest["not_served"]);
    assert_eq!(report.build, manifest["build"]["sha256"]);
    assert_eq!(report.program.as_deref(), Some(PROGRAM));
    assert_eq!(json!(report.program), manifest["build"]["program_sha256"]);
}

/// Where no `stop` of the run ends the daemon, each test of the pinned build leaves its data root, which the answer
/// names. The planted build's launcher fails each command, so a start can have left a daemon and no stop ends it.
/// Rejects a drop that removes the data root under that daemon, as it was, and one that knows one of the two places.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_data_root_whose_daemon_did_not_stop_stays_and_is_named() {
    let scratch = Scratch::new("stop");
    let pack = "mkdir -p build/payload/bin && cd build && echo {} > payload-manifest.json && cd payload/bin && \
                printf '#!/bin/sh\nexit 1\n' > eidnara-host && chmod 700 eidnara-host && cd ../../.. && \
                tar -cJ build | base32";
    let mut packed = Command::new("sh");
    let packed = packed.args(["-c", pack]).current_dir(&scratch.0).output();
    let root = scratch.0.join("checkout");
    plant(&root, &packed.expect("a build file").stdout);
    let (passed, said) = checked(&root.join(PACKAGE), "the_pinned_build_", &scratch);
    let named = said.split("the daemon under ").skip(1);
    let named = named.map(|root| root.split(" may still run").next().unwrap_or_default());
    let stand: Vec<bool> = named.map(|root| Path::new(root).is_dir()).collect();
    assert!(!passed && stand == [true; 2], "{stand:?} {said}");
}

/// The members of the manifest's `build` that differ from the build itself, a line for each with its right value:
/// `versions` is the list that the build answered and `program` the digest of its program.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn build_faults(build: &Value, versions: &[u32], program: &str) -> Vec<String> {
    [
        ("contract_versions", json!(versions)),
        ("program_sha256", json!(program)),
    ]
    .into_iter()
    .filter(|(name, right)| build[*name] != *right)
    .map(|(name, right)| format!("build {name} is not {right}"))
    .collect()
}

/// CF2 on what the contract says of the pinned build: the build binds as many gateways as the document counts
/// connections and no more, and refuses the data root whose parent its group may write. The provider is made ahead of
/// that mode, which it refuses itself where the group is not the user's private one. The manifest's `build` holds the
/// list of versions that the build answers to an offer of none of them, and the digest of the unpacked program.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn the_pinned_build_binds_and_refuses_as_the_contract_says() {
    use std::os::unix::fs::PermissionsExt;

    use portable_conformance::{BuildProvider, Provider, Sent};
    use portable_contract::{BindBody, BindRequest, Refusal};

    const NUMBERS: [&str; 17] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen",
    ];
    const COUNTED: &str = " connections for all of the daemon's clients together";
    const EXCEPTION: &str = "The group's write bit alone is no reason to refuse";
    // Words of three items on a later build. Each stands once and under that build's heading, so neither section on
    // the pinned build holds these words beside the tag's.
    const LATER: [&str; 3] = [EXCEPTION, "waits for one that is given back", "62 seconds"];

    let root = repository();
    let manifest = manifest(&root);
    let contract = part(&root, &manifest["contract"]).expect("the contract");
    let contract = std::fs::read_to_string(contract).expect("the contract is text");
    // On one line, so that no phrase hides behind a line's end.
    let line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    for phrase in [COUNTED].into_iter().chain(LATER) {
        assert_eq!(line(&contract).matches(phrase).count(), 1, "{phrase:?}");
    }
    let section = |heading: &str| {
        let (_, text) = (contract.split_once(&format!("\n## {heading}\n")))
            .unwrap_or_else(|| panic!("the contract has no section {heading:?}"));
        line(text.split("\n## ").next().unwrap_or_default())
    };
    let served = section("What a build of release 1 serves");
    let (ahead, _) = served.split_once(COUNTED).expect("the count's sentence");
    // Everything behind the item's marker, so that no longer number ends in the word.
    let word = ahead.rsplit(" - ").next();
    let bound = NUMBERS.iter().position(|number| Some(*number) == word);
    let bound = bound.unwrap_or_else(|| panic!("{word:?} is no number"));

    // Short names: the data root holds at most 84 bytes.
    let scratch = Scratch::new("b");
    let parent = scratch.0.join("p");
    let data = parent.join("d");
    std::fs::create_dir_all(&data).expect("the data root");
    let mode = |path: &Path, mode| {
        let mode = std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(path, mode).expect("a directory's mode");
    };
    mode(&data, 0o700);
    mode(&parent, 0o755);
    let mut provider = BuildProvider::from_release(&root, &data).expect("the pinned build");
    assert_eq!(provider.build_identity(), manifest["build"]["sha256"]);

    mode(&parent, 0o775);
    let refused = provider.open(None).err();
    // Ahead of the assertions, so that the provider's drop can stop what it started.
    mode(&parent, 0o755);
    provider.open(None).expect("the daemon starts");

    let mut bind = |count: usize, versions: Vec<u32>| {
        let request = BindRequest {
            request_id: format!("b{count}"),
            versions,
            workspace: format!("unmapped-{count}"),
            principal: "p".into(),
            host_session: "s".into(),
            sources: vec!["memory".into()],
            operations: vec!["find".into(), "read".into()],
            directory: None,
            existing_project: false,
        };
        let extra = serde_json::Map::new();
        let sent = Sent { request, extra };
        let answer = provider.bind(&format!("g{count}"), &sent);
        let answer = answer.expect("an answer to the Bind");
        assert_eq!(answer.request_id, Some(sent.request.request_id));
        answer.body
    };
    // Ahead of the other checks of this build, so that whoever pins another one reads both values here. The refusal of
    // an offer that no build serves lists every version of this one, where a bound offer shows the highest alone, and it
    // takes no connection of the daemon from the count below.
    let unserved = bind(0, vec![99]);
    let BindBody::Refused {
        refusal: Refusal::UnsupportedVersion,
        versions: Some(versions),
    } = unserved
    else {
        panic!("an offer of version 99 alone: {unserved:?}");
    };
    let build = &manifest["build"];
    let launcher = plain(&build["launcher"]).expect("the launcher's path");
    let program = data.join("portable-conformance/build").join(launcher);
    let program = sha256(&program).expect("the unpacked program");
    assert_eq!(
        build_faults(build, &versions, &program),
        Vec::<String>::new()
    );
    // Each row stands on a made-up build, so that it holds behind another pinned build too.
    for (versions, member, planted, right) in [
        (&[1][..], "contract_versions", json!([1, 2]), "[1]"),
        (&[1], "contract_versions", json!([2]), "[1]"),
        (&[1], "contract_versions", json!([]), "[1]"),
        (&[1, 2], "contract_versions", json!([1]), "[1,2]"),
        (&[1, 2], "contract_versions", json!([2]), "[1,2]"),
        (&[1], "program_sha256", json!("another"), "\"a digest\""),
    ] {
        let mut build = json!({"contract_versions": versions, "program_sha256": "a digest"});
        build[member] = planted;
        assert_eq!(
            build_faults(&build, versions, "a digest"),
            [format!("build {member} is not {right}")]
        );
    }
    // Both faults of a build that holds neither member stand in one answer.
    let both = [
        "build contract_versions is not [1]",
        "build program_sha256 is not \"a digest\"",
    ];
    assert_eq!(build_faults(&json!({}), &[1], "a digest"), both);
    let refused = refused.expect("no daemon under that parent").to_string();
    let insecure = r#", "unavailable", "data_dir_insecure""#;
    assert!(refused.ends_with(insecure), "{refused}");

    for count in 1..=bound {
        let body = bind(count, vec![CONTRACT_VERSION]);
        assert!(
            matches!(body, BindBody::Bound { .. }),
            "gateway {count} of the {bound} that the contract states: {body:?}"
        );
    }
    let busy = BindBody::Refused {
        refusal: Refusal::DaemonBusy,
        versions: None,
    };
    assert_eq!(
        bind(bound + 1, vec![CONTRACT_VERSION]),
        busy,
        "a gateway past the {bound} that the contract states"
    );
    for count in 0..=bound + 1 {
        let closed = provider.close(&format!("g{count}"));
        closed.expect("the gateway closes");
    }
    // The pinned build can hold a closed connection's place a moment longer, and refuses a stop meanwhile.
    let stopped = provider.stop().or_else(|_| provider.stop());
    stopped.expect("the daemon stops");

    // What follows holds the text alone and runs nothing.
    assert!(served.contains("Two cases wait longer, up to 30 seconds:"));
    // A host that stops its daemon by command keeps one of the connections free.
    let gateways = NUMBERS[bound - 1];
    assert!(served.contains(&format!("binds at most {gateways} gateways at a time")));
    // Once, so that no second number of gateways stands behind the tag's.
    let stated = served.matches(" gateways at a time").count();
    assert_eq!(stated, 1, "numbers of gateways in the section");
    let deployment = section("Deployment");
    let free = "keeps one connection free where it stops the daemon by command, and two where it restarts it by command";
    assert!(deployment.contains(free));
    assert!(deployment.contains("is either not writable by group or other, or sticky"));
    assert!(
        !deployment.contains(EXCEPTION),
        "the pinned build knows no private group"
    );
    let later = section("What the default branch's build serves");
    for phrase in LATER {
        assert!(
            later.contains(phrase),
            "{phrase:?} under the later build's heading"
        );
    }
}

/// `from_release` starts no build file but the pinned one. The planted file is no archive, so a provider that unpacked
/// it ahead of the check would name the unpacking. With no manifest at all the error says what `repository` is to be,
/// and no other error does, that of a manifest that stands and is no JSON among them: one that names the missing file
/// alone leaves a reader with nothing to pass. A manifest of 1 MiB to the byte is read to its end, and one byte more is
/// refused.
#[cfg(target_os = "linux")]
#[test]
fn a_release_whose_build_file_has_another_sum_gives_no_provider() {
    let scratch = Scratch::new("provider");
    let root = scratch.0.join("checkout");
    std::fs::create_dir_all(root.join("release")).expect("the checkout");
    let outside = scratch.0.join("outside");
    for file in [&root.join("build.b32"), &outside] {
        std::fs::write(file, b"changed").expect("a build file");
    }
    std::os::unix::fs::symlink(&outside, root.join("link")).expect("a link that leaves");
    let said = || {
        let made = portable_conformance::BuildProvider::from_release(&root, &scratch.0);
        made.err().expect("no provider").to_string()
    };
    let way_on = "pass the root of a checkout of the release's tag as `repository`";
    let missing = said();
    assert!(
        missing.contains(MANIFEST) && missing.ends_with(way_on),
        "{missing}"
    );
    let nowhere = portable_conformance::BuildProvider::from_release(&outside, &scratch.0);
    let nowhere = nowhere.err().expect("no provider").to_string();
    assert!(nowhere.ends_with(way_on), "{nowhere}");
    let long = || std::fs::write(root.join(MANIFEST), vec![b' '; (1 << 20) + 1]);
    // At the bound itself the manifest is read to its end, where a JSON reader finds no value.
    let full = || std::fs::write(root.join(MANIFEST), vec![b' '; 1 << 20]);
    let fifo = || {
        let mut made = std::process::Command::new("mkfifo");
        made.arg(root.join(MANIFEST)).status().map(drop)
    };
    for (plant, fault) in [
        (
            &fifo as &dyn Fn() -> std::io::Result<()>,
            "it is not a regular file",
        ),
        (&long, "it is over 1 MiB"),
        (&full, "at line 1 column 1048576"),
    ] {
        plant().expect("a file in the manifest's place");
        let unread = said();
        assert!(
            unread.contains(MANIFEST) && unread.ends_with(fault) && !unread.contains(way_on),
            "{unread}"
        );
        std::fs::remove_file(root.join(MANIFEST)).expect("the file goes");
    }
    let sum = sha256(&outside).expect("a digest");
    let absolute = outside.to_str().expect("a UTF-8 path");
    for (path, sum, fault) in [
        ("build.b32", "0".repeat(64), "not its pin"),
        ("build.b32", String::new(), "not its pin"),
        ("../outside", sum.clone(), "leaves the repository"),
        (absolute, sum.clone(), "leaves the repository"),
        ("link", sum, "leaves the repository"),
        ("missing", String::new(), "the build file missing"),
    ] {
        let build = json!({"path": path, "sha256": sum, "launcher": "l", "payload_dir": "p"});
        std::fs::write(root.join(MANIFEST), json!({"build": build}).to_string())
            .expect("the manifest");
        let said = said();
        assert!(
            said.contains(fault) && !said.contains(way_on),
            "{path}: {said}"
        );
    }
}
