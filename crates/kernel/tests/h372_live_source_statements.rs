//! Outside seat h372 (explore, fields), for the source's statement O3.1: the kernel's three statements of its live
//! source occurrences held against the ledger of `source_fixture`, which is built from the writes and never from the
//! store. Generated histories over the five classes of the fixture: new descriptors, corrections, retirements, a
//! second descriptor over evidence that another one cites, and the deletion and the purge of an artifact. Run with
//! `--nocapture`: the test prints its counts.

#![cfg(feature = "test-support")]

mod source_fixture;

use std::collections::BTreeSet;

use kernel::ArtifactDeletionKind;
use kernel::source_identity::{Occurrence, Span, encode_preserving_span};
use source_fixture::{CLASSES, Fixture, LedgerEntry, identity, intent, representation};

/// The identifier the kernel's encoder gives a ledger entry, computed without the store.
fn occurrence_id(entry: &LedgerEntry) -> String {
    let identity = identity(&entry.class, &entry.key);
    let identity: Vec<(&str, &str)> = identity
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    let revision = entry.revision.to_string();
    encode_preserving_span(&Occurrence {
        class: &entry.class,
        identity: &identity,
        revision: &revision,
        representation: representation(&entry.class),
        span: entry.span.map(|(start, end)| Span { start, end }),
    })
    .unwrap()
    .occurrence_id
}

/// Whether the ledger holds `entry` live at `commit`: created by then, not invalidated by then, its evidence standing.
fn live_at(entry: &LedgerEntry, commit: i64) -> bool {
    entry.created <= commit
        && entry.invalidated.is_none_or(|at| at > commit)
        && entry.evidence_invalidated.is_none_or(|at| at > commit)
}

type Set = BTreeSet<(String, String)>;

fn ledger_live(fixture: &Fixture, commit: i64) -> Set {
    fixture
        .ledger
        .values()
        .filter(|entry| live_at(entry, commit))
        .map(|entry| (entry.class.clone(), occurrence_id(entry)))
        .collect()
}

fn set(pairs: Vec<(String, String)>) -> Set {
    let count = pairs.len();
    let set: Set = pairs.into_iter().collect();
    assert_eq!(set.len(), count, "a statement names an occurrence twice");
    set
}

/// A small generator, so a history is named by its seed.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % bound as u64) as usize
    }
}

/// Twenty histories of forty operations. Every window of one to three operations is held against the ledger: the whole
/// live set at its end, and its changes as the kernel reads them from its commit history and from the export's row
/// source. The first two agree with the ledger at every window. The third agrees wherever the window holds no deletion
/// or purge of an artifact, which the row source has no row for.
#[test]
fn the_whole_set_and_the_changes_by_history_are_the_ledgers_at_every_window() {
    let (mut windows, mut whole, mut history, mut source) = (0, 0, 0, 0);
    let (mut with_deletion, mut source_with_deletion) = (0, 0);
    let (mut published, mut corrected, mut retired, mut shared, mut deleted, mut purged) =
        (0, 0, 0, 0, 0, 0);
    for seed in 1..=20u64 {
        let mut fixture = Fixture::open();
        let mut rng = Lcg(seed);
        let mut commits = vec![fixture.store.tip().unwrap()];
        // The commits at which an artifact was deleted or purged.
        let mut deletions = Vec::new();
        let mut minted = 0;
        for step in 0..40i64 {
            let tip = *commits.last().unwrap();
            let live: Vec<LedgerEntry> = fixture
                .ledger
                .values()
                .filter(|entry| live_at(entry, tip))
                .cloned()
                .collect();
            let pick = |rng: &mut Lcg, among: &[LedgerEntry]| among[rng.next(among.len())].clone();
            // A commit of a git object has one revision; every other class takes a correction.
            let correctable: Vec<LedgerEntry> = live
                .iter()
                .filter(|entry| entry.class != "git_commits")
                .cloned()
                .collect();
            match rng.next(20) {
                0..=6 => {
                    minted += 1;
                    let class = CLASSES[rng.next(CLASSES.len())];
                    let text = format!("text {minted} of {class} in history {seed}");
                    fixture.publish(class, &format!("k{minted}"), 1, &text);
                    published += 1;
                }
                7..=10 if !correctable.is_empty() => {
                    let entry = pick(&mut rng, &correctable);
                    let revision = entry.revision + 1;
                    let text = format!(
                        "text {} corrected to {revision} in history {seed}",
                        entry.key
                    );
                    fixture.publish(&entry.class, &entry.key, revision, &text);
                    corrected += 1;
                }
                11..=13 if !live.is_empty() => {
                    fixture.retire(&pick(&mut rng, &live).object_id);
                    retired += 1;
                }
                // A second descriptor over evidence that a live one cites: a deletion of the artifact takes both.
                14..=15 if !live.is_empty() => {
                    let entry = pick(&mut rng, &live);
                    minted += 1;
                    let class = CLASSES[rng.next(CLASSES.len())];
                    fixture.publish_over(
                        class,
                        &format!("k{minted}"),
                        1,
                        &entry.text,
                        (entry.evidence_id.clone(), entry.digest.clone()),
                    );
                    shared += 1;
                }
                16..=18 if !live.is_empty() => {
                    let entry = pick(&mut rng, &live);
                    let kind = if rng.next(3) == 0 {
                        purged += 1;
                        ArtifactDeletionKind::Purge
                    } else {
                        deleted += 1;
                        ArtifactDeletionKind::Delete
                    };
                    deletions.push(fixture.delete_evidence(&entry.evidence_id, kind, step));
                }
                _ => {
                    fixture
                        .store
                        .commit(intent(&format!("empty-{seed}-{step}")), |_| {
                            Ok(String::new())
                        })
                        .unwrap();
                }
            }
            commits.push(fixture.store.tip().unwrap());
        }
        for (start, after) in commits.iter().enumerate() {
            for through in commits.iter().skip(start + 1).take(3) {
                if through == after {
                    continue;
                }
                let (after, through) = (*after, *through);
                let (before, behind) =
                    (ledger_live(&fixture, after), ledger_live(&fixture, through));
                let arrived: Set = behind.difference(&before).cloned().collect();
                let left: Set = before.difference(&behind).cloned().collect();
                windows += 1;
                if set(fixture.store.live_source_occurrences(through).unwrap()) == behind {
                    whole += 1;
                }
                let by_history = fixture
                    .store
                    .live_source_changes_by_history(after, through)
                    .unwrap();
                if (set(by_history.arrived), set(by_history.left))
                    == (arrived.clone(), left.clone())
                {
                    history += 1;
                }
                let by_source = fixture.store.live_source_changes(after, through).unwrap();
                let source_agrees =
                    (set(by_source.arrived), set(by_source.left)) == (arrived, left);
                if source_agrees {
                    source += 1;
                }
                if deletions.iter().any(|at| *at > after && *at <= through) {
                    with_deletion += 1;
                    if source_agrees {
                        source_with_deletion += 1;
                    }
                }
            }
        }
    }
    println!(
        "histories 20: published {published}, corrected {corrected}, retired {retired}, second descriptors over cited evidence {shared}, artifacts deleted {deleted}, purged {purged}"
    );
    println!(
        "windows {windows}; the whole live set is the ledger's in {whole}; the changes by the commit history in {history}; the changes by the export's row source in {source}"
    );
    println!(
        "windows that hold a deletion or a purge {with_deletion}; the changes by the export's row source are the ledger's in {source_with_deletion} of them"
    );
    assert_eq!((whole, history), (windows, windows));
    assert_eq!(windows - source, with_deletion - source_with_deletion);
}
