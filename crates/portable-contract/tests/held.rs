//! The records a client holds, read back by key and revision: each expected answer is written out here by hand, and
//! each test names the wrong holder it fails.

use portable_contract::{
    Coverage, FindResult, Freshness, Gap, Held, Label, MemoryContent, Provenance, ReadOutcome,
    Scope, SourceReport,
};

/// The report of `source` with `coverage`.
fn report(source: &str, coverage: Coverage) -> SourceReport {
    SourceReport {
        source: source.to_owned(),
        coverage,
    }
}

/// `complete` and `current`, the report of a source that release 1 searched to its end.
const SEARCHED: Coverage = Coverage::Complete {
    freshness: Freshness::Current,
};

fn result(source: &str, key: &str, revision: u64, label: Option<Label>) -> FindResult {
    FindResult {
        source: source.to_owned(),
        key: key.to_owned(),
        revision,
        label,
    }
}

/// A `content` answer whose summary is `summary`, as a Read of release 1 answers a memory the memory tool wrote.
/// With a key of three bytes its held bytes are 3 + 4 (`FACT`) + the summary's + 0 + 5 (`agent`) + 4 (`tool`).
fn content(revision: u64, summary: &str, label: Option<Label>) -> ReadOutcome {
    ReadOutcome::Content {
        revision,
        content: MemoryContent {
            category: "FACT".to_owned(),
            summary: summary.to_owned(),
            rationale: String::new(),
        },
        provenance: Provenance {
            source_kind: "agent".to_owned(),
            lineage: "tool".to_owned(),
            label,
            scope: Scope::Workspace,
        },
    }
}

/// Reads `results` back through `held` as results of sources that each report `complete` and `current`, answering
/// each Read from `answers` by key, and returns the outcomes and the keys that were read, in order.
fn read_back(
    held: &mut Held,
    results: &[FindResult],
    answers: &[(&str, ReadOutcome)],
) -> (Vec<ReadOutcome>, Vec<String>) {
    let sources = [report("memory", SEARCHED), report("notes", SEARCHED)];
    read_back_under(held, results, &sources, answers)
}

/// [`read_back`] under the source reports `sources`.
fn read_back_under(
    held: &mut Held,
    results: &[FindResult],
    sources: &[SourceReport],
    answers: &[(&str, ReadOutcome)],
) -> (Vec<ReadOutcome>, Vec<String>) {
    let mut read = Vec::new();
    let outcomes = held.read_back(results, sources, |result| {
        read.push(result.key.clone());
        let (_, answer) = answers
            .iter()
            .find(|(key, _)| *key == result.key)
            .expect("an answer for the key");
        answer.clone()
    });
    (outcomes, read)
}

/// Fails a holder that reads every result, one that answers the label it read in place of the result's, and one
/// that answers a held record under another revision than the result's.
#[test]
fn a_held_pair_is_answered_with_no_read_and_under_the_results_label() {
    let mut held = Held::new(1024);
    let first = [
        result("memory", "k-1", 4, None),
        result("memory", "k-2", 1, None),
    ];
    let answers = [
        ("k-1", content(4, "port 4321", None)),
        ("k-2", content(1, "squash merge", Some(Label::Inferred))),
    ];
    let (outcomes, read) = read_back(&mut held, &first, &answers);
    assert_eq!(read, ["k-1", "k-2"]);
    assert_eq!(outcomes, [answers[0].1.clone(), answers[1].1.clone()]);
    assert_eq!(held.len(), 2);

    let later = [
        result("memory", "k-2", 1, None),
        result("memory", "k-1", 4, Some(Label::Outdated)),
    ];
    let (outcomes, read) = read_back(&mut held, &later, &[]);
    assert!(read.is_empty(), "a held pair is read again: {read:?}");
    assert_eq!(
        outcomes,
        [
            content(1, "squash merge", None),
            content(4, "port 4321", Some(Label::Outdated)),
        ]
    );
}

/// Fails a holder that keys its records by the key alone, or by the key and the revision with no source.
#[test]
fn another_revision_and_another_source_of_a_key_are_read() {
    let mut held = Held::new(1024);
    let first = [result("memory", "k-1", 4, None)];
    read_back(&mut held, &first, &[("k-1", content(4, "port 4321", None))]);

    let corrected = [result("memory", "k-1", 5, None)];
    let (outcomes, read) = read_back(
        &mut held,
        &corrected,
        &[("k-1", content(5, "port 5555", None))],
    );
    assert_eq!(read, ["k-1"]);
    assert_eq!(outcomes, [content(5, "port 5555", None)]);

    let other = [result("notes", "k-1", 4, None)];
    let (outcomes, read) = read_back(&mut held, &other, &[("k-1", content(4, "a note", None))]);
    assert_eq!(read, ["k-1"]);
    assert_eq!(outcomes, [content(4, "a note", None)]);

    let (outcomes, read) = read_back(&mut held, &first, &[]);
    assert!(read.is_empty());
    assert_eq!(outcomes, [content(4, "port 4321", None)]);
}

/// Fails a holder that keeps an answer that is no `content` at the result's revision, and one that answers such a
/// result from an older record of the key.
#[test]
fn an_answer_that_is_no_content_at_the_results_revision_is_returned_and_not_kept() {
    let changed = ReadOutcome::Changed {
        key: "k-9".to_owned(),
        revision: 2,
    };
    for answer in [
        changed,
        ReadOutcome::Missing,
        ReadOutcome::Denied,
        ReadOutcome::Unavailable,
        content(7, "another revision than the one asked for", None),
    ] {
        let mut held = Held::new(1024);
        let results = [result("memory", "k-1", 4, None)];
        for _ in 0..2 {
            let (outcomes, read) = read_back(&mut held, &results, &[("k-1", answer.clone())]);
            assert_eq!(read, ["k-1"], "{answer:?} was kept");
            assert_eq!(outcomes, std::slice::from_ref(&answer));
        }
        assert!(held.is_empty());
    }
}

/// Fails a holder with no bound, one that drops the record it kept first whatever its use, and one that holds a
/// record larger than its bound. Each record here takes 26 bytes: a key of 3, `FACT`, a summary of 10, `agent` and
/// `tool`.
#[test]
fn the_bound_drops_the_record_used_longest_ago_and_holds_none_past_it() {
    let mut held = Held::new(60);
    let answers = [
        ("k-1", content(1, "summary -1", None)),
        ("k-2", content(1, "summary -2", None)),
        ("k-3", content(1, "summary -3", None)),
    ];
    let one = [result("memory", "k-1", 1, None)];
    let two = [result("memory", "k-2", 1, None)];
    let three = [result("memory", "k-3", 1, None)];
    read_back(&mut held, &one, &answers);
    read_back(&mut held, &two, &answers);
    assert_eq!(held.len(), 2);
    // The first record is used again, so the second is the one used longest ago.
    assert!(read_back(&mut held, &one, &answers).1.is_empty());
    read_back(&mut held, &three, &answers);
    assert_eq!(held.len(), 2);
    assert!(read_back(&mut held, &one, &answers).1.is_empty());
    assert!(read_back(&mut held, &three, &answers).1.is_empty());
    assert_eq!(read_back(&mut held, &two, &answers).1, ["k-2"]);

    // A summary of 44 bytes makes a record of 3 + 4 + 44 + 5 + 4 = 60 bytes, the bound itself, which is held; one
    // of 45 bytes makes 61, which is not.
    for (summary_bytes, kept) in [(44, true), (45, false)] {
        let mut held = Held::new(60);
        let summary = "s".repeat(summary_bytes);
        let big = [result("memory", "k-4", 1, None)];
        let answers = [("k-4", content(1, &summary, None))];
        assert_eq!(read_back(&mut held, &big, &answers).1, ["k-4"]);
        assert_eq!(
            read_back(&mut held, &big, &answers).1.is_empty(),
            kept,
            "a record of {summary_bytes} summary bytes"
        );
        assert_eq!(held.is_empty(), !kept);
    }
}

/// Fails a holder that answers what it holds for a result of a source that searched derived state behind its
/// records, which the contract's table of words has the caller confirm with Read: a `stale` report, complete or
/// partial, and a source the answer holds no report for, also where another source of the answer reports
/// `current`. A `partial` report that is `current` vouches for the results it holds, so its held result is answered
/// with no Read.
#[test]
fn a_result_of_a_source_that_is_not_reported_current_is_read_though_it_is_held() {
    let stale = Freshness::Stale;
    let results = [result("memory", "k-1", 4, None)];
    let corrected = ReadOutcome::Changed {
        key: "k-1".to_owned(),
        revision: 5,
    };
    for coverage in [
        Some(Coverage::Complete { freshness: stale }),
        Some(Coverage::Partial {
            gap: Gap::Deadline,
            freshness: stale,
        }),
        None,
    ] {
        let mut held = Held::new(1024);
        read_back(
            &mut held,
            &results,
            &[("k-1", content(4, "port 4321", None))],
        );
        // Another source of the same answer reports `current`, which says nothing of this one.
        let mut sources = vec![report("notes", SEARCHED)];
        sources.extend(coverage.iter().map(|coverage| report("memory", *coverage)));
        let (outcomes, read) =
            read_back_under(&mut held, &results, &sources, &[("k-1", corrected.clone())]);
        assert_eq!(read, ["k-1"], "{coverage:?} answered what was held");
        assert_eq!(outcomes, std::slice::from_ref(&corrected));
    }

    let mut held = Held::new(1024);
    read_back(
        &mut held,
        &results,
        &[("k-1", content(4, "port 4321", None))],
    );
    let partial = [report(
        "memory",
        Coverage::Partial {
            gap: Gap::ScanBound,
            freshness: Freshness::Current,
        },
    )];
    let (outcomes, read) = read_back_under(&mut held, &results, &partial, &[]);
    assert!(read.is_empty());
    assert_eq!(outcomes, [content(4, "port 4321", None)]);
}
