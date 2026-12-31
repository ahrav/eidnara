//! The ends that the tree declares for its durable rows, and the publishers and ends of the Kernel's six source classes,
//! held to the binary that ships. `memory_store::DurableWriteFamily::rows` names each end by its function, and its own
//! test follows none of those names; the table below does the same for the source classes, which that declaration leaves
//! out. Here each name is looked up in the symbol table of `eidnara-host`: the linker keeps a function only where the
//! binary's entry reaches it, so a function that the tests alone call is absent from it.
//!
//! A name that is linked can still stand behind a branch that no run takes. The test binary's `eidnara-host` is built
//! with the feature `test-support`, which the shipped one lacks.

#![cfg(target_os = "linux")]

use std::collections::BTreeSet;
use std::process::Command;

use kernel::source_identity::OccurrenceClass;
use memory_store::{DurableWriteFamily, FamilyRows, RowEnd};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The paths of the functions that the binary defines, as `nm` demangles them and with the angle brackets taken out, so
/// that a method reads `crate::module::Type::method` under either mangling.
fn linked() -> BTreeSet<String> {
    let listed = Command::new("nm")
        .args(["--defined-only", "-C", BIN])
        .output()
        .expect("nm runs");
    assert!(listed.status.success(), "nm reads {BIN}");
    let symbols: BTreeSet<String> = String::from_utf8_lossy(&listed.stdout)
        .lines()
        .filter_map(|line| {
            let mut fields = line.splitn(3, ' ');
            let (_, kind, name) = (fields.next()?, fields.next()?, fields.next()?);
            matches!(kind, "t" | "T").then(|| name.replace(['<', '>'], ""))
        })
        .collect();
    assert!(
        symbols.contains("daemon::harness_sources::publish_screened"),
        "nm demangles the binary's names"
    );
    symbols
}

/// Whether `symbol` is `path` itself, an instance of it, or an item inside it.
fn is_of(symbol: &str, path: &str) -> bool {
    symbol
        .strip_prefix(path)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
}

/// Whether the binary holds the function at `path`, a full path from its crate.
fn holds(linked: &BTreeSet<String>, path: &str) -> bool {
    linked
        .range(path.to_owned()..)
        .take_while(|symbol| symbol.starts_with(path))
        .any(|symbol| is_of(symbol, path))
}

/// Whether the binary holds a function of the Memory Store or the Kernel whose own name is `name`.
fn holds_named(linked: &BTreeSet<String>, name: &str) -> bool {
    let ends_in = format!("::{name}");
    linked.iter().any(|symbol| {
        (symbol.starts_with("memory_store::") || symbol.starts_with("kernel::"))
            && symbol.match_indices(&ends_in).any(|(at, _)| {
                let rest = &symbol[at + ends_in.len()..];
                rest.is_empty() || rest.starts_with("::")
            })
    })
}

/// The ends of every family's rows that name a function: those that the declaration says the product runs, and those
/// that it says nothing but a test calls.
fn declared_ends() -> (BTreeSet<&'static str>, BTreeSet<&'static str>) {
    let (mut run, mut uncalled) = (BTreeSet::new(), BTreeSet::new());
    for family in DurableWriteFamily::ALL {
        for rows in family.rows() {
            let ends = match *rows {
                FamilyRows::All(_, _, ends) | FamilyRows::Kernel(_, _, ends) => ends,
                FamilyRows::Kind(_, _, _, ends) | FamilyRows::KernelKind(_, _, _, ends) => ends,
            };
            for end in ends {
                match *end {
                    RowEnd::Clock(name, _)
                    | RowEnd::Call(name)
                    | RowEnd::Delivered(name)
                    | RowEnd::Displaced(name) => run.insert(name),
                    RowEnd::Uncalled(name) => uncalled.insert(name),
                    RowEnd::WithOwner | RowEnd::StoreRemoval(_) => false,
                };
            }
        }
    }
    (run, uncalled)
}

/// A wire call has a dot in its name and no function of that name.
fn is_function(name: &str) -> bool {
    !name.contains('.')
}

/// It fails a declared end whose function the binary does not hold, as a sweep that only a test still calls, and an
/// end declared as uncalled that the binary holds. A name that stands under both is called for other rows, and the
/// symbol table cannot tell for which.
#[test]
fn every_end_that_a_family_declares_is_in_the_binary_or_declared_uncalled() {
    let linked = linked();
    let (run, uncalled) = declared_ends();
    let missing: Vec<_> = run
        .iter()
        .filter(|name| is_function(name) && !holds_named(&linked, name))
        .collect();
    assert!(
        missing.is_empty(),
        "no function of the binary is named {missing:?}"
    );
    let called: Vec<_> = uncalled
        .difference(&run)
        .filter(|name| holds_named(&linked, name))
        .collect();
    assert!(
        called.is_empty(),
        "the binary holds {called:?}, declared as uncalled"
    );
}

/// A function that publishes a descriptor of a source class or ends one, by its path.
#[derive(Debug, Clone, Copy)]
enum Reach {
    /// The daemon runs it.
    Shipped(&'static str),
    /// Nothing but a test calls it.
    TestsAlone(&'static str),
}
use Reach::{Shipped, TestsAlone};

const SESSION_DELETE: Reach = Shipped("daemon::source_capture::retire_session_pages");
const THIRTY_DAYS: Reach = Shipped("kernel::open::KernelStore::expire_harness_captures");
const ERASE: Reach = Shipped("daemon::kernel_routes::erase::retire_claims");
const CAPTURE: Reach = Shipped("daemon::harness_sources::publish_screened");
const CLAIMS: Reach = Shipped("daemon::claim_sources::ClaimMaterializer::publish_units");
const CLAIM_ENDS: &[Reach] = &[
    Shipped("daemon::claim_sources::ClaimMaterializer::retire"),
    ERASE,
];

/// What publishes a descriptor of `class` and what ends one. A newer revision of a lineage ends its predecessor in the
/// commit that publishes it, for every class, and is not named again.
const fn source_class(class: OccurrenceClass) -> (&'static [Reach], &'static [Reach]) {
    match class {
        OccurrenceClass::Messages => (
            &[CAPTURE],
            &[
                SESSION_DELETE,
                THIRTY_DAYS,
                Shipped("daemon::memory_reviewer::lifecycle::end_uncited_captures"),
                ERASE,
            ],
        ),
        OccurrenceClass::RawToolSpans => (
            &[CAPTURE],
            &[
                Shipped("daemon::harness_sources::plan_reruns"),
                SESSION_DELETE,
                THIRTY_DAYS,
            ],
        ),
        OccurrenceClass::RepositoryDocuments => (
            &[Shipped("daemon::source_capture::CaptureJob::plan_document")],
            &[
                Shipped("daemon::source_capture::CaptureJob::retire_document"),
                Shipped("daemon::source_capture::CaptureJob::retire_unlisted"),
                Shipped("daemon::source_capture::stale_documents"),
            ],
        ),
        OccurrenceClass::CanonicalClaims | OccurrenceClass::PromotedMemory => {
            (&[CLAIMS], CLAIM_ENDS)
        }
        OccurrenceClass::GitCommits => (
            &[TestsAlone("daemon::git_sources::read_selection")],
            &[TestsAlone(
                "daemon::git_reconcile::GitReconciler::run_episode",
            )],
        ),
    }
}

/// It fails a class whose publisher or end the binary does not hold while the table calls it shipped, and one that the
/// binary holds while the table says that tests alone call it: a class that the daemon begins to publish with no end
/// that it runs, or an end that loses its last caller, does not pass.
#[test]
fn every_source_class_names_a_publisher_and_an_end_as_the_binary_holds_them() {
    let linked = linked();
    for class in OccurrenceClass::ALL {
        let (publishers, ends) = source_class(class);
        assert!(!publishers.is_empty() && !ends.is_empty(), "{class:?}");
        for reach in publishers.iter().chain(ends) {
            match *reach {
                Shipped(path) => assert!(
                    holds(&linked, path),
                    "{class:?}: the binary does not hold {path}"
                ),
                TestsAlone(path) => {
                    assert!(!holds(&linked, path), "{class:?}: the binary holds {path}")
                }
            }
        }
        let is_published = publishers.iter().any(|reach| matches!(reach, Shipped(_)));
        let is_ended = ends.iter().any(|reach| matches!(reach, Shipped(_)));
        assert!(
            !is_published || is_ended,
            "{class:?} is published and nothing that ships ends it"
        );
    }
}

/// What the daemon writes for a reader that it does not ship, as writer and reader. The pair fails when either side
/// changes, so the change that gives a reader its first caller reads the writer's row again.
const WRITTEN_FOR_A_READER_NOT_SHIPPED: &[(&str, &str)] = &[
    // The `reachable_from` anchor of a captured memory, and the engine that holds a memory to its anchor.
    (
        "daemon::memory_capture::cite::anchor_spec",
        "kernel::applicability::engine::ApplicabilityEngine::evaluate",
    ),
    // The alignment projection, which a commit that changes a decision rebuilds, and its read.
    (
        "kernel::slice::alignment::rebuild_alignment_tx",
        "kernel::open::KernelStore::alignment_as_of",
    ),
];

/// It fails a pair whose writer the binary no longer holds, which is then a row to take out, and one whose reader it
/// holds, which is then no such pair.
#[test]
fn what_the_daemon_writes_for_a_reader_that_it_does_not_ship_is_named() {
    let linked = linked();
    for (writer, reader) in WRITTEN_FOR_A_READER_NOT_SHIPPED {
        assert!(holds(&linked, writer), "the binary does not hold {writer}");
        assert!(!holds(&linked, reader), "the binary holds {reader}");
    }
}
