//! What a run of version 2's cases reports on this build, whose gateway lists none of `capture`, `select`, `summarize` and
//! `edit`, over the gateway library and over the real build alike.

use std::path::Path;

use portable_conformance::{
    CaseReport, CaseResult, Needed, NotServed, Provider, Statement, fixtures_version_2_dir,
    load_cases, run,
};
use portable_contract::Operation;

/// The case files of the operations that this build lists for no binding, each with the operation it names, in the order of
/// their paths. Each file that sends a `write` passes.
const UNSERVED: [(&str, Operation); 15] = [
    ("capture-alone", Operation::Capture),
    ("capture-answered", Operation::Capture),
    ("capture-by-no-author", Operation::Capture),
    ("capture-by-tool-and-assistant", Operation::Capture),
    ("capture-by-user", Operation::Capture),
    ("capture-offer-twice", Operation::Capture),
    ("capture-result-twice", Operation::Capture),
    ("capture-without-infer", Operation::Capture),
    ("capture-work-of-another-binding", Operation::Capture),
    ("edit-alone", Operation::Edit),
    ("select-alone", Operation::Select),
    ("select-and-edit-without-infer", Operation::Select),
    ("summarize-alone", Operation::Summarize),
    ("summarize-without-infer", Operation::Summarize),
    ("words-on-version-1", Operation::Capture),
];

/// Runs version 2's cases and holds the whole report: each case once, in order, passes but those of [`UNSERVED`],
/// and the report lists exactly those as not served, each for want of its operation on `memory`. The names are pinned
/// here, so a case file that names another word fails it.
pub fn passes_but_for_the_operations_it_does_not_list(
    provider: &mut dyn Provider,
    host_revision: &str,
) {
    let dir = fixtures_version_2_dir();
    let cases = load_cases(&dir).expect("the cases load");
    assert_eq!(cases.len(), 71);
    let unserved = UNSERVED.map(|(file, operation)| {
        let text = std::fs::read_to_string(dir.join(format!("{file}.json"))).expect("a case file");
        let case: serde_json::Value = serde_json::from_str(&text).expect("a case");
        let source = "memory".to_owned();
        let capability = Needed { source, operation };
        let case = case["name"].as_str().expect("a case name").to_owned();
        NotServed { case, capability }
    });
    let report = run(provider, &cases, host_revision);
    let expected: Vec<CaseReport> = cases
        .into_iter()
        .map(|case| {
            let named = unserved.iter().find(|listed| listed.case == case.name);
            let result = named.map_or(CaseResult::Pass, |listed| {
                let capability = listed.capability.clone();
                CaseResult::NotServed { capability }
            });
            let name = case.name;
            CaseReport { name, result }
        })
        .collect();
    assert_eq!(report.cases, expected);
    assert_eq!(report.not_served, unserved);
    assert!(report.passed);
    assert_eq!(Vec::from_iter(report.bound_versions), [1, 2]);
}

/// A provider makes each stated directory that resolves, mapped or not, with a `.git` entry but where the statement says it
/// has none, and it refuses such a one where a directory above it holds an entry. One case that this build serves states
/// such a directory, `write-acceptance-without-a-repository`, and none holds the refusal.
pub fn makes_a_repository_entry_but_where_none_is_stated(provider: &mut dyn Provider) {
    let root = provider.open(None).expect("a store opens").root;
    let real = Path::new(&root).canonicalize().expect("the root resolves");
    // The nearest entry names the project.
    let nearest = |of: &Path| {
        let mut at = of.ancestors();
        at.find(|at| at.join(".git").exists())
            .map(Path::to_path_buf)
    };
    let around = nearest(&real);
    assert_eq!(around, None, "set TMPDIR outside every checkout");
    let mut stated = |name: &str, existing_project, resolves, has_repository| {
        provider.seed(&Statement::Workspace {
            workspace: name.to_owned(),
            directory: Some(format!("{root}/{name}")),
            existing_project,
            resolves,
            has_repository,
        })
    };
    for (name, existing_project, resolves, has_repository) in [
        ("mapped", true, true, true),
        ("plain", false, true, true),
        ("mapped-bare", true, true, false),
        ("plain-bare", false, true, false),
        ("absent", true, false, true),
    ] {
        let made = real.join(name);
        let seeded = stated(name, existing_project, resolves, has_repository);
        assert_eq!(seeded, Ok(None), "{name}");
        let stands = (made.is_dir(), made.symlink_metadata().is_ok());
        assert_eq!(stands, (resolves, resolves), "{name}");
        let own = (resolves && has_repository).then(|| made.clone());
        assert_eq!(nearest(&made), own, "{name}");
    }
    std::fs::create_dir(real.join(".git")).expect("an entry above the next two");
    let refused = stated("bare-in-a-checkout", true, true, false).expect_err("an entry above");
    assert!(refused.0.contains("holds a .git entry"), "{refused}");
    assert_eq!(stated("in-a-checkout", true, true, true), Ok(None));
}
