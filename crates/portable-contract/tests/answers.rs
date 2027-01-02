//! Answer decoding with JSON written by hand: each answer encodes back to an equal JSON value, unknown fields
//! and capabilities are ignored, and each unknown word decodes to its documented fallback.

use portable_contract::{
    Answer, Attribution, BindAnswer, BindBody, BindingScope, Capability, CaptureAnswer,
    CaptureBody, CaptureOutcome, Coverage, EndAnswer, EndBody, EndOutcome, FindAnswer, FindBody,
    FindResult, Freshness, Gap, Label, LeasedWork, MemoryContent, Operation, Provenance,
    ReachAnswer, ReachBody, ReachOutcome, ReadAnswer, ReadBody, ReadOutcome, Refusal, Request,
    Retention, Scope, SourceReport, Unsupported, UnsupportedReason, Waiting, WriteAnswer,
    WriteBody, WriteForm, WriteOutcome, choose_version, decode_answer,
};
use serde::Serialize;
use serde_json::{Value, json};

fn round_trip<T: Serialize + Answer + std::fmt::Debug>(line: &str) -> T {
    let answer: T =
        decode_answer(line.as_bytes()).unwrap_or_else(|| panic!("{line} does not decode"));
    let encoded = serde_json::to_string(&answer).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&encoded).unwrap(),
        serde_json::from_str::<Value>(line).unwrap(),
        "encoding {answer:?} gives the line's JSON value"
    );
    answer
}

fn decoded<T: Answer>(line: &str) -> T {
    decode_answer(line.as_bytes()).unwrap_or_else(|| panic!("{line} does not decode"))
}

fn source_report(answer: FindAnswer) -> Coverage {
    let FindBody::Found { sources, .. } = answer.body else {
        panic!("{answer:?} is a found answer")
    };
    sources[0].coverage
}

/// The object serde_json's raw-value marker reads a quoted word from.
fn marker(word: &str) -> String {
    format!(
        r#"{{"$serde_json::private::RawValue":{}}}"#,
        serde_json::to_string(&format!("\"{word}\"")).unwrap()
    )
}

fn capabilities(answer: BindAnswer) -> Vec<Capability> {
    let BindBody::Bound { capabilities, .. } = answer.body else {
        panic!("{answer:?} is a bound answer")
    };
    capabilities
}

fn read_outcome(answer: ReadAnswer) -> ReadOutcome {
    let ReadBody::Answered(outcome) = answer.body else {
        panic!("{answer:?} is answered")
    };
    outcome
}

/// `line` without the member at `path`, a JSON pointer.
fn without(line: &str, path: &str) -> String {
    let mut value: Value = serde_json::from_str(line).unwrap();
    let (parent, name) = path.rsplit_once('/').unwrap();
    let removed = value
        .pointer_mut(parent)
        .and_then(Value::as_object_mut)
        .and_then(|object| object.remove(name));
    assert!(removed.is_some(), "{line} holds {path}");
    value.to_string()
}

#[test]
fn bind_answers_decode_and_encode_back() {
    let bound: BindAnswer = round_trip(
        r#"{"request_id":"b-1","version":1,"handle":"opaque-1","capabilities":[{"source":"memory","operations":["find","read"]},{"source":"notes","operations":["find"],"candidates":true}],"scope":{"workspace":"ws-7","principal":"p-1"}}"#,
    );
    assert_eq!(
        bound,
        BindAnswer {
            request_id: Some("b-1".to_owned()),
            body: BindBody::Bound {
                version: 1,
                handle: "opaque-1".to_owned(),
                capabilities: vec![
                    Capability {
                        source: "memory".to_owned(),
                        operations: vec![Operation::Find, Operation::Read],
                        candidates: false,
                        retention: None,
                    },
                    Capability {
                        source: "notes".to_owned(),
                        operations: vec![Operation::Find],
                        candidates: true,
                        retention: None,
                    },
                ],
                unsupported: vec![],
                scope: BindingScope {
                    workspace: "ws-7".to_owned(),
                    principal: "p-1".to_owned(),
                },
            },
        }
    );
    // Each word of a retention class decodes and is written back, and an absent one is left out.
    let classed: BindAnswer = round_trip(
        r#"{"request_id":"b-1","version":2,"handle":"h","capabilities":[{"source":"memory","operations":["find"],"retention":"durable"},{"source":"notes","operations":["find"],"retention":"reference"},{"source":"host_records","operations":["find"],"candidates":true,"retention":"transient"},{"source":"plain","operations":["find"]}],"scope":{"workspace":"ws","principal":"p"}}"#,
    );
    let classes = capabilities(classed).into_iter().map(|c| c.retention);
    assert_eq!(
        classes.collect::<Vec<_>>(),
        [
            Some(Retention::Durable),
            Some(Retention::Reference),
            Some(Retention::Transient),
            None
        ]
    );
    let unsupported: BindAnswer =
        round_trip(r#"{"request_id":"b-1","refusal":"unsupported_version","versions":[1]}"#);
    assert_eq!(
        unsupported.body,
        BindBody::Refused {
            refusal: Refusal::UnsupportedVersion,
            versions: Some(vec![1]),
        }
    );
    let words = [
        ("malformed_request", Refusal::MalformedRequest, false),
        ("directory_unresolved", Refusal::DirectoryUnresolved, false),
        ("reserved_path_present", Refusal::ReservedPathPresent, false),
        ("daemon_unreachable", Refusal::DaemonUnreachable, true),
        ("already_bound", Refusal::AlreadyBound, false),
        ("daemon_busy", Refusal::DaemonBusy, true),
    ];
    for (word, refusal, retryable) in words {
        let answer: BindAnswer =
            round_trip(&format!(r#"{{"request_id":"b-1","refusal":"{word}"}}"#));
        assert_eq!(
            answer.body,
            BindBody::Refused {
                refusal,
                versions: None
            }
        );
        assert_eq!(refusal.retryable(), retryable, "{word}");
    }
    assert!(!Refusal::UnsupportedVersion.retryable());
    // A malformed line that yielded no request id is answered without one.
    let anonymous: BindAnswer = round_trip(r#"{"refusal":"malformed_request"}"#);
    assert_eq!(anonymous.request_id, None);
}

#[test]
fn find_answers_decode_and_encode_back() {
    let found: FindAnswer = round_trip(
        r#"{"request_id":"r-1","results":[{"source":"memory","key":"k-1","revision":3},{"source":"memory","key":"k-2","revision":0,"label":"inferred"}],"sources":[{"source":"memory","outcome":"partial","gap":"scan_bound","freshness":"current"},{"source":"notes","outcome":"denied"}]}"#,
    );
    assert_eq!(
        found.body,
        FindBody::Found {
            results: vec![
                FindResult {
                    source: "memory".to_owned(),
                    key: "k-1".to_owned(),
                    revision: 3,
                    label: None,
                    provenance: None,
                },
                FindResult {
                    source: "memory".to_owned(),
                    key: "k-2".to_owned(),
                    revision: 0,
                    label: Some(Label::Inferred),
                    provenance: None,
                },
            ],
            sources: vec![
                SourceReport {
                    source: "memory".to_owned(),
                    coverage: Coverage::Partial {
                        gap: Gap::ScanBound,
                        freshness: Freshness::Current,
                    },
                    waiting: None
                },
                SourceReport {
                    source: "notes".to_owned(),
                    coverage: Coverage::Denied,
                    waiting: None
                },
            ],
        }
    );
    let no_match: FindAnswer = round_trip(
        r#"{"request_id":"r-2","results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"stale"}]}"#,
    );
    assert_eq!(
        no_match.body,
        FindBody::Found {
            results: vec![],
            sources: vec![SourceReport {
                source: "memory".to_owned(),
                coverage: Coverage::Complete {
                    freshness: Freshness::Stale
                },
                waiting: None
            }],
        }
    );
    for (gap, word) in [
        (Gap::Deadline, "deadline"),
        (Gap::ReadInterrupted, "read_interrupted"),
    ] {
        let line = format!(
            r#"{{"request_id":"r-3","results":[],"sources":[{{"source":"memory","outcome":"partial","gap":"{word}","freshness":"current"}}]}}"#
        );
        assert_eq!(
            source_report(round_trip(&line)),
            Coverage::Partial {
                gap,
                freshness: Freshness::Current
            }
        );
    }
    let line = r#"{"request_id":"r-4","results":[],"sources":[{"source":"memory","outcome":"unavailable"}]}"#;
    assert_eq!(source_report(round_trip(line)), Coverage::Unavailable);
    let refused: FindAnswer = round_trip(r#"{"request_id":"r-5","refusal":"malformed_request"}"#);
    assert_eq!(
        refused.body,
        FindBody::Refused {
            refusal: Refusal::MalformedRequest
        }
    );
    for label in ["outdated", "disputed"] {
        let line = format!(
            r#"{{"request_id":"r-6","results":[{{"source":"memory","key":"k","revision":1,"label":"{label}"}}],"sources":[{{"source":"memory","outcome":"complete","freshness":"current"}}]}}"#
        );
        let answer: FindAnswer = round_trip(&line);
        assert_eq!(serde_json::to_string(&answer).unwrap(), line);
    }
}

#[test]
fn read_answers_decode_and_encode_back() {
    let content = r#"{"request_id":"r-1","outcome":"content","revision":7,"content":{"category":"ARCHITECTURE","summary":"Use one writer.","rationale":"Leases fence it."},"provenance":{"source_kind":"agent","lineage":"writer-lease","label":"outdated","scope":"workspace"}}"#;
    let answer: ReadAnswer = round_trip(content);
    assert_eq!(serde_json::to_string(&answer).unwrap(), content);
    assert_eq!(
        answer,
        ReadAnswer {
            request_id: Some("r-1".to_owned()),
            body: ReadBody::Answered(ReadOutcome::Content {
                revision: 7,
                content: MemoryContent {
                    category: "ARCHITECTURE".to_owned(),
                    summary: "Use one writer.".to_owned(),
                    rationale: "Leases fence it.".to_owned(),
                },
                provenance: Provenance {
                    source_kind: "agent".to_owned(),
                    lineage: "writer-lease".to_owned(),
                    label: Some(Label::Outdated),
                    scope: Scope::Workspace,
                    author: None,
                    applies_to: None,
                },
            }),
            waiting: None
        }
    );
    let changed = r#"{"request_id":"r-2","outcome":"changed","key":"k-other","revision":9}"#;
    assert_eq!(
        read_outcome(round_trip(changed)),
        ReadOutcome::Changed {
            key: "k-other".to_owned(),
            revision: 9
        }
    );
    for (word, outcome) in [
        ("missing", ReadOutcome::Missing),
        ("denied", ReadOutcome::Denied),
        ("unavailable", ReadOutcome::Unavailable),
    ] {
        let line = format!(r#"{{"request_id":"r-3","outcome":"{word}"}}"#);
        assert_eq!(read_outcome(round_trip(&line)), outcome);
    }
    let refused: ReadAnswer = round_trip(r#"{"request_id":"r-4","refusal":"malformed_request"}"#);
    assert_eq!(
        refused.body,
        ReadBody::Refused {
            refusal: Refusal::MalformedRequest
        }
    );
}

#[test]
fn unknown_fields_and_capabilities_are_ignored() {
    // `reach` is an unknown word here too: no capability lists it, so `Operation` holds no such word.
    let bound: BindAnswer = decoded(
        r#"{"request_id":"b-1","version":1,"handle":"h","later":{"x":1},"capabilities":[{"source":"memory","operations":["find","write","erase","reach","read"],"ttl":3},{"tool":"anything"},"plain",{"source":"notes","operations":["infer"]}],"scope":{"workspace":"ws","principal":"p","tier":"gold"}}"#,
    );
    let BindBody::Bound { capabilities, .. } = bound.body else {
        panic!("a bound answer decodes as bound")
    };
    assert_eq!(
        capabilities,
        vec![
            Capability {
                source: "memory".to_owned(),
                operations: vec![Operation::Find, Operation::Write, Operation::Read],
                candidates: false,
                retention: None,
            },
            Capability {
                source: "notes".to_owned(),
                operations: vec![],
                candidates: false,
                retention: None,
            },
        ]
    );
    let found: FindAnswer = decoded(
        r#"{"request_id":"r-1","took":3,"results":[{"source":"memory","key":"k","revision":1,"rank_hint":2}],"sources":[{"source":"memory","outcome":"complete","freshness":"current","lag":0}]}"#,
    );
    assert_eq!(
        found,
        FindAnswer {
            request_id: Some("r-1".to_owned()),
            body: FindBody::Found {
                results: vec![FindResult {
                    source: "memory".to_owned(),
                    key: "k".to_owned(),
                    revision: 1,
                    label: None,
                    provenance: None,
                }],
                sources: vec![SourceReport {
                    source: "memory".to_owned(),
                    coverage: Coverage::Complete {
                        freshness: Freshness::Current
                    },
                    waiting: None
                }],
            },
        }
    );
    assert_eq!(
        read_outcome(decoded(
            r#"{"request_id":"r-1","outcome":"missing","why":"later"}"#
        )),
        ReadOutcome::Missing
    );
}

#[test]
fn each_unknown_word_decodes_to_its_fallback() {
    let long = "later_".repeat(11);
    let find_with = |source: &str| {
        let source = source.replace("LONG", &long);
        format!(r#"{{"request_id":"r-1","results":[],"sources":[{source}]}}"#)
    };
    assert_eq!(
        source_report(decoded(&find_with(
            r#"{"source":"memory","outcome":"throttled","gap":"x"}"#
        ))),
        Coverage::Unavailable,
        "an unknown outcome reads as unavailable"
    );
    assert_eq!(
        source_report(decoded(&find_with(
            r#"{"source":"memory","outcome":"partial","gap":"LONG","freshness":"current"}"#
        ))),
        Coverage::Partial {
            gap: Gap::Unrecognized,
            freshness: Freshness::Current
        },
        "an unknown gap reads as partial coverage"
    );
    assert_eq!(
        source_report(decoded(&find_with(
            r#"{"source":"memory","outcome":"complete","freshness":"LONG"}"#
        ))),
        Coverage::Complete {
            freshness: Freshness::Stale
        },
        "an unknown freshness reads as not current"
    );
    assert_eq!(
        read_outcome(decoded(
            r#"{"request_id":"r-1","outcome":"archived","revision":3}"#
        )),
        ReadOutcome::Unavailable,
        "an unknown Read outcome reads as unavailable"
    );
    assert_eq!(
        read_outcome(decoded(
            r#"{"request_id":"r-1","outcome":"miss\u0069ng\u0000"}"#
        )),
        ReadOutcome::Unavailable,
        "a known word with a NUL behind it is another word"
    );
    let refused: BindAnswer =
        decoded(&r#"{"request_id":"b-1","refusal":"LONG"}"#.replace("LONG", &long));
    let BindBody::Refused { refusal, .. } = refused.body else {
        panic!("a refusal decodes as refused")
    };
    assert_eq!(refusal, Refusal::Unrecognized);
    assert!(!refusal.retryable(), "an unknown refusal is not retryable");

    let found: FindAnswer = decoded(
        &r#"{"request_id":"r-1","results":[{"source":"memory","key":"k","revision":1,"label":"LONG"}],"sources":[]}"#.replace("LONG", &long),
    );
    let FindBody::Found { results, .. } = found.body else {
        panic!("a found answer decodes as found")
    };
    assert_eq!(
        results[0].label,
        Some(Label::Disputed),
        "an unknown label reads as disputed"
    );
    let content = read_outcome(decoded(
        &r#"{"request_id":"r-1","outcome":"content","revision":1,"content":{"category":"c","summary":"s","rationale":"r"},"provenance":{"source_kind":"k","lineage":"l","scope":"LONG"}}"#.replace("LONG", &long),
    ));
    let ReadOutcome::Content { provenance, .. } = content else {
        panic!("content decodes as content")
    };
    assert_eq!(provenance.scope, Scope::Unrecognized);

    // An unknown retention word and an absent one read as `durable`, the absent one also of a source that takes
    // candidates, of which a provider keeps nothing; the two other known words are the control, each read as itself.
    let bound: BindAnswer = decoded(
        &r#"{"request_id":"b-1","version":2,"handle":"h","capabilities":[{"source":"later","operations":["find"],"retention":"LONG"},{"source":"host_records","operations":["find"],"candidates":true},{"source":"known","operations":["find"],"retention":"transient"},{"source":"cited","operations":["find"],"retention":"reference"}],"scope":{"workspace":"ws","principal":"p"}}"#.replace("LONG", &long),
    );
    let read = capabilities(bound).into_iter();
    assert_eq!(
        read.map(|c| (c.retention, c.retention_class()))
            .collect::<Vec<_>>(),
        [
            (Some(Retention::Durable), Retention::Durable),
            (None, Retention::Durable),
            (Some(Retention::Transient), Retention::Transient),
            (Some(Retention::Reference), Retention::Reference)
        ]
    );
}

#[test]
fn an_answer_over_the_line_bound_or_of_another_shape_is_not_decoded() {
    let line = r#"{"request_id":"r-1","outcome":"missing"}"#;
    let bound = portable_contract::MAX_LINE_BYTES;
    // The padding stands before the answer, so the line's last byte at the bound is the answer's own.
    let padded = |total: usize| format!("{}{line}", " ".repeat(total - line.len()));
    let missing = decode_answer::<ReadAnswer>(line.as_bytes());
    assert!(missing.is_some());
    assert_eq!(decode_answer(padded(bound - 1).as_bytes()), missing);
    assert!(decode_answer::<ReadAnswer>(padded(bound).as_bytes()).is_none());
    assert_eq!(
        decode_answer(format!("{}\n", padded(bound - 1)).as_bytes()),
        missing
    );
    assert!(decode_answer::<ReadAnswer>(format!("{}\n", padded(bound)).as_bytes()).is_none());
    // The carriage return counts toward the bound: at the bound with it the line decodes, one byte over it does not.
    assert_eq!(
        decode_answer(format!("{}\r\n", padded(bound - 2)).as_bytes()),
        missing
    );
    assert!(decode_answer::<ReadAnswer>(format!("{}\r\n", padded(bound - 1)).as_bytes()).is_none());
    // One line feed ends the line, and a second is a line feed within it.
    assert!(decode_answer::<ReadAnswer>(format!("{line}\n\n").as_bytes()).is_none());
    // The bound counts bytes: a line that holds one character of two bytes is refused at the bound's bytes, where it
    // holds one character fewer, and decodes one byte shorter.
    let wide = r#"{"request_id":"é","outcome":"missing"}"#;
    let padded = |total: usize| format!("{}{wide}", " ".repeat(total - wide.len()));
    assert!(decode_answer::<ReadAnswer>(padded(bound - 1).as_bytes()).is_some());
    assert!(decode_answer::<ReadAnswer>(padded(bound).as_bytes()).is_none());
    assert!(decode_answer::<ReadAnswer>(br#"{"request_id":"r-1"}"#).is_none());
    assert!(decode_answer::<FindAnswer>(br#"{"request_id":"r-1","results":[]}"#).is_none());
}

#[test]
fn the_chosen_version_is_the_highest_both_lists_hold() {
    assert_eq!(choose_version(&[1, 3, 2], &[2, 1, 3]), Some(3));
    assert_eq!(choose_version(&[1, 2], &[2, 4]), Some(2));
    assert_eq!(choose_version(&[4, 1], &[1]), Some(1));
    assert_eq!(choose_version(&[1, 3], &[1, 2]), Some(1));
    assert_eq!(choose_version(&[2], &[1]), None);
    assert_eq!(choose_version(&[], &[1]), None);
    assert_eq!(
        choose_version(&[1], portable_contract::SERVED_VERSIONS),
        Some(1)
    );
}

#[test]
fn answers_without_a_request_id_or_a_label_encode_without_the_field() {
    let anonymous: FindAnswer = round_trip(r#"{"refusal":"malformed_request"}"#);
    assert_eq!(anonymous.request_id, None);
    let anonymous: ReadAnswer = round_trip(r#"{"refusal":"malformed_request"}"#);
    assert_eq!(anonymous.request_id, None);
    let unlabelled: ReadAnswer = round_trip(
        r#"{"request_id":"r-1","outcome":"content","revision":2,"content":{"category":"c","summary":"s","rationale":"r"},"provenance":{"source_kind":"k","lineage":"l","scope":"workspace"}}"#,
    );
    let ReadOutcome::Content { provenance, .. } = read_outcome(unlabelled) else {
        panic!("content decodes as content")
    };
    assert_eq!(provenance.label, None);
}

#[test]
fn nested_answer_objects_are_open_and_an_unknown_refusal_reads_as_not_retryable_everywhere() {
    let content = read_outcome(decoded(
        r#"{"request_id":"r-1","outcome":"content","revision":1,"content":{"category":"c","summary":"s","rationale":"r","title":"t"},"provenance":{"source_kind":"k","lineage":"l","scope":"workspace","writer":"w"}}"#,
    ));
    assert!(matches!(content, ReadOutcome::Content { revision: 1, .. }));
    assert_eq!(
        read_outcome(decoded(
            r#"{"request_id":"r-1","outcome":"changed","key":"k","revision":4,"reason":"merge"}"#
        )),
        ReadOutcome::Changed {
            key: "k".to_owned(),
            revision: 4
        }
    );
    let find: FindAnswer = decoded(r#"{"request_id":"r-1","refusal":"quota_exceeded"}"#);
    assert_eq!(
        find.body,
        FindBody::Refused {
            refusal: Refusal::Unrecognized
        }
    );
    let read: ReadAnswer = decoded(r#"{"request_id":"r-1","refusal":"quota_exceeded"}"#);
    assert_eq!(
        read.body,
        ReadBody::Refused {
            refusal: Refusal::Unrecognized
        }
    );
}

#[test]
fn an_outcome_that_is_not_a_word_reads_as_unavailable() {
    for outcome in ["0", "1", "2", "true", "null"] {
        let find: FindAnswer = decoded(&format!(
            r#"{{"request_id":"r-1","results":[],"sources":[{{"source":"memory","outcome":{outcome},"freshness":"current"}}]}}"#
        ));
        assert_eq!(source_report(find), Coverage::Unavailable, "{outcome}");
        let read: ReadAnswer = decoded(&format!(
            r#"{{"request_id":"r-1","outcome":{outcome},"key":"k","revision":3}}"#
        ));
        assert_eq!(read_outcome(read), ReadOutcome::Unavailable, "{outcome}");
    }
}

#[test]
fn a_report_that_leaves_out_its_gap_or_freshness_is_not_delivered() {
    let report = |entry: &str| -> Option<FindAnswer> {
        decode_answer(
            format!(r#"{{"request_id":"r-1","results":[],"sources":[{entry}]}}"#).as_bytes(),
        )
    };
    for entry in [
        r#"{"source":"memory","outcome":"partial","freshness":"current"}"#,
        r#"{"source":"memory","outcome":"partial","gap":"deadline"}"#,
        r#"{"source":"memory","outcome":"partial"}"#,
        r#"{"source":"memory","outcome":"complete"}"#,
    ] {
        assert_eq!(report(entry), None, "{entry}");
    }
    assert_eq!(
        report(r#"{"source":"memory","outcome":"partial","gap":"deadline","freshness":"current"}"#)
            .map(source_report),
        Some(Coverage::Partial {
            gap: Gap::Deadline,
            freshness: Freshness::Current
        })
    );
    // Outcomes that carry neither field decode without either.
    for (outcome, coverage) in [
        ("denied", Coverage::Denied),
        ("unavailable", Coverage::Unavailable),
    ] {
        assert_eq!(
            report(&format!(r#"{{"source":"memory","outcome":"{outcome}"}}"#)).map(source_report),
            Some(coverage)
        );
    }
}

#[test]
fn the_variants_that_only_unknown_words_decode_to_are_never_encoded() {
    assert!(serde_json::to_string(&Refusal::Unrecognized).is_err());
    assert!(serde_json::to_string(&Gap::Unrecognized).is_err());
    assert!(serde_json::to_string(&Scope::Unrecognized).is_err());
    assert!(serde_json::to_string(&ReachOutcome::Unrecognized).is_err());
    assert!(serde_json::to_string(&EndOutcome::Unrecognized).is_err());
    assert!(serde_json::to_string(&UnsupportedReason::Unrecognized).is_err());
    let unknown_gap: FindAnswer = decoded(
        r#"{"request_id":"r-1","results":[],"sources":[{"source":"memory","outcome":"partial","gap":"quota","freshness":"current"}]}"#,
    );
    assert!(serde_json::to_string(&unknown_gap).is_err());
}

/// `reach` answers its two outcomes and five of Bind's words, each written out here from the document; an outcome or
/// a refusal of any other spelling, the two words of Bind that a `reach` never answers among them, reads as unknown.
#[test]
fn reach_answers_decode_and_encode_back_and_every_other_word_reads_as_unknown() {
    let answered = |outcome| ReachAnswer {
        request_id: Some("h-1".to_owned()),
        body: ReachBody::Answered { outcome },
    };
    for (word, outcome) in [
        ("reached", ReachOutcome::Reached),
        ("denied", ReachOutcome::Denied),
    ] {
        let line = format!(r#"{{"request_id":"h-1","outcome":"{word}"}}"#);
        assert_eq!(round_trip::<ReachAnswer>(&line), answered(outcome));
    }
    for (word, refusal) in [
        ("malformed_request", Refusal::MalformedRequest),
        ("directory_unresolved", Refusal::DirectoryUnresolved),
        ("reserved_path_present", Refusal::ReservedPathPresent),
        ("daemon_unreachable", Refusal::DaemonUnreachable),
        ("daemon_busy", Refusal::DaemonBusy),
    ] {
        let line = format!(r#"{{"request_id":"h-1","refusal":"{word}"}}"#);
        let answer: ReachAnswer = round_trip(&line);
        assert_eq!(answer.request_id.as_deref(), Some("h-1"), "{word}");
        assert_eq!(answer.body, ReachBody::Refused { refusal }, "{word}");
    }
    let unnamed: ReachAnswer = round_trip(r#"{"refusal":"malformed_request"}"#);
    assert_eq!(unnamed.request_id, None);
    // A provider that answers a `reach` with a word of Bind's alone gets an error and writes no line.
    for refusal in [Refusal::AlreadyBound, Refusal::UnsupportedVersion] {
        let body = ReachBody::Refused { refusal };
        assert!(serde_json::to_string(&body).is_err(), "{refusal:?}");
    }

    for outcome in [r#""unavailable""#, r#""mapped""#, "0", "null"] {
        let line = format!(r#"{{"request_id":"h-1","outcome":{outcome}}}"#);
        let unknown = answered(ReachOutcome::Unrecognized);
        assert_eq!(decoded::<ReachAnswer>(&line), unknown, "{line}");
        // The derive is no step of the decoder and gives these fallbacks too, through `outcome_word`.
        let derived: ReachAnswer = serde_json::from_str(&line).unwrap();
        assert_eq!(derived, unknown, "{line}");
    }
    for word in ["already_bound", "unsupported_version", "quota"] {
        let line = format!(r#"{{"request_id":"h-1","refusal":"{word}"}}"#);
        let refusal = Refusal::Unrecognized;
        let answer: ReachAnswer = decoded(&line);
        assert_eq!(answer.body, ReachBody::Refused { refusal }, "{line}");
        let derived: ReachAnswer = serde_json::from_str(&line).unwrap();
        assert_eq!(derived, answer, "{line}");
    }
    // A held refusal wins over an outcome, and an answer holds one of the two and its id.
    let both = r#"{"request_id":"h-1","outcome":"reached","refusal":"daemon_busy"}"#;
    let refusal = Refusal::DaemonBusy;
    assert_eq!(
        decoded::<ReachAnswer>(both).body,
        ReachBody::Refused { refusal }
    );
    // The derive reads the same answer: one that tried the outcome first would read `reached`.
    let derived: ReachAnswer = serde_json::from_str(both).unwrap();
    assert_eq!(derived.body, ReachBody::Refused { refusal });
    for line in [
        r#"{"request_id":"h-1"}"#,
        r#"{"outcome":"reached"}"#,
        r#"{"request_id":"h-1","outcome":"reached","outcome":"denied"}"#,
        r#"{"request_id":"h-1","outcome":"reached"} x"#,
    ] {
        assert_eq!(
            decode_answer::<ReachAnswer>(line.as_bytes()),
            None,
            "{line}"
        );
    }
}

/// `end` answers its two outcomes and `malformed_request`; every other outcome, `reached` among them, and every other
/// refusal, each word of Bind's among them, reads as unknown.
#[test]
fn end_answers_decode_and_encode_back_and_every_other_word_reads_as_unknown() {
    let answered = |outcome| EndAnswer {
        request_id: Some("h-2".to_owned()),
        body: EndBody::Answered { outcome },
    };
    for (word, outcome) in [("ended", EndOutcome::Ended), ("denied", EndOutcome::Denied)] {
        let line = format!(r#"{{"request_id":"h-2","outcome":"{word}"}}"#);
        assert_eq!(round_trip::<EndAnswer>(&line), answered(outcome));
    }
    let refused = |refusal| EndBody::Refused { refusal };
    for id in [r#""request_id":"h-2","#, ""] {
        let answer: EndAnswer = round_trip(&format!(r#"{{{id}"refusal":"malformed_request"}}"#));
        assert_eq!(answer.request_id.is_some(), !id.is_empty());
        assert_eq!(answer.body, refused(Refusal::MalformedRequest));
    }
    // A provider that answers an `end` with a word of Bind's or of a `reach`'s gets an error and writes no line.
    for refusal in [
        Refusal::AlreadyBound,
        Refusal::UnsupportedVersion,
        Refusal::DirectoryUnresolved,
        Refusal::ReservedPathPresent,
        Refusal::DaemonUnreachable,
        Refusal::DaemonBusy,
    ] {
        let line = serde_json::to_string(&refused(refusal));
        assert!(line.is_err(), "{refusal:?}");
    }
    for outcome in [r#""reached""#, r#""unavailable""#, "0", "null"] {
        let line = format!(r#"{{"request_id":"h-2","outcome":{outcome}}}"#);
        let unknown = answered(EndOutcome::Unrecognized);
        assert_eq!(decoded::<EndAnswer>(&line), unknown, "{line}");
        let derived: EndAnswer = serde_json::from_str(&line).unwrap();
        assert_eq!(derived, unknown, "{line}");
    }
    for word in [
        "already_bound",
        "unsupported_version",
        "directory_unresolved",
        "reserved_path_present",
        "daemon_unreachable",
        "daemon_busy",
        "quota",
    ] {
        let line = format!(r#"{{"request_id":"h-2","outcome":"ended","refusal":"{word}"}}"#);
        let answer: EndAnswer = decoded(&line);
        assert_eq!(answer.body, refused(Refusal::Unrecognized), "{line}");
        let derived: EndAnswer = serde_json::from_str(&line).unwrap();
        assert_eq!(derived, answer, "{line}");
    }
    for line in [r#"{"request_id":"h-2"}"#, r#"{"outcome":"ended"}"#] {
        assert_eq!(decode_answer::<EndAnswer>(line.as_bytes()), None, "{line}");
    }
}

/// `write` answers its five outcomes, two of them with a pair, and three refusals, each written out here from the
/// document. An unknown outcome reads `unavailable`, and every other refusal, each word of Bind's among them, reads as
/// unknown. None is retryable.
#[test]
fn write_answers_decode_and_encode_back_and_every_other_word_reads_as_the_document_gives_it() {
    let (key, revision) = ("k".to_owned(), 7);
    let pair = r#","key":"k","revision":7"#;
    let answered = |outcome| WriteAnswer {
        request_id: Some("w-1".to_owned()),
        body: WriteBody::Answered(outcome),
    };
    let written = WriteOutcome::Written {
        key: key.clone(),
        revision,
    };
    for (word, members, outcome) in [
        ("written", pair, written),
        ("changed", pair, WriteOutcome::Changed { key, revision }),
        ("missing", "", WriteOutcome::Missing),
        ("denied", "", WriteOutcome::Denied),
        ("unavailable", "", WriteOutcome::Unavailable),
    ] {
        let line = format!(r#"{{"request_id":"w-1","outcome":"{word}"{members}}}"#);
        let answer: WriteAnswer = round_trip(&line);
        assert_eq!(answer, answered(outcome), "{line}");
        let derived: WriteAnswer = serde_json::from_str(&line).unwrap();
        assert_eq!(derived, answer, "{line}");
        // A pair is whole or the line is no answer, and both of its values keep their bounds.
        for (from, to) in [
            (r#""key":"k""#, r#""kei":"k""#),
            (r#""revision":7"#, r#""version":7"#),
            (r#""key":"k""#, r#""key":"""#),
            (r#""revision":7"#, r#""revision":9007199254740992"#),
        ] {
            if line.contains(from) {
                let line = line.replace(from, to);
                let read: Option<WriteAnswer> = decode_answer(line.as_bytes());
                assert_eq!(read, None, "{line}");
            }
        }
    }
    for outcome in [r#""stored""#, r#""content""#, r#""ended""#, "0", "null"] {
        let line = format!(r#"{{"request_id":"w-1","outcome":{outcome}{pair}}}"#);
        let unknown = answered(WriteOutcome::Unavailable);
        assert_eq!(decoded::<WriteAnswer>(&line), unknown, "{line}");
        let derived: WriteAnswer = serde_json::from_str(&line).unwrap();
        assert_eq!(derived, unknown, "{line}");
    }
    let refused = |refusal| WriteBody::Refused { refusal };
    for (word, refusal) in [
        ("malformed_request", Refusal::MalformedRequest),
        ("write_id_reused", Refusal::WriteIdReused),
        ("record_protected", Refusal::RecordProtected),
    ] {
        for id in [r#""request_id":"w-1","#, ""] {
            let answer: WriteAnswer = round_trip(&format!(r#"{{{id}"refusal":"{word}"}}"#));
            assert_eq!(answer.request_id.is_some(), !id.is_empty());
            assert_eq!(answer.body, refused(refusal), "{word}");
        }
        assert!(!refusal.retryable(), "{word}");
    }
    for (word, refusal) in [
        ("already_bound", Refusal::AlreadyBound),
        ("unsupported_version", Refusal::UnsupportedVersion),
        ("directory_unresolved", Refusal::DirectoryUnresolved),
        ("reserved_path_present", Refusal::ReservedPathPresent),
        ("daemon_unreachable", Refusal::DaemonUnreachable),
        ("daemon_busy", Refusal::DaemonBusy),
        ("quota", Refusal::Unrecognized),
    ] {
        // Its outcome beside it is passed over. A provider that answers a `write` with the word writes no line.
        let line = format!(r#"{{"request_id":"w-1","outcome":"denied","refusal":"{word}"}}"#);
        let answer: WriteAnswer = decoded(&line);
        assert_eq!(answer.body, refused(Refusal::Unrecognized), "{line}");
        let derived: WriteAnswer = serde_json::from_str(&line).unwrap();
        assert_eq!(derived, answer, "{line}");
        assert!(serde_json::to_string(&refused(refusal)).is_err(), "{word}");
    }
    for line in [
        r#"{"request_id":"w-1"}"#,
        r#"{"outcome":"denied"}"#,
        r#"{"request_id":"w-1","outcome":"denied","key":"a","key":"a"}"#,
        r#"{"request_id":"w-1","outcome":"denied"} x"#,
    ] {
        let read: Option<WriteAnswer> = decode_answer(line.as_bytes());
        assert_eq!(read, None, "{line}");
    }
}

/// A `capture` answers seven outcomes and two refusals, each written out here from the document. An unknown outcome reads
/// `unavailable`, and every other refusal reads as unknown. A provider that answers one of Bind's words gets an error and
/// writes no line.
#[test]
fn capture_answers_decode_and_encode_back_and_every_other_word_reads_as_the_document_gives_it() {
    let answered = |outcome| CaptureAnswer {
        request_id: Some("c-1".to_owned()),
        body: CaptureBody::Answered(outcome),
    };
    for (word, outcome) in [
        ("accepted", CaptureOutcome::Accepted),
        ("idle", CaptureOutcome::Idle),
        ("taken", CaptureOutcome::Taken),
        ("expired", CaptureOutcome::Expired),
        ("denied", CaptureOutcome::Denied),
        ("unavailable", CaptureOutcome::Unavailable),
    ] {
        let line = format!(r#"{{"request_id":"c-1","outcome":"{word}"}}"#);
        let answer: CaptureAnswer = round_trip(&line);
        assert_eq!(answer, answered(outcome), "{line}");
        let derived: CaptureAnswer = serde_json::from_str(&line).unwrap();
        assert_eq!(derived, answer, "{line}");
    }
    for outcome in [
        r#""written""#,
        r#""refused""#,
        r#""Work""#,
        "0",
        "2",
        "null",
    ] {
        let line = format!(r#"{{"request_id":"c-1","outcome":{outcome}}}"#);
        let unknown = answered(CaptureOutcome::Unavailable);
        assert_eq!(decoded::<CaptureAnswer>(&line), unknown, "{line}");
        let derived: CaptureAnswer = serde_json::from_str(&line).unwrap();
        assert_eq!(derived, unknown, "{line}");
    }
    let refused = |refusal| CaptureBody::Refused { refusal };
    for (word, refusal) in [
        ("malformed_request", Refusal::MalformedRequest),
        ("unsupported_use", Refusal::UnsupportedUse),
    ] {
        let line = format!(r#"{{"request_id":"c-1","refusal":"{word}"}}"#);
        let answer: CaptureAnswer = round_trip(&line);
        assert_eq!(answer.body, refused(refusal));
        let derived: CaptureAnswer = serde_json::from_str(&line).unwrap();
        assert_eq!(derived, answer, "{line}");
        assert!(!refusal.retryable(), "{word}");
    }
    for (word, refusal) in [
        ("already_bound", Refusal::AlreadyBound),
        ("unsupported_version", Refusal::UnsupportedVersion),
        ("directory_unresolved", Refusal::DirectoryUnresolved),
        ("reserved_path_present", Refusal::ReservedPathPresent),
        ("daemon_unreachable", Refusal::DaemonUnreachable),
        ("daemon_busy", Refusal::DaemonBusy),
        ("quota", Refusal::Unrecognized),
    ] {
        let line = format!(r#"{{"request_id":"c-1","outcome":"accepted","refusal":"{word}"}}"#);
        let answer: CaptureAnswer = decoded(&line);
        assert_eq!(answer.body, refused(Refusal::Unrecognized), "{line}");
        assert!(serde_json::to_string(&refused(refusal)).is_err(), "{word}");
    }
    for line in [r#"{"request_id":"c-1"}"#, r#"{"outcome":"accepted"}"#] {
        let read: Option<CaptureAnswer> = decode_answer(line.as_bytes());
        assert_eq!(read, None, "{line}");
    }
}

/// An answer `work` with these texts and these two values as the line writes them.
fn leased(work_id: &str, system: &str, prompt: &str, most: &str, lease: &str) -> String {
    format!(
        r#"{{"request_id":"c-1","outcome":"work","work_id":"{work_id}","system":"{system}","prompt":"{prompt}","max_output_tokens":{most},"lease_ms":{lease}}}"#
    )
}

/// Rejects a decoder that takes one of the three texts for another, or one number for the other.
#[test]
fn leased_work_decodes_to_its_five_members_and_encodes_back() {
    let line = leased("w", "s", "p\\n", "2", "3");
    let work = LeasedWork {
        work_id: "w".to_owned(),
        system: "s".to_owned(),
        prompt: "p\n".to_owned(),
        max_output_tokens: 2,
        lease_ms: 3,
    };
    let body = CaptureBody::Answered(CaptureOutcome::Work(work));
    let answer: CaptureAnswer = round_trip(&line);
    assert_eq!(answer.body, body);
    let derived: CaptureAnswer = serde_json::from_str(&line).unwrap();
    assert_eq!(derived, answer);
}

/// The bounds of leased work count bytes; the two numbers have no upper bound of the contract's. A line whose answer lacks
/// one of the five members, or holds one out of its bound or of another type, is no answer, as a `written` without its
/// key is none; beside another outcome the same member is not weighed. Rejects a bound off by one, one that counts
/// characters and a decoder that supplies a member or cuts one.
#[test]
fn each_value_of_leased_work_is_held_to_its_bound() {
    let e = "\u{e9}";
    let most = u64::MAX.to_string();
    for (line, is_inside) in [
        (leased("w", "", "", "1", "0"), true),
        (leased(&"w".repeat(128), "", "", &most, &most), true),
        (leased("w", &"s".repeat(65_536), "", "1", "1"), true),
        (leased("w", "", &"p".repeat(262_144), "1", "1"), true),
        (leased("", "", "", "1", "1"), false),
        (leased(&"w".repeat(129), "", "", "1", "1"), false),
        (leased(&e.repeat(65), "", "", "1", "1"), false),
        (leased("w", &"s".repeat(65_537), "", "1", "1"), false),
        (leased("w", &e.repeat(32_769), "", "1", "1"), false),
        (leased("w", "", &"p".repeat(262_145), "1", "1"), false),
        (leased("w", "", &e.repeat(131_073), "1", "1"), false),
        (leased("w", "", "", "0", "1"), false),
        (leased("w", "", "", "-1", "1"), false),
        (leased("w", "", "", "1.0", "1"), false),
        (leased("w", "", "", r#""1""#, "1"), false),
        (leased("w", "", "", "1", "-1"), false),
        (leased("w", "", "", "1", "null"), false),
        (
            leased("w", "", "", "18446744073709551615", "18446744073709551615"),
            true,
        ),
        (leased("w", "", "", "18446744073709551616", "1"), false),
        (leased("w", "", "", "1", "18446744073709551616"), false),
    ] {
        let read: Option<CaptureAnswer> = decode_answer(line.as_bytes());
        let shown: String = line.chars().take(120).collect();
        assert_eq!(read.is_some(), is_inside, "{shown}");
        let idle = line.replace(r#""outcome":"work""#, r#""outcome":"idle""#);
        let read: CaptureAnswer = decoded(&idle);
        assert_eq!(read.body, CaptureBody::Answered(CaptureOutcome::Idle));
    }
    let whole: Value = serde_json::from_str(&leased("w", "s", "p", "1", "1")).unwrap();
    for member in [
        "work_id",
        "system",
        "prompt",
        "max_output_tokens",
        "lease_ms",
    ] {
        let mut line = whole.clone();
        line[member] = Value::Null;
        let null = line.to_string();
        line.as_object_mut().unwrap().remove(member).unwrap();
        for line in [null, line.to_string()] {
            let read: Option<CaptureAnswer> = decode_answer(line.as_bytes());
            assert_eq!(read, None, "{line}");
            let idle = line.replace(r#""outcome":"work""#, r#""outcome":"idle""#);
            let read: CaptureAnswer = decoded(&idle);
            assert_eq!(read.body, CaptureBody::Answered(CaptureOutcome::Idle));
        }
    }
}

/// The two refusal words of a `write` are read on its answer alone, and that of a `capture` on its own: on the answer of
/// each other operation they are unknown.
#[test]
fn a_refusal_word_of_one_operation_reads_as_unknown_on_every_other_answer() {
    let unknown = Refusal::Unrecognized;
    let of_capture = Refusal::UnsupportedUse;
    for refusal in [Refusal::WriteIdReused, Refusal::RecordProtected, of_capture] {
        let versions = None;
        assert!(serde_json::to_string(&BindBody::Refused { refusal, versions }).is_err());
        assert!(serde_json::to_string(&FindBody::Refused { refusal }).is_err());
        assert!(serde_json::to_string(&ReadBody::Refused { refusal }).is_err());
        assert!(serde_json::to_string(&ReachBody::Refused { refusal }).is_err());
        assert!(serde_json::to_string(&EndBody::Refused { refusal }).is_err());
        let writes = serde_json::to_string(&WriteBody::Refused { refusal });
        assert_eq!(writes.is_err(), refusal == of_capture);
        let captures = serde_json::to_string(&CaptureBody::Refused { refusal });
        assert_eq!(captures.is_err(), refusal != of_capture);
    }
    for word in ["write_id_reused", "record_protected", "unsupported_use"] {
        let line = format!(r#"{{"request_id":"r-1","refusal":"{word}"}}"#);
        let bind = BindBody::Refused {
            refusal: unknown,
            versions: None,
        };
        assert_eq!(decoded::<BindAnswer>(&line).body, bind, "{word}");
        let derived: BindAnswer = serde_json::from_str(&line).unwrap();
        assert_eq!(derived.body, bind, "{word}");
        let find = FindBody::Refused { refusal: unknown };
        assert_eq!(decoded::<FindAnswer>(&line).body, find, "{word}");
        let read = ReadBody::Refused { refusal: unknown };
        assert_eq!(decoded::<ReadAnswer>(&line).body, read, "{word}");
        let reach = ReachBody::Refused { refusal: unknown };
        assert_eq!(decoded::<ReachAnswer>(&line).body, reach, "{word}");
        let end = EndBody::Refused { refusal: unknown };
        assert_eq!(decoded::<EndAnswer>(&line).body, end, "{word}");
        let is_unknown_there = |refusal: Refusal| refusal == unknown;
        let WriteBody::Refused { refusal } = decoded::<WriteAnswer>(&line).body else {
            panic!("{word}");
        };
        assert_eq!(is_unknown_there(refusal), word == "unsupported_use");
        let CaptureBody::Refused { refusal } = decoded::<CaptureAnswer>(&line).body else {
            panic!("{word}");
        };
        assert_eq!(is_unknown_there(refusal), word != "unsupported_use");
    }
}

#[test]
fn a_word_that_is_not_a_string_is_no_word() {
    let scope: Option<ReadAnswer> = decode_answer(
        br#"{"request_id":"r-1","outcome":"content","revision":1,"content":{"category":"c","summary":"s","rationale":"r"},"provenance":{"source_kind":"k","lineage":"l","scope":{"workspace":null}}}"#,
    );
    assert_eq!(scope, None);
    let refusal: Option<BindAnswer> =
        decode_answer(br#"{"request_id":"b-1","refusal":{"daemon_unreachable":null}}"#);
    assert_eq!(refusal, None);
    let gap: Option<FindAnswer> = decode_answer(
        br#"{"request_id":"r-1","results":[],"sources":[{"source":"memory","outcome":"partial","gap":{"deadline":null},"freshness":"current"}]}"#,
    );
    assert_eq!(gap, None);
    let bound: BindAnswer = decoded(
        r#"{"request_id":"b-1","version":1,"handle":"h","capabilities":[{"source":"memory","operations":[{"find":null},"read"]}],"scope":{"workspace":"ws","principal":"p"}}"#,
    );
    assert_eq!(capabilities(bound)[0].operations, vec![Operation::Read]);
    // A capability decoded by its own derive, past `decode_answer`, keeps the rule.
    let capability: Capability =
        serde_json::from_str(r#"{"source":"memory","operations":[{"find":null},"read"]}"#).unwrap();
    assert_eq!(capability.operations, vec![Operation::Read]);
    // The derived reader takes a retention word as the line's own does; one that is no string drops its capability in
    // both, and is not read as `durable`.
    for (word, class) in [
        ("transient", Retention::Transient),
        ("later", Retention::Durable),
    ] {
        let entry = format!(r#"{{"source":"a","operations":[],"retention":"{word}"}}"#);
        let read: Capability = serde_json::from_str(&entry).unwrap();
        assert_eq!(read.retention, Some(class));
    }
    for class in [r#"{"durable":null}"#, "null", "2", "true", r#"["durable"]"#] {
        let entry = format!(r#"{{"source":"a","operations":["find"],"retention":{class}}}"#);
        assert!(
            serde_json::from_str::<Capability>(&entry).is_err(),
            "{class}"
        );
        let line = r#"{"request_id":"b-1","version":2,"handle":"h","capabilities":[ENTRY,{"source":"memory","operations":["read"]}],"scope":{"workspace":"ws","principal":"p"}}"#.replace("ENTRY", &entry);
        let kept = capabilities(decoded(&line)).into_iter().map(|c| c.source);
        assert_eq!(kept.collect::<Vec<_>>(), ["memory"], "{class}");
    }
    for refusal in [r#"{"current":null}"#, "null"] {
        let line = format!(r#"{{"request_id":"r-1","refusal":{refusal}}}"#);
        assert_eq!(decode_answer::<FindAnswer>(line.as_bytes()), None, "{line}");
        assert_eq!(decode_answer::<ReadAnswer>(line.as_bytes()), None, "{line}");
    }
    for coverage in [
        r#""outcome":"complete","freshness":{"current":null}"#,
        r#""outcome":"partial","gap":"deadline","freshness":{"current":null}"#,
        r#""outcome":"complete","freshness":null"#,
        r#""outcome":"partial","gap":null,"freshness":"current""#,
    ] {
        let line = format!(
            r#"{{"request_id":"r-1","results":[],"sources":[{{"source":"memory",{coverage}}}]}}"#
        );
        assert_eq!(decode_answer::<FindAnswer>(line.as_bytes()), None, "{line}");
    }
    for label in [r#"{"inferred":null}"#, "null"] {
        let line = format!(
            r#"{{"request_id":"r-1","results":[{{"source":"memory","key":"k","revision":1,"label":{label}}}],"sources":[]}}"#
        );
        assert_eq!(decode_answer::<FindAnswer>(line.as_bytes()), None, "{line}");
        let line = format!(
            r#"{{"request_id":"r-1","outcome":"content","revision":1,"content":{{"category":"c","summary":"s","rationale":"r"}},"provenance":{{"source_kind":"k","lineage":"l","label":{label},"scope":"workspace"}}}}"#
        );
        assert_eq!(decode_answer::<ReadAnswer>(line.as_bytes()), None, "{line}");
    }
}

/// `retention` is a member of version 2 alone. An answer of version 1 reads as without it, whatever it holds and
/// however often it stands, and so does one of version 3; one of version 2 takes the word, drops the entry of a value
/// that is no string, and does not decode where the member stands twice or its string is no text. `version` counts on
/// both sides of the list.
/// Rejects a decoder that reads the class from version 2 upward, which passes the rows of versions 1 and 2.
#[test]
fn a_retention_class_is_read_under_version_2_alone() {
    let member = r#""retention":"transient""#;
    let classed = |class| Capability {
        source: "memory".to_owned(),
        operations: vec![Operation::Read],
        candidates: false,
        retention: class,
    };
    let rows = [
        (
            member.to_owned(),
            Some(vec![classed(Some(Retention::Transient))]),
        ),
        (r#""retention":7"#.to_owned(), Some(vec![])),
        (r#""retention":null"#.to_owned(), Some(vec![])),
        (format!("{member},{member}"), None),
        (r#""retention":"\ud800""#.to_owned(), None),
    ];
    for (written, of_version_2) in rows {
        let unclassed = || Some(vec![classed(None)]);
        let versions = [(1, unclassed()), (2, of_version_2), (3, unclassed())];
        for (version, expected) in versions {
            let list = format!(
                r#""capabilities":[{{"source":"memory","operations":["read"],{written}}}]"#
            );
            let version = format!(r#""version":{version}"#);
            for members in [format!("{version},{list}"), format!("{list},{version}")] {
                let line = format!(
                    r#"{{"request_id":"b-1","handle":"h",{members},"scope":{{"workspace":"ws","principal":"p"}}}}"#
                );
                let read = decode_answer(line.as_bytes()).map(capabilities);
                assert_eq!(read, expected, "{line}");
            }
        }
    }
}

/// Asserts that `template` decodes alike with `<M>` as an unknown member holding `extra` and `<E>` as a list
/// entry `extra`, and with both left out.
fn reads_as_without<T: Answer + PartialEq + std::fmt::Debug>(template: &str, extra: &str) {
    let without = template.replace("<M>", "").replace("<E>", "");
    let with = template
        .replace("<M>", &format!(r#","later":{extra}"#))
        .replace("<E>", &format!(",{extra}"));
    let expected: T = decoded(&without);
    assert_eq!(
        decode_answer::<T>(with.as_bytes()),
        Some(expected),
        "{with}"
    );
}

#[test]
fn unknown_members_of_any_depth_or_number_leave_the_answer_as_it_reads_without_them() {
    let deep = format!("{}0{}", "[".repeat(200), "]".repeat(200));
    let deep_object = format!("{}0{}", r#"{"a":"#.repeat(200), "}".repeat(200));
    let marker = r#"{"$serde_json::private::RawValue":"{\"source\":\"x\",\"operations\":[]}"}"#;
    for extra in [
        deep.as_str(),
        deep_object.as_str(),
        "1e400",
        "-1e400",
        marker,
    ] {
        reads_as_without::<BindAnswer>(
            r#"{"request_id":"b-1","version":1,"handle":"h","capabilities":[{"source":"memory","operations":["find","read"<E>]<M>}<E>],"scope":{"workspace":"ws","principal":"p"<M>}<M>}"#,
            extra,
        );
        reads_as_without::<BindAnswer>(
            r#"{"request_id":"b-1","refusal":"unsupported_version","versions":[1]<M>}"#,
            extra,
        );
        reads_as_without::<FindAnswer>(
            r#"{"request_id":"r-1","results":[{"source":"memory","key":"k","revision":1,"label":"inferred"<M>}],"sources":[{"source":"memory","outcome":"partial","gap":"deadline","freshness":"current"<M>}]<M>}"#,
            extra,
        );
        reads_as_without::<FindAnswer>(
            r#"{"request_id":"r-1","refusal":"malformed_request"<M>}"#,
            extra,
        );
        reads_as_without::<ReadAnswer>(
            r#"{"request_id":"r-1","outcome":"content","revision":2,"content":{"category":"c","summary":"s","rationale":"r"<M>},"provenance":{"source_kind":"k","lineage":"l","label":"outdated","scope":"workspace"<M>}<M>}"#,
            extra,
        );
        reads_as_without::<ReadAnswer>(
            r#"{"request_id":"r-1","refusal":"malformed_request"<M>}"#,
            extra,
        );
        reads_as_without::<ReachAnswer>(r#"{"request_id":"h-1","outcome":"reached"<M>}"#, extra);
        reads_as_without::<ReachAnswer>(
            r#"{"request_id":"h-1","refusal":"daemon_busy"<M>}"#,
            extra,
        );
        reads_as_without::<EndAnswer>(r#"{"request_id":"h-2","outcome":"ended"<M>}"#, extra);
        reads_as_without::<WriteAnswer>(
            r#"{"request_id":"w-1","outcome":"written","key":"k","revision":1<M>}"#,
            extra,
        );
        reads_as_without::<CaptureAnswer>(r#"{"request_id":"c-1","outcome":"accepted"<M>}"#, extra);
        reads_as_without::<CaptureAnswer>(
            r#"{"request_id":"c-1","outcome":"work","work_id":"w","system":"s","prompt":"p","max_output_tokens":1,"lease_ms":1<M>}"#,
            extra,
        );
    }
}

#[test]
fn an_answer_object_written_as_a_json_array_is_no_object() {
    let scope: Option<BindAnswer> = decode_answer(
        br#"{"request_id":"b-1","version":1,"handle":"h","capabilities":[],"scope":["ws","p"]}"#,
    );
    assert_eq!(scope, None);
    let bound: BindAnswer = decoded(
        r#"{"request_id":"b-1","version":1,"handle":"h","capabilities":[["memory",["find"]]],"scope":{"workspace":"ws","principal":"p"}}"#,
    );
    assert!(matches!(bound.body, BindBody::Bound { capabilities, .. } if capabilities.is_empty()));
    let result: Option<FindAnswer> = decode_answer(
        br#"{"request_id":"r-1","results":[["memory","k",1]],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}"#,
    );
    assert_eq!(result, None);
    let report: Option<FindAnswer> =
        decode_answer(br#"{"request_id":"r-1","results":[],"sources":[["memory","denied"]]}"#);
    assert_eq!(report, None);
    let named: FindAnswer = decoded(
        r#"{"request_id":"r-1","results":[],"sources":[{"source":"memory","outcome":"denied"}]}"#,
    );
    assert_eq!(source_report(named), Coverage::Denied);
    let content = r#"{"category":"c","summary":"s","rationale":"r"}"#;
    let provenance = r#"{"source_kind":"k","lineage":"l","scope":"workspace"}"#;
    for (content, provenance) in [
        (r#"["c","s","r"]"#, provenance),
        (content, r#"["k","l","outdated","workspace"]"#),
    ] {
        let line = format!(
            r#"{{"request_id":"r-1","outcome":"content","revision":1,"content":{content},"provenance":{provenance}}}"#
        );
        assert_eq!(decode_answer::<ReadAnswer>(line.as_bytes()), None, "{line}");
    }
    let named: ReadAnswer = decoded(&format!(
        r#"{{"request_id":"r-1","outcome":"content","revision":1,"content":{content},"provenance":{{"source_kind":"k","lineage":"l","label":"outdated","scope":"workspace"}}}}"#
    ));
    assert!(matches!(read_outcome(named), ReadOutcome::Content { .. }));
}

#[test]
fn a_word_is_read_from_the_value_on_the_line_and_never_from_an_object_that_names_one() {
    let read: ReadAnswer = decoded(&format!(
        r#"{{"request_id":"r-1","outcome":{}}}"#,
        marker("missing")
    ));
    assert_eq!(read_outcome(read), ReadOutcome::Unavailable);
    let find: FindAnswer = decoded(&format!(
        r#"{{"request_id":"r-1","results":[],"sources":[{{"source":"memory","outcome":{},"freshness":"current"}}]}}"#,
        marker("complete")
    ));
    assert_eq!(source_report(find), Coverage::Unavailable);
    let bound: BindAnswer = decoded(&format!(
        r#"{{"request_id":"b-1","version":1,"handle":"h","capabilities":[{{"source":"memory","operations":[{},"read"]}}],"scope":{{"workspace":"ws","principal":"p"}}}}"#,
        marker("find")
    ));
    let BindBody::Bound { capabilities, .. } = bound.body else {
        panic!("a bound answer decodes as bound")
    };
    assert_eq!(capabilities[0].operations, vec![Operation::Read]);
    let label = format!(
        r#"{{"request_id":"r-1","results":[{{"source":"memory","key":"k","revision":1,"label":{}}}],"sources":[]}}"#,
        marker("inferred")
    );
    assert_eq!(decode_answer::<FindAnswer>(label.as_bytes()), None);
    let scope = format!(
        r#"{{"request_id":"r-1","outcome":"content","revision":1,"content":{{"category":"c","summary":"s","rationale":"r"}},"provenance":{{"source_kind":"k","lineage":"l","scope":{}}}}}"#,
        marker("workspace")
    );
    assert_eq!(decode_answer::<ReadAnswer>(scope.as_bytes()), None);
}

#[test]
fn an_answer_object_that_repeats_a_defined_member_is_not_decoded() {
    for line in [
        r#"{"request_id":"r-1","outcome":"missing","outcome":"denied"}"#,
        r#"{"request_id":"r-1","outcome":"changed","key":"k","revision":1,"revision":2}"#,
    ] {
        assert_eq!(decode_answer::<ReadAnswer>(line.as_bytes()), None, "{line}");
    }
    // Either value of the repeated outcome alone would decode, so only the repeat makes the line undecodable.
    let report = r#"{"request_id":"r-1","results":[],"sources":[{"source":"memory","outcome":"denied","outcome":"unavailable"}]}"#;
    assert_eq!(decode_answer::<FindAnswer>(report.as_bytes()), None);
    let capability = r#"{"request_id":"b-1","version":1,"handle":"h","capabilities":[{"source":"memory","source":"notes","operations":["find"]}],"scope":{"workspace":"ws","principal":"p"}}"#;
    assert_eq!(decode_answer::<BindAnswer>(capability.as_bytes()), None);
    let unknown_twice: ReadAnswer =
        decoded(r#"{"request_id":"r-1","outcome":"missing","later":1,"later":2}"#);
    assert_eq!(read_outcome(unknown_twice), ReadOutcome::Missing);
    // A refusal's `versions` is a defined member on Find and Read too, though they keep none.
    let versions_twice =
        r#"{"request_id":"r-1","refusal":"malformed_request","versions":[1],"versi\u006fns":[1]}"#;
    assert_eq!(decode_answer::<FindAnswer>(versions_twice.as_bytes()), None);
    assert_eq!(decode_answer::<ReadAnswer>(versions_twice.as_bytes()), None);
}

#[test]
fn a_defined_member_that_the_outcome_does_not_read_keeps_the_rules_of_defined_members() {
    // `missing` reads none of `key`, `revision`, `content` and `provenance`, so a decoder that reads the outcome
    // first and then that outcome's members alone, or that passes one of the four over where the outcome does not
    // read it, takes each of these lines as a `missing` Read.
    for line in [
        r#"{"request_id":"r-1","outcome":"missing","key":"k","key":"k"}"#,
        r#"{"request_id":"r-1","outcome":"missing","revision":1,"revision":1}"#,
        r#"{"request_id":"r-1","outcome":"missing","content":{"summary":"s","summary":"s"}}"#,
        r#"{"request_id":"r-1","outcome":"missing","content":{"summary\ud800":"s"}}"#,
        r#"{"request_id":"r-1","outcome":"missing","provenance":{"lineage":"a","lineage":"a"}}"#,
    ] {
        assert_eq!(decode_answer::<ReadAnswer>(line.as_bytes()), None, "{line}");
    }
    // The control: each member given once, under a valid name, leaves the answer `missing`.
    let once: ReadAnswer = decoded(
        r#"{"request_id":"r-1","outcome":"missing","key":"k","revision":1,"content":{"summary":"s"},"provenance":{"lineage":"a"}}"#,
    );
    assert_eq!(read_outcome(once), ReadOutcome::Missing);
}

#[test]
fn a_refusal_word_of_bind_alone_reads_as_unknown_on_find_and_read() {
    let line = r#"{"request_id":"r-1","refusal":"daemon_unreachable"}"#;
    let find: FindAnswer = decoded(line);
    assert_eq!(
        find.body,
        FindBody::Refused {
            refusal: Refusal::Unrecognized
        }
    );
    let read: ReadAnswer = decoded(line);
    assert_eq!(
        read.body,
        ReadBody::Refused {
            refusal: Refusal::Unrecognized
        }
    );
    assert!(!Refusal::Unrecognized.retryable());
    let bind: BindAnswer = decoded(line);
    assert!(matches!(
        bind.body,
        BindBody::Refused { refusal, .. } if refusal == Refusal::DaemonUnreachable && refusal.retryable()
    ));
    for word in [
        "already_bound",
        "unsupported_version",
        "directory_unresolved",
        "reserved_path_present",
        "daemon_unreachable",
        "daemon_busy",
    ] {
        let line = format!(r#"{{"request_id":"r-1","refusal":"{word}"}}"#);
        let find: FindAnswer = decoded(&line);
        assert_eq!(
            find.body,
            FindBody::Refused {
                refusal: Refusal::Unrecognized
            },
            "{word}"
        );
        let read: ReadAnswer = decoded(&line);
        assert_eq!(
            read.body,
            ReadBody::Refused {
                refusal: Refusal::Unrecognized
            },
            "{word}"
        );
    }
}

#[test]
fn an_unknown_label_of_a_provenance_reads_as_disputed() {
    let content = read_outcome(decoded(
        r#"{"request_id":"r-1","outcome":"content","revision":1,"content":{"category":"c","summary":"s","rationale":"r"},"provenance":{"source_kind":"k","lineage":"l","label":"speculative","scope":"workspace"}}"#,
    ));
    let ReadOutcome::Content { provenance, .. } = content else {
        panic!("a content answer decodes as content")
    };
    assert_eq!(provenance.label, Some(Label::Disputed));
}

/// Under version 2 a result carries `provenance` with the record's scope and each name it stores, and a Read's
/// provenance holds the same three. A client reads a result with none, as a version 1 binding is sent one, and a scope
/// word of a later build as an unknown one.
#[test]
fn the_scope_the_author_and_the_applicability_decode_and_encode_back() {
    let attribution = |scope, author: Option<&str>, applies_to: Option<&str>| Attribution {
        scope,
        author: author.map(str::to_owned),
        applies_to: applies_to.map(str::to_owned),
    };
    for (members, expected) in [
        (
            r#""scope":"workspace""#,
            attribution(Scope::Workspace, None, None),
        ),
        (
            r#""scope":"workspace","author":"alice""#,
            attribution(Scope::Workspace, Some("alice"), None),
        ),
        (
            r#""scope":"principal","author":"alice","applies_to":"bob""#,
            attribution(Scope::Principal, Some("alice"), Some("bob")),
        ),
    ] {
        let found: FindAnswer = round_trip(&found_with(&format!(r#","provenance":{{{members}}}"#)));
        assert_eq!(first_provenance(found), Some(expected.clone()));
        let read: ReadAnswer = round_trip(&content_with(members));
        let ReadOutcome::Content { provenance, .. } = read_outcome(read) else {
            panic!("a content answer decodes as content")
        };
        assert_eq!(provenance.attribution(), expected);
    }
    assert_eq!(first_provenance(round_trip(&found_with(""))), None);
    let later = decoded(&found_with(r#","provenance":{"scope":"team","later":1}"#));
    let unknown = attribution(Scope::Unrecognized, None, None);
    assert_eq!(first_provenance(later), Some(unknown));
}

fn found_with(members: &str) -> String {
    format!(
        r#"{{"request_id":"r-1","results":[{{"source":"memory","key":"k","revision":1{members}}}],"sources":[{{"source":"memory","outcome":"complete","freshness":"current"}}]}}"#
    )
}

fn content_with(members: &str) -> String {
    format!(
        r#"{{"request_id":"r-1","outcome":"content","revision":1,"content":{{"category":"c","summary":"s","rationale":"r"}},"provenance":{{"source_kind":"k","lineage":"l",{members}}}}}"#
    )
}

fn first_provenance(answer: FindAnswer) -> Option<Attribution> {
    let FindBody::Found { mut results, .. } = answer.body else {
        panic!("a found answer decodes as found")
    };
    results.remove(0).provenance
}

/// A provenance with no scope, and a name that is no string of 1 to 256 bytes, make the line undecodable: read as
/// absent, a broken `applies_to` would say that the store names no principal the record applies to. The derive is no
/// step of the decoder and holds no length. It reads a line that decodes as the decoder does, and takes no `null` for a
/// name or for the provenance: one that took its default for an optional member would read it as absent.
#[test]
fn a_provenance_with_a_name_of_no_value_does_not_decode() {
    let longest = "n".repeat(256);
    for name in ["author", "applies_to"] {
        for (value, decodes) in [
            (format!("{longest:?}"), true),
            (format!("\"n{longest}\""), false),
            (r#""""#.to_owned(), false),
            ("null".to_owned(), false),
            ("7".to_owned(), false),
            (r#"["alice"]"#.to_owned(), false),
        ] {
            let members = format!(r#""scope":"workspace","{name}":{value}"#);
            let lines = (
                found_with(&format!(r#","provenance":{{{members}}}"#)),
                content_with(&members),
            );
            let found = decode_answer::<FindAnswer>(lines.0.as_bytes());
            let read = decode_answer::<ReadAnswer>(lines.1.as_bytes());
            assert_eq!(
                (found.is_some(), read.is_some()),
                (decodes, decodes),
                "{members}"
            );
            let derived = (
                serde_json::from_str::<FindAnswer>(&lines.0).ok(),
                serde_json::from_str::<ReadAnswer>(&lines.1).ok(),
            );
            if decodes {
                assert_eq!(derived, (found, read), "{members}");
            } else if value == "null" {
                assert_eq!(derived, (None, None), "{members}");
            }
        }
    }
    for provenance in ["null", "7", "[]", "{}", r#"{"author":"alice"}"#] {
        let line = found_with(&format!(r#","provenance":{provenance}"#));
        assert_eq!(decode_answer::<FindAnswer>(line.as_bytes()), None, "{line}");
        if provenance == "null" {
            let derived = serde_json::from_str::<FindAnswer>(&line).ok();
            assert_eq!(derived, None, "{line}");
        }
    }
}

#[test]
fn each_example_line_of_the_document_decodes() {
    let document = include_str!("../../../docs/portable-contract.md");
    let mut in_json = false;
    let mut lines = 0;
    let mut bound = 0;
    let mut reached = 0;
    let mut ended = 0;
    let mut asked = None;
    let mut refused = Vec::new();
    for line in document.lines() {
        let line = line.trim();
        if line.starts_with("```") {
            in_json = line == "```json";
            continue;
        }
        if !in_json {
            continue;
        }
        lines += 1;
        let value: Value = serde_json::from_str(line).unwrap();
        let object = value.as_object().unwrap();
        if object.contains_key("refusal") {
            // The document's refusal examples are the ones the operations share, each apart from the request it answers.
            let bind: BindAnswer = round_trip(line);
            let find: FindAnswer = decoded(line);
            let read: ReadAnswer = decoded(line);
            let reach: ReachAnswer = decoded(line);
            let end: EndAnswer = decoded(line);
            let write: WriteAnswer = decoded(line);
            let capture: CaptureAnswer = decoded(line);
            let word = Refusal::MalformedRequest;
            assert_eq!(
                bind.body,
                BindBody::Refused {
                    refusal: word,
                    versions: None
                },
                "{line}"
            );
            assert_eq!(find.body, FindBody::Refused { refusal: word }, "{line}");
            assert_eq!(read.body, ReadBody::Refused { refusal: word }, "{line}");
            assert_eq!(reach.body, ReachBody::Refused { refusal: word }, "{line}");
            assert_eq!(find.request_id, bind.request_id, "{line}");
            assert_eq!(read.request_id, bind.request_id, "{line}");
            assert_eq!(reach.request_id, bind.request_id, "{line}");
            assert_eq!(end.body, EndBody::Refused { refusal: word }, "{line}");
            assert_eq!(end.request_id, bind.request_id, "{line}");
            assert_eq!(write.body, WriteBody::Refused { refusal: word }, "{line}");
            assert_eq!(write.request_id, bind.request_id, "{line}");
            assert_eq!(
                capture.body,
                CaptureBody::Refused { refusal: word },
                "{line}"
            );
            assert_eq!(capture.request_id, bind.request_id, "{line}");
            if bind.request_id.is_some() {
                let read = matches!(&asked, Some(Request::Read(read)) if bind.request_id.as_ref() == Some(&read.request_id));
                assert!(read, "{line} refuses the Read example");
            }
            refused.push(bind.request_id);
        } else if object.len() == 1 {
            asked = Some(portable_contract::decode_request(line.as_bytes()).unwrap());
        } else {
            // An answer's type is its request's, the example ahead of it.
            match asked.take() {
                Some(Request::Bind(request)) => {
                    let answer: BindAnswer = round_trip(line);
                    assert_eq!(answer.request_id, Some(request.request_id), "{line}");
                    assert!(matches!(answer.body, BindBody::Bound { .. }), "{line}");
                    bound += 1;
                }
                Some(Request::Reach(request)) => {
                    let answer: ReachAnswer = round_trip(line);
                    assert_eq!(answer.request_id, Some(request.request_id), "{line}");
                    let outcome = ReachOutcome::Reached;
                    assert_eq!(answer.body, ReachBody::Answered { outcome }, "{line}");
                    reached += 1;
                }
                Some(Request::End(request)) => {
                    let answer: EndAnswer = round_trip(line);
                    assert_eq!(answer.request_id, Some(request.request_id), "{line}");
                    let outcome = EndOutcome::Ended;
                    assert_eq!(answer.body, EndBody::Answered { outcome }, "{line}");
                    ended += 1;
                }
                other => panic!("{line} answers {other:?}, which has no arm here"),
            }
        }
    }
    let Some(Request::Write(write)) = asked else {
        panic!("the document's last example is a `write`");
    };
    assert_eq!(write.source, "host_references");
    assert!(matches!(write.form, WriteForm::Refer(_)));
    assert_eq!(lines, 10, "the document's example lines");
    assert_eq!(bound, 1, "the document's bound answer");
    assert_eq!(reached, 1, "the document's answer to a `reach`");
    assert_eq!(ended, 1, "the document's answer to an `end`");
    assert_eq!(
        refused,
        [Some("r-7".to_owned()), None],
        "the document's refusals, the first with the id of its Read example"
    );
}

#[test]
fn a_capability_of_another_json_type_is_dropped_beside_a_valid_one() {
    let bound: BindAnswer = decoded(
        r#"{"request_id":"b-1","version":1,"handle":"h","capabilities":[["notes",["find"],true],{"source":"memory","operations":["read"]}],"scope":{"workspace":"ws","principal":"p"}}"#,
    );
    let kept = vec![Capability {
        source: "memory".to_owned(),
        operations: vec![Operation::Read],
        candidates: false,
        retention: None,
    }];
    assert_eq!(capabilities(bound), kept);
    // `candidates` written out as `false` is a capability with no candidates.
    let written: BindAnswer = decoded(
        r#"{"request_id":"b-1","version":1,"handle":"h","capabilities":[{"source":"memory","operations":["read"],"candidates":false}],"scope":{"workspace":"ws","principal":"p"}}"#,
    );
    assert_eq!(capabilities(written), kept);
}

#[test]
fn a_capability_lacking_source_or_operations_is_dropped_and_capabilities_is_a_list() {
    // The `operations`-only and `source`-only entries test each member's requirement apart; the whole entry is the
    // control. The empty entries lack both members: a reader that expects a name behind each `{`, or behind the
    // white space that follows one, refuses their line.
    let bound: BindAnswer = decoded(
        r#"{"request_id":"b-1","version":1,"handle":"h","capabilities":[{},{ },{"operations":["find"]},{"source":"notes"},{"source":"memory","operations":["read"]}],"scope":{"workspace":"ws","principal":"p"}}"#,
    );
    assert_eq!(
        capabilities(bound),
        vec![Capability {
            source: "memory".to_owned(),
            operations: vec![Operation::Read],
            candidates: false,
            retention: None,
        }]
    );
    // `capabilities` is no list where it is `null` or an object, so the binding holds no list there and does not
    // decode.
    for value in ["null", r#"{"source":"memory","operations":["read"]}"#] {
        let line = format!(
            r#"{{"request_id":"b-1","version":1,"handle":"h","capabilities":{value},"scope":{{"workspace":"ws","principal":"p"}}}}"#
        );
        assert_eq!(decode_answer::<BindAnswer>(line.as_bytes()), None, "{line}");
    }
}

#[test]
fn a_marker_object_is_no_gap_freshness_or_provenance_label() {
    for report in [
        format!(
            r#"{{"source":"memory","outcome":"partial","gap":{},"freshness":"current"}}"#,
            marker("deadline")
        ),
        format!(
            r#"{{"source":"memory","outcome":"complete","freshness":{}}}"#,
            marker("current")
        ),
    ] {
        let line = format!(r#"{{"request_id":"r-1","results":[],"sources":[{report}]}}"#);
        assert_eq!(decode_answer::<FindAnswer>(line.as_bytes()), None, "{line}");
    }
    let label = format!(
        r#"{{"request_id":"r-1","outcome":"content","revision":1,"content":{{"category":"c","summary":"s","rationale":"r"}},"provenance":{{"source_kind":"k","lineage":"l","label":{},"scope":"workspace"}}}}"#,
        marker("inferred")
    );
    assert_eq!(decode_answer::<ReadAnswer>(label.as_bytes()), None);
}

#[test]
fn a_held_refusal_that_is_not_a_string_and_a_word_that_is_no_unicode_are_not_decoded() {
    let read = br#"{"request_id":"r-1","refusal":null,"outcome":"missing"}"#;
    assert_eq!(decode_answer::<ReadAnswer>(read), None);
    let find = br#"{"request_id":"r-1","refusal":1,"results":[],"sources":[]}"#;
    assert_eq!(decode_answer::<FindAnswer>(find), None);
    let bind = br#"{"request_id":"b-1","refusal":null,"version":1,"handle":"h","capabilities":[],"scope":{"workspace":"ws","principal":"p"}}"#;
    assert_eq!(decode_answer::<BindAnswer>(bind), None);
    let surrogate = br#"{"request_id":"r-1","outcome":"missing\ud800"}"#;
    assert_eq!(decode_answer::<ReadAnswer>(surrogate), None);
}

#[test]
fn the_debug_form_of_a_bound_answer_holds_no_handle_and_no_workspace_id() {
    let bound: BindAnswer = decoded(
        r#"{"request_id":"b-1","version":1,"handle":"handle-9c1f","capabilities":[{"source":"memory","operations":["find"]}],"scope":{"workspace":"ws-secret-7","principal":"p-1"}}"#,
    );
    let shown = format!("{bound:?} {bound:#?}");
    assert!(!shown.contains("handle-9c1f"), "{shown}");
    assert!(!shown.contains("ws-secret-7"), "{shown}");
    for kept in [
        "b-1",
        "version: 1",
        "memory",
        "p-1",
        "handle: redacted",
        "workspace: redacted",
    ] {
        assert!(shown.contains(kept), "{kept} in {shown}");
    }
    let refused: BindAnswer =
        decoded(r#"{"request_id":"b-2","refusal":"unsupported_version","versions":[1]}"#);
    let shown = format!("{refused:?}");
    assert!(
        shown.contains("UnsupportedVersion") && shown.contains("[1]"),
        "{shown}"
    );
}

#[test]
fn a_line_that_holds_a_refusal_reads_from_its_id_word_and_versions_alone() {
    let bound =
        r#""version":1,"handle":"h","capabilities":[],"scope":{"workspace":"ws","principal":"p"}"#;
    for line in [
        format!(r#"{{"request_id":"b-1","refusal":"unsupported_version","versions":[1],{bound}}}"#),
        format!(r#"{{{bound},"versions":[1],"refusal":"unsupported_version","request_id":"b-1"}}"#),
    ] {
        let refused: BindAnswer = decoded(&line);
        assert_eq!(
            refused,
            BindAnswer {
                request_id: Some("b-1".to_owned()),
                body: BindBody::Refused {
                    refusal: Refusal::UnsupportedVersion,
                    versions: Some(vec![1])
                }
            },
            "{line}"
        );
    }
    for versions in [
        r#"[1,"a"]"#,
        "[4294967296]",
        "[-1]",
        "[1.5]",
        "[[1]]",
        r#""1""#,
        r#"{"1":1}"#,
        "null",
    ] {
        let misshapen = format!(
            r#"{{"request_id":"b-1","refusal":"unsupported_version","versions":{versions},{bound}}}"#
        );
        assert_eq!(
            decode_answer(misshapen.as_bytes()),
            Some(BindAnswer {
                request_id: Some("b-1".to_owned()),
                body: BindBody::Refused {
                    refusal: Refusal::UnsupportedVersion,
                    versions: None
                }
            }),
            "{misshapen}"
        );
    }
    let find: FindAnswer =
        decoded(r#"{"request_id":"r-1","refusal":"malformed_request","results":[],"sources":[]}"#);
    assert_eq!(
        find.body,
        FindBody::Refused {
            refusal: Refusal::MalformedRequest
        }
    );
    let read: ReadAnswer =
        decoded(r#"{"request_id":"r-1","refusal":"malformed_request","outcome":"missing"}"#);
    assert_eq!(
        read.body,
        ReadBody::Refused {
            refusal: Refusal::MalformedRequest
        }
    );
}

#[test]
fn a_refusal_beside_a_whole_body_reads_as_a_refusal_in_either_order() {
    let bound =
        r#""version":1,"handle":"h","capabilities":[],"scope":{"workspace":"ws","principal":"p"}"#;
    for line in [
        format!(r#"{{"request_id":"b-1",{bound},"refusal":"daemon_unreachable"}}"#),
        format!(r#"{{"refusal":"daemon_unreachable","request_id":"b-1",{bound}}}"#),
    ] {
        let bind: BindAnswer = decoded(&line);
        assert_eq!(
            bind.body,
            BindBody::Refused {
                refusal: Refusal::DaemonUnreachable,
                versions: None
            },
            "{line}"
        );
    }
    let found: FindAnswer = decoded(
        r#"{"request_id":"r-1","results":[{"source":"memory","key":"k","revision":1}],"sources":[],"refusal":"malformed_request"}"#,
    );
    assert_eq!(
        found.body,
        FindBody::Refused {
            refusal: Refusal::MalformedRequest
        }
    );
    let read: ReadAnswer = decoded(
        r#"{"request_id":"r-1","outcome":"changed","key":"k","revision":2,"refusal":"malformed_request"}"#,
    );
    assert_eq!(
        read.body,
        ReadBody::Refused {
            refusal: Refusal::MalformedRequest
        }
    );
}

#[test]
fn a_request_id_that_is_not_a_string_makes_the_line_undecodable() {
    let bound =
        r#""version":1,"handle":"h","capabilities":[],"scope":{"workspace":"ws","principal":"p"}"#;
    let found = r#""results":[],"sources":[]"#;
    let missing = r#""outcome":"missing""#;
    for id in ["[]", "{}", "null", "7"] {
        let bind = format!(r#"{{"request_id":{id},{bound}}}"#);
        assert_eq!(decode_answer::<BindAnswer>(bind.as_bytes()), None, "{bind}");
        let find = format!(r#"{{"request_id":{id},{found}}}"#);
        assert_eq!(decode_answer::<FindAnswer>(find.as_bytes()), None, "{find}");
        let read = format!(r#"{{"request_id":{id},{missing}}}"#);
        assert_eq!(decode_answer::<ReadAnswer>(read.as_bytes()), None, "{read}");
        let reach = format!(r#"{{"request_id":{id},"outcome":"reached"}}"#);
        assert_eq!(
            decode_answer::<ReachAnswer>(reach.as_bytes()),
            None,
            "{reach}"
        );
        // The rule holds on a refusal as on any other answer.
        let refusal = format!(r#"{{"request_id":{id},"refusal":"malformed_request"}}"#);
        let line = refusal.as_bytes();
        assert_eq!(decode_answer::<BindAnswer>(line), None, "{refusal}");
        assert_eq!(decode_answer::<FindAnswer>(line), None, "{refusal}");
        assert_eq!(decode_answer::<ReadAnswer>(line), None, "{refusal}");
    }
    let bind = format!("{{{bound}}}");
    assert_eq!(decode_answer::<BindAnswer>(bind.as_bytes()), None, "{bind}");
    let find = format!("{{{found}}}");
    assert_eq!(decode_answer::<FindAnswer>(find.as_bytes()), None, "{find}");
    let read = format!("{{{missing}}}");
    assert_eq!(decode_answer::<ReadAnswer>(read.as_bytes()), None, "{read}");
    let anonymous = r#"{"refusal":"malformed_request"}"#;
    assert_eq!(decoded::<BindAnswer>(anonymous).request_id, None);
    assert_eq!(decoded::<FindAnswer>(anonymous).request_id, None);
    assert_eq!(decoded::<ReadAnswer>(anonymous).request_id, None);
}

#[test]
fn an_answer_line_reads_whatever_its_white_space_and_key_order_and_no_more_than_one_line() {
    let compact: ReadAnswer =
        decoded(r#"{"request_id":"r-1","outcome":"changed","key":"k","revision":2}"#);
    let spaced: ReadAnswer = decoded(
        " \t{ \"revision\" : 2 , \"key\" : \"k\" ,\t\"outcome\" : \"changed\" , \"request_id\" : \"r-1\" }\r\n",
    );
    assert_eq!(spaced, compact);
    let compact: FindAnswer = decoded(
        r#"{"request_id":"r-1","results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}"#,
    );
    let spaced: FindAnswer = decoded(
        r#" { "sources" : [ { "freshness" : "current" , "outcome" : "complete" , "source" : "memory" } ] , "results" : [ ] , "request_id" : "r-1" } "#,
    );
    assert_eq!(spaced, compact);
    let escaped: ReadAnswer =
        decoded(r#"{"request_id":"r-1","outcome":"changed","key":"first\nsecond","revision":2}"#);
    assert_eq!(
        escaped.body,
        ReadBody::Answered(ReadOutcome::Changed {
            key: "first\u{a}second".to_owned(),
            revision: 2,
        })
    );
    let line = r#"{"request_id":"r-1","outcome":"missing"}"#;
    for bad in [
        format!("{line}{line}"),
        format!("{line}x"),
        format!("{line}\n{line}"),
        line.replace(r#","outcome""#, ",\n\"outcome\""),
    ] {
        assert_eq!(decode_answer::<ReadAnswer>(bad.as_bytes()), None, "{bad:?}");
    }
    let mut invalid = br#"{"request_id":"r-1","outcome":"missing","later":"?"}"#.to_vec();
    let mark = invalid.iter().position(|byte| *byte == b'?').unwrap();
    invalid[mark] = 0xff;
    assert_eq!(decode_answer::<ReadAnswer>(&invalid), None);
}

/// The four operation words that version 2 names for a host to turn on, beside the operation each is.
const FOUR: [(&str, Operation); 4] = [
    ("capture", Operation::Capture),
    ("select", Operation::Select),
    ("summarize", Operation::Summarize),
    ("edit", Operation::Edit),
];

fn lacks(operation: Operation) -> Unsupported {
    let reason = UnsupportedReason::NeedsInference;
    Unsupported { operation, reason }
}

/// A bound answer whose `memory` lists `operations`, with `unsupported` as the text of that member behind its comma.
fn bound_line(version: u32, operations: &[&str], unsupported: &str) -> String {
    let operations = serde_json::to_string(operations).unwrap();
    format!(
        r#"{{"request_id":"b-1"{unsupported},"version":{version},"handle":"h","capabilities":[{{"source":"memory","operations":{operations}}}],"scope":{{"workspace":"ws","principal":"p"}}}}"#
    )
}

/// What a client written from release 1 alone keeps of a bound answer: it knows `find` and `read`, drops every other
/// operation word and ignores every member release 1 does not define. It reads the line's JSON and no type of the crate.
fn by_release_1(line: &str) -> Value {
    let answer: Value = serde_json::from_str(line).unwrap();
    let known = |word: &&Value| **word == "find" || **word == "read";
    let capabilities = answer["capabilities"].as_array().unwrap().iter();
    let capabilities = capabilities.map(|entry| {
        let operations = entry["operations"].as_array().unwrap().iter();
        json!([
            entry["source"],
            operations.filter(known).collect::<Vec<_>>(),
            entry["candidates"] == true
        ])
    });
    let capabilities: Vec<Value> = capabilities.collect();
    json!([
        answer["request_id"],
        answer["version"],
        answer["handle"],
        capabilities,
        answer["scope"]
    ])
}

/// The sixteen sets of the four words, each without `infer` and with it on the line. The entries of `unsupported` follow
/// the document's rule, stated here again. Rejects a decoder that drops or mistakes one of the words, or that takes
/// `infer` for an operation, and an encoder whose answer a client of release 1 reads otherwise than one with no word.
#[test]
fn each_set_of_the_four_words_decodes_to_itself_and_release_1s_rule_reads_it_as_no_word() {
    let today = by_release_1(&bound_line(2, &["find", "read"], ""));
    for (set, infers) in (0..16).flat_map(|set| [(set, false), (set, true)]) {
        let chosen = FOUR.iter().enumerate();
        let chosen = chosen.filter(|(place, _)| set >> place & 1 == 1);
        let chosen: Vec<_> = chosen.map(|(_, listed)| *listed).collect();
        let words = chosen.iter().map(|(word, _)| *word);
        let words: Vec<&str> = ["find", "read"].into_iter().chain(words).collect();
        let mut written = words.clone();
        written.extend(infers.then_some("infer"));
        let lacking = chosen.iter();
        let lacking =
            lacking.filter(|(word, _)| !infers && ["capture", "summarize"].contains(word));
        let (texts, lacked): (Vec<_>, Vec<_>) = lacking
            .map(|(word, operation)| {
                let text = format!(r#"{{"operation":"{word}","reason":"needs_inference"}}"#);
                (text, lacks(*operation))
            })
            .unzip();
        let member = format!(r#","unsupported":[{}]"#, texts.join(","));
        let member = if texts.is_empty() { "" } else { &member };
        let line = bound_line(2, &written, member);
        let answer: BindAnswer = decoded(&line);
        let BindBody::Bound {
            capabilities,
            unsupported,
            ..
        } = &answer.body
        else {
            panic!("{line} is bound")
        };
        let operations = chosen.iter().map(|(_, operation)| *operation);
        let operations: Vec<_> = [Operation::Find, Operation::Read]
            .into_iter()
            .chain(operations)
            .collect();
        assert_eq!(capabilities[0].operations, operations, "{line}");
        assert_eq!(*unsupported, lacked, "{line}");
        // The words the crate knows encode back as they came, and `infer` does not.
        let encoded = serde_json::to_value(&answer).unwrap();
        let expected: Value = serde_json::from_str(&bound_line(2, &words, member)).unwrap();
        assert_eq!(encoded, expected, "{line}");
        assert_eq!(by_release_1(&encoded.to_string()), today, "{line}");
    }
}

/// Rejects a decoder that fails the line or drops the binding or the entry for a reason it does not know, that lets one
/// ill-formed entry take another with it, that reads the member on a line of version 1, or that loses it where it stands
/// ahead of the version.
#[test]
fn an_unknown_reason_keeps_its_entry_and_an_ill_formed_entry_is_dropped_alone() {
    let known = r#"{"operation":"capture","reason":"needs_inference"}"#;
    let unknown = |operation| Unsupported {
        operation,
        reason: UnsupportedReason::Unrecognized,
    };
    let unsupported = |version, written: &str| {
        let words = ["find", "capture", "summarize"];
        let line = bound_line(version, &words, &format!(r#","unsupported":{written}"#));
        match decode_answer::<BindAnswer>(line.as_bytes())?.body {
            BindBody::Bound {
                capabilities,
                unsupported,
                ..
            } => {
                assert_eq!(capabilities[0].operations.len(), 3, "{line}");
                Some(unsupported)
            }
            body => panic!("{line} decodes as {body:?}"),
        }
    };
    let capture = lacks(Operation::Capture);
    let long = "later_".repeat(11);
    let rows = [
        (format!("[{known}]"), vec![capture]),
        ("[]".to_owned(), vec![]),
        (
            format!(r#"[{{"operation":"summarize","reason":"over_quota","since":3}},{known}]"#),
            vec![unknown(Operation::Summarize), capture],
        ),
        (
            format!(r#"[{{"operation":"edit","reason":"{long}"}}]"#),
            vec![unknown(Operation::Edit)],
        ),
        // A value that is no list is no value of the member, which a binding may lack.
        ("null".to_owned(), vec![]),
        (known.to_owned(), vec![]),
        (r#""capture""#.to_owned(), vec![]),
    ];
    let dropped = [
        "7",
        "null",
        r#""capture""#,
        r#"["capture","needs_inference"]"#,
        "{}",
        r#"{"operation":"summarize"}"#,
        r#"{"reason":"needs_inference"}"#,
        r#"{"operation":7,"reason":"needs_inference"}"#,
        r#"{"operation":"summarize","reason":null}"#,
        r#"{"operation":{"summarize":null},"reason":"needs_inference"}"#,
        r#"{"operation":"infer","reason":"needs_inference"}"#,
        r#"{"operation":"erase","reason":"needs_inference"}"#,
    ];
    let dropped = dropped.map(|entry| (format!("[{entry},{known}]"), vec![capture]));
    for (written, expected) in rows.into_iter().chain(dropped) {
        assert_eq!(unsupported(2, &written), Some(expected), "{written}");
        for version in [1, 3] {
            assert_eq!(
                unsupported(version, &written),
                Some(vec![]),
                "{version}, {written}"
            );
        }
    }
    for written in [
        r#"[{"operation":"capture","operation":"capture","reason":"needs_inference"}]"#.to_owned(),
        r#"[{"operation":"capture","reason":"\ud800"}]"#.to_owned(),
        format!(r#"[{known}],"unsupported":[{known}]"#),
    ] {
        assert_eq!(unsupported(2, &written), None, "{written}");
    }
    // The derive, which is no step of the decoder, reads the member under every version and by the same rule.
    let line = bound_line(1, &["capture"], &format!(r#","unsupported":[7,{known}]"#));
    let BindBody::Bound {
        unsupported: derived,
        ..
    } = serde_json::from_str::<BindAnswer>(&line).unwrap().body
    else {
        panic!("{line} is bound")
    };
    assert_eq!(derived, [capture]);
    // On a line of version 1 what stands inside the member is passed over, as an unknown member's value is.
    for inside in [r#""operation":"\ud800""#, r#""reason":1,"reason":2"#] {
        assert_eq!(
            unsupported(1, &format!("[{{{inside}}}]")),
            Some(vec![]),
            "{inside}"
        );
    }
    // A repeat is one of a defined member under version 2 alone, on whichever side of the version it stands.
    let twice = format!(r#","unsupported":[{known}],"unsupported":[{known}]"#);
    for version in [1, 2, 3] {
        let ahead = bound_line(version, &["capture"], &twice);
        let behind = bound_line(version, &["capture"], "")
            .replace(r#","scope""#, &format!(r#"{twice},"scope""#));
        for line in [ahead, behind] {
            let plain = decode_answer(bound_line(version, &["capture"], "").as_bytes());
            let expected: Option<BindAnswer> = plain.filter(|_| version != 2);
            assert_eq!(decode_answer(line.as_bytes()), expected, "{line}");
        }
    }
    let last = bound_line(2, &["capture"], "").replace(
        r#","scope""#,
        &format!(r#","unsupported":[{known}],"scope""#),
    );
    let first = bound_line(2, &["capture"], &format!(r#","unsupported":[{known}]"#));
    assert_ne!(last, first);
    assert_eq!(decoded::<BindAnswer>(&last), decoded(&first));
}

#[test]
fn every_member_a_provider_encodes_decodes_back() {
    let bound = BindAnswer {
        request_id: Some("b-1".to_owned()),
        body: BindBody::Bound {
            version: 2,
            handle: "h".to_owned(),
            capabilities: vec![Capability {
                source: "notes".to_owned(),
                operations: vec![Operation::Find, Operation::Read, Operation::Summarize],
                candidates: true,
                retention: Some(Retention::Reference),
            }],
            unsupported: vec![lacks(Operation::Summarize)],
            scope: BindingScope {
                workspace: "ws".to_owned(),
                principal: "p".to_owned(),
            },
        },
    };
    let refused = BindAnswer {
        request_id: Some("b-2".to_owned()),
        body: BindBody::Refused {
            refusal: Refusal::UnsupportedVersion,
            versions: Some(vec![1]),
        },
    };
    for answer in [bound, refused] {
        let line = serde_json::to_string(&answer).unwrap();
        assert_eq!(decode_answer(line.as_bytes()), Some(answer), "{line}");
    }
    let found = FindAnswer {
        request_id: Some("r-1".to_owned()),
        body: FindBody::Found {
            results: vec![FindResult {
                source: "memory".to_owned(),
                key: "k".to_owned(),
                revision: 4,
                label: Some(Label::Outdated),
                provenance: None,
            }],
            sources: vec![SourceReport {
                source: "memory".to_owned(),
                coverage: Coverage::Partial {
                    gap: Gap::ReadInterrupted,
                    freshness: Freshness::Stale,
                },
                waiting: None,
            }],
        },
    };
    let line = serde_json::to_string(&found).unwrap();
    assert_eq!(decode_answer(line.as_bytes()), Some(found), "{line}");
    let content = ReadAnswer {
        request_id: Some("r-2".to_owned()),
        body: ReadBody::Answered(ReadOutcome::Content {
            revision: 4,
            content: MemoryContent {
                category: "c".to_owned(),
                summary: "s".to_owned(),
                rationale: "r".to_owned(),
            },
            provenance: Provenance {
                source_kind: "k".to_owned(),
                lineage: "l".to_owned(),
                label: Some(Label::Inferred),
                scope: Scope::Workspace,
                author: None,
                applies_to: None,
            },
        }),
        waiting: None,
    };
    let changed = ReadAnswer {
        request_id: Some("r-3".to_owned()),
        body: ReadBody::Answered(ReadOutcome::Changed {
            key: "k2".to_owned(),
            revision: 5,
        }),
        waiting: None,
    };
    let read_refused = ReadAnswer {
        request_id: Some("r-4".to_owned()),
        body: ReadBody::Refused {
            refusal: Refusal::MalformedRequest,
        },
        waiting: None,
    };
    for answer in [content, changed, read_refused] {
        let line = serde_json::to_string(&answer).unwrap();
        assert_eq!(decode_answer(line.as_bytes()), Some(answer), "{line}");
    }
    let find_refused = FindAnswer {
        request_id: Some("r-5".to_owned()),
        body: FindBody::Refused {
            refusal: Refusal::MalformedRequest,
        },
    };
    let line = serde_json::to_string(&find_refused).unwrap();
    assert_eq!(decode_answer(line.as_bytes()), Some(find_refused), "{line}");
}

#[test]
fn a_member_no_outcome_carries_and_a_bad_capability_entry_leave_the_answer_as_without_them() {
    let denied =
        r#"{"request_id":"r-1","results":[],"sources":[{"source":"memory","outcome":"denied"}]}"#;
    let with_gap = denied.replace(r#""denied""#, r#""denied","gap":null"#);
    assert_eq!(
        decoded::<FindAnswer>(&with_gap),
        decoded::<FindAnswer>(denied)
    );
    let with_freshness = denied.replace(r#""denied""#, r#""denied","freshness":null"#);
    assert_eq!(
        decoded::<FindAnswer>(&with_freshness),
        decoded::<FindAnswer>(denied)
    );
    let missing = r#"{"request_id":"r-1","outcome":"missing"}"#;
    // A key and a text of the content that are no strings are weighed only where the outcome carries them.
    for extra in [r#""key":null"#, r#""content":{"summary":null}"#] {
        let with_extra = missing.replace(r#""missing""#, &format!(r#""missing",{extra}"#));
        assert_eq!(
            decoded::<ReadAnswer>(&with_extra),
            decoded::<ReadAnswer>(missing),
            "{with_extra}"
        );
    }
    let with_scope = missing.replace(r#""missing""#, r#""missing","provenance":{"scope":null}"#);
    assert_eq!(
        decoded::<ReadAnswer>(&with_scope),
        decoded::<ReadAnswer>(missing)
    );
    // A label that is no string is weighed only where the answer reads the label.
    let with_label = missing.replace(r#""missing""#, r#""missing","provenance":{"label":null}"#);
    assert_eq!(
        decoded::<ReadAnswer>(&with_label),
        decoded::<ReadAnswer>(missing)
    );
    let bound: BindAnswer = decoded(
        r#"{"request_id":"b-1","version":1,"handle":"h","capabilities":[{"source":"a","operations":["find"],"candidates":null},{"source":"b","operations":{}},{"source":"memory","operations":["read"]}],"scope":{"workspace":"ws","principal":"p"}}"#,
    );
    assert_eq!(
        capabilities(bound),
        vec![Capability {
            source: "memory".to_owned(),
            operations: vec![Operation::Read],
            candidates: false,
            retention: None,
        }]
    );
}

#[test]
fn an_escape_of_an_unpaired_surrogate_is_read_only_where_the_client_reads_it() {
    let template = r#"{"request_id":"r-1","outcome":"missing",EXTRA}"#;
    let direct = template.replace("EXTRA", r#""later\ud800":1"#);
    assert_eq!(decode_answer::<ReadAnswer>(direct.as_bytes()), None);
    let nested = template.replace("EXTRA", r#""later":{"name\ud800":"\udc00"}"#);
    assert_eq!(read_outcome(decoded(&nested)), ReadOutcome::Missing);
    let paired: ReadAnswer =
        decoded(r#"{"request_id":"r-1","outcome":"changed","key":"\ud83d\ude00","revision":1}"#);
    assert_eq!(
        read_outcome(paired),
        ReadOutcome::Changed {
            key: "\u{1f600}".to_owned(),
            revision: 1
        }
    );
    let operation = r#"{"request_id":"b-1","version":1,"handle":"h","capabilities":[{"source":"memory","operations":["f\ud800","read"]}],"scope":{"workspace":"ws","principal":"p"}}"#;
    assert_eq!(decode_answer::<BindAnswer>(operation.as_bytes()), None);
}

#[test]
fn an_answer_that_lacks_a_member_its_body_requires_is_not_decoded() {
    let bound = r#"{"request_id":"b-1","version":1,"handle":"h","capabilities":[],"scope":{"workspace":"ws","principal":"p"}}"#;
    decoded::<BindAnswer>(bound);
    for path in [
        "/version",
        "/handle",
        "/capabilities",
        "/scope",
        "/scope/workspace",
        "/scope/principal",
    ] {
        let line = without(bound, path);
        assert_eq!(decode_answer::<BindAnswer>(line.as_bytes()), None, "{line}");
    }
    let found = r#"{"request_id":"r-1","results":[{"source":"memory","key":"k","revision":1}],"sources":[{"source":"memory","outcome":"denied"}]}"#;
    decoded::<FindAnswer>(found);
    for path in [
        "/results",
        "/sources",
        "/results/0/source",
        "/results/0/key",
        "/results/0/revision",
        "/sources/0/source",
        "/sources/0/outcome",
    ] {
        let line = without(found, path);
        assert_eq!(decode_answer::<FindAnswer>(line.as_bytes()), None, "{line}");
    }
    // A list member that holds a value of another kind holds no value, as one left out: a decoder that reads it
    // as an empty list answers a Find that found nothing. The line of two empty lists is the control.
    decoded::<FindAnswer>(r#"{"request_id":"r-1","results":[],"sources":[]}"#);
    for (results, sources) in [
        ("null", "[]"),
        ("{}", "[]"),
        ("[]", "null"),
        ("[]", r#""memory""#),
    ] {
        let line = format!(r#"{{"request_id":"r-1","results":{results},"sources":{sources}}}"#);
        assert_eq!(decode_answer::<FindAnswer>(line.as_bytes()), None, "{line}");
    }
    let content = r#"{"request_id":"r-1","outcome":"content","revision":1,"content":{"category":"c","summary":"s","rationale":"r"},"provenance":{"source_kind":"k","lineage":"l","scope":"workspace"}}"#;
    let changed = r#"{"request_id":"r-1","outcome":"changed","key":"k","revision":2}"#;
    for (answer, paths) in [
        (
            content,
            &[
                "/outcome",
                "/revision",
                "/content",
                "/provenance",
                "/content/category",
                "/content/summary",
                "/content/rationale",
                "/provenance/source_kind",
                "/provenance/lineage",
                "/provenance/scope",
            ][..],
        ),
        (changed, &["/outcome", "/key", "/revision"][..]),
    ] {
        decoded::<ReadAnswer>(answer);
        for path in paths {
            let line = without(answer, path);
            assert_eq!(decode_answer::<ReadAnswer>(line.as_bytes()), None, "{line}");
        }
    }
}

#[test]
fn a_refusal_is_read_whatever_the_members_it_does_not_read_hold() {
    // Each fragment is ill-formed in a way that makes a line without `refusal` undecodable.
    let passed_over = [
        r#""handle":"h","handle":"h2""#,
        r#""handle":"\ud800""#,
        r#""capabilities":[{"source":"a","source":"b","operations":[]}]"#,
        r#""scope":{"workspace\ud800":"ws"}"#,
        r#""results":[{"key":"\udc00"}],"results":[]"#,
        r#""results":[{"key\ud800":"k"}]"#,
        r#""content":{"summary":"s","summary":"t"}"#,
        r#""content":{"summary\ud800":"s"}"#,
        r#""outcome":"missing\ud800""#,
    ];
    for fragment in passed_over {
        for line in [
            format!(r#"{{"request_id":"r-1","refusal":"malformed_request",{fragment}}}"#),
            format!(r#"{{{fragment},"refusal":"malformed_request","request_id":"r-1"}}"#),
        ] {
            let word = Refusal::MalformedRequest;
            let bind: BindAnswer = decoded(&line);
            assert_eq!(
                bind.body,
                BindBody::Refused {
                    refusal: word,
                    versions: None
                },
                "{line}"
            );
            let find: FindAnswer = decoded(&line);
            assert_eq!(find.body, FindBody::Refused { refusal: word }, "{line}");
            let read: ReadAnswer = decoded(&line);
            assert_eq!(read.body, ReadBody::Refused { refusal: word }, "{line}");
            for id in [bind.request_id, find.request_id, read.request_id] {
                assert_eq!(id.as_deref(), Some("r-1"), "{line}");
            }
        }
    }
    // The three members a refusal is read from keep the rules of defined members, and so does every member name, on
    // a refusal of every operation: each line is undecodable as Bind's, Find's and Read's answer alike.
    for line in [
        r#"{"request_id":"b-1","refusal":"already_bound","refusal":"already_bound"}"#,
        r#"{"request_id":"b-1","request_id":"b-1","refusal":"already_bound"}"#,
        r#"{"request_id":"b-1","refusal":"unsupported_version","versions":[1],"versions":[1]}"#,
        r#"{"request_id":"r-1","refusal":"malformed_request","refusal":"malformed_request"}"#,
        r#"{"request_id":"r-1","request_id":"r-1","refusal":"malformed_request"}"#,
        r#"{"request_id":"r-1","refusal":"malformed_request","versions":[1],"versions":[1]}"#,
        r#"{"request_id":"b-1","refusal":"already_bound","later\ud800":1}"#,
        r#"{"request_id":"b-1","refusal":"already_bound\ud800"}"#,
    ] {
        assert_eq!(decode_answer::<BindAnswer>(line.as_bytes()), None, "{line}");
        assert_eq!(decode_answer::<FindAnswer>(line.as_bytes()), None, "{line}");
        assert_eq!(decode_answer::<ReadAnswer>(line.as_bytes()), None, "{line}");
    }
    // Each of those lines, its member given once, is a refusal of every operation: the control.
    for line in [
        r#"{"request_id":"r-1","refusal":"malformed_request","versions":[1]}"#,
        r#"{"request_id":"r-1","refusal":"malformed_request","later":1}"#,
    ] {
        let word = Refusal::MalformedRequest;
        let find: FindAnswer = decoded(line);
        assert_eq!(find.body, FindBody::Refused { refusal: word }, "{line}");
        let read: ReadAnswer = decoded(line);
        assert_eq!(read.body, ReadBody::Refused { refusal: word }, "{line}");
        let bind: BindAnswer = decoded(line);
        assert!(
            matches!(bind.body, BindBody::Refused { refusal, .. } if refusal == word),
            "{line}"
        );
    }
    // A line with no `refusal` that holds a defined member twice stays undecodable.
    let twice = r#"{"request_id":"b-1","version":1,"handle":"h","handle":"h","capabilities":[],"scope":{"workspace":"ws","principal":"p"}}"#;
    assert_eq!(decode_answer::<BindAnswer>(twice.as_bytes()), None);
}

#[test]
fn a_version_or_a_revision_that_is_no_integer_of_its_width_is_no_value() {
    // A decoder that reads a number through a double takes `1.0`, `1e0`, `1e1` and `-0` as integers, and one whose
    // cast saturates takes a number one past the width, which a double holds exactly, as the largest of the width.
    // `1e400` has a number's form, which is all the decoder checks of it, and its text parses as no integer of the
    // width, so it is no value; a decoder that reads such a number as the largest integer takes it.
    let bound = |version: &str| {
        format!(
            r#"{{"request_id":"b-1","version":{version},"handle":"h","capabilities":[],"scope":{{"workspace":"ws","principal":"p"}}}}"#
        )
    };
    let changed = |revision: &str| {
        format!(r#"{{"request_id":"r-1","outcome":"changed","key":"k","revision":{revision}}}"#)
    };
    let result = |revision: &str| {
        format!(
            r#"{{"request_id":"r-1","results":[{{"source":"memory","key":"k","revision":{revision}}}],"sources":[]}}"#
        )
    };
    // The control: each line decodes with the integer 1, and a revision also at 2^53-1, the largest the contract
    // defines, which a decoder of a narrower width refuses; so only the number makes a row undecodable.
    assert!(matches!(
        decoded::<BindAnswer>(&bound("1")).body,
        BindBody::Bound { version: 1, .. }
    ));
    for revision in [1, 9_007_199_254_740_991_u64] {
        assert_eq!(
            read_outcome(decoded(&changed(&revision.to_string()))),
            ReadOutcome::Changed {
                key: "k".to_owned(),
                revision
            }
        );
        assert!(matches!(
            decoded::<FindAnswer>(&result(&revision.to_string())).body,
            FindBody::Found { ref results, .. } if results.len() == 1 && results[0].revision == revision
        ));
    }
    for version in ["1.0", "1e0", "-0", "4294967296"] {
        let line = bound(version);
        assert_eq!(decode_answer::<BindAnswer>(line.as_bytes()), None, "{line}");
    }
    for revision in ["1.0", "1e1", "-0", "18446744073709551616", "1e400"] {
        let changed = changed(revision);
        assert_eq!(
            decode_answer::<ReadAnswer>(changed.as_bytes()),
            None,
            "{changed}"
        );
        let result = result(revision);
        assert_eq!(
            decode_answer::<FindAnswer>(result.as_bytes()),
            None,
            "{result}"
        );
    }
    // An outcome that carries no revision is delivered beside a revision past every width.
    let missing: ReadAnswer =
        decoded(r#"{"request_id":"r-1","outcome":"missing","revision":1e400}"#);
    assert_eq!(read_outcome(missing), ReadOutcome::Missing);
}

#[test]
fn a_string_where_a_number_or_a_boolean_is_defined_is_no_value_whatever_it_holds() {
    // A string that spells a number or a boolean is no more a value than any other.
    for text in ["x", "1", "true", r"\ud800"] {
        let refused: BindAnswer = decoded(&format!(
            r#"{{"request_id":"b-1","refusal":"unsupported_version","versions":[1,"{text}"]}}"#
        ));
        assert_eq!(
            refused,
            BindAnswer {
                request_id: Some("b-1".to_owned()),
                body: BindBody::Refused {
                    refusal: Refusal::UnsupportedVersion,
                    versions: None
                }
            },
            "{text}"
        );
        // The same holds of a refusal that yielded no request id.
        let anonymous: BindAnswer = decoded(&format!(
            r#"{{"refusal":"unsupported_version","versions":["{text}"]}}"#
        ));
        assert_eq!(
            anonymous,
            BindAnswer {
                request_id: None,
                body: BindBody::Refused {
                    refusal: Refusal::UnsupportedVersion,
                    versions: None
                }
            },
            "{text}"
        );
        // The capability whose `candidates` is a string is dropped, and the line reads as without it.
        let bound: BindAnswer = decoded(&format!(
            r#"{{"request_id":"b-1","version":1,"handle":"h","capabilities":[{{"source":"a","operations":["find"],"candidates":"{text}"}},{{"source":"memory","operations":["read"]}}],"scope":{{"workspace":"ws","principal":"p"}}}}"#
        ));
        assert_eq!(
            capabilities(bound),
            vec![Capability {
                source: "memory".to_owned(),
                operations: vec![Operation::Read],
                candidates: false,
                retention: None,
            }],
            "{text}"
        );
        // An outcome that carries no revision is delivered; one that needs the revision is not.
        let missing: ReadAnswer = decoded(&format!(
            r#"{{"request_id":"r-1","outcome":"missing","revision":"{text}"}}"#
        ));
        assert_eq!(read_outcome(missing), ReadOutcome::Missing, "{text}");
        let changed =
            format!(r#"{{"request_id":"r-1","outcome":"changed","key":"k","revision":"{text}"}}"#);
        assert_eq!(
            decode_answer::<ReadAnswer>(changed.as_bytes()),
            None,
            "{changed}"
        );
        let result = format!(
            r#"{{"request_id":"r-1","results":[{{"source":"memory","key":"k","revision":"{text}"}}],"sources":[]}}"#
        );
        assert_eq!(
            decode_answer::<FindAnswer>(result.as_bytes()),
            None,
            "{result}"
        );
        let version = format!(
            r#"{{"request_id":"b-1","version":"{text}","handle":"h","capabilities":[],"scope":{{"workspace":"ws","principal":"p"}}}}"#
        );
        assert_eq!(
            decode_answer::<BindAnswer>(version.as_bytes()),
            None,
            "{version}"
        );
    }
}

#[test]
fn an_object_or_a_list_where_a_number_or_a_boolean_is_defined_is_no_value() {
    // Each holds a surrogate outside a pair in a member name, which makes a line undecodable wherever the value is
    // read; at a plain member, and as an entry of a list of plain members, it reads as `null` and its interior is
    // passed over unread.
    for value in [r#"{"a\ud800":1}"#, r#"[{"a\udc00":1}]"#] {
        let missing: ReadAnswer = decoded(&format!(
            r#"{{"request_id":"r-1","outcome":"missing","revision":{value}}}"#
        ));
        assert_eq!(read_outcome(missing), ReadOutcome::Missing, "{value}");
        let refused: BindAnswer = decoded(&format!(
            r#"{{"request_id":"b-1","refusal":"unsupported_version","versions":[1,{value}]}}"#
        ));
        assert!(
            matches!(refused.body, BindBody::Refused { versions: None, .. }),
            "{value}"
        );
    }
}

const BOUND: &str = r#"{"request_id":"b-1","version":1,"handle":"h","capabilities":[{"source":"memory","operations":["find"]}],"scope":{"workspace":"w","principal":"p"}}"#;
const REFUSED: &str = r#"{"request_id":"b-1","refusal":"unsupported_version","versions":[1]}"#;
const FOUND: &str = r#"{"request_id":"r-1","results":[{"source":"memory","key":"k","revision":1}],"sources":[{"source":"notes","outcome":"denied"}]}"#;
const CONTENT: &str = r#"{"request_id":"r-1","outcome":"content","revision":1,"content":{"category":"c","summary":"s","rationale":"r"},"provenance":{"source_kind":"k","lineage":"l","scope":"workspace"}}"#;
const CHANGED: &str = r#"{"request_id":"r-1","outcome":"changed","key":"k","revision":1}"#;
const MISSING: &str = r#"{"request_id":"r-1","outcome":"missing"}"#;
const REACHED: &str = r#"{"request_id":"h-1","outcome":"reached"}"#;
const WRITTEN: &str = r#"{"request_id":"w-1","outcome":"written","key":"k","revision":1}"#;
const MOVED: &str = r#"{"request_id":"w-1","outcome":"changed","key":"k","revision":1}"#;
const DENIED: &str = r#"{"request_id":"w-1","outcome":"denied"}"#;
const GONE: &str = r#"{"request_id":"w-1","outcome":"missing"}"#;

fn reading<T: Serialize + Answer>(line: &str) -> Option<Value> {
    let answer: T = decode_answer(line.as_bytes())?;
    Some(serde_json::to_value(answer).unwrap())
}

/// Checks that `base`, with `written` in the place of `member`, reads as `base` does with the text of `verdict` in
/// that place, or that it does not decode where there is none.
fn reads(base: &str, member: &str, written: &str, verdict: Option<&str>) {
    assert!(base.contains(member), "{base} holds {member}");
    let line = base.replacen(member, written, 1);
    let read = match base {
        BOUND | REFUSED => reading::<BindAnswer>(&line),
        FOUND => reading::<FindAnswer>(&line),
        REACHED => reading::<ReachAnswer>(&line),
        WRITTEN | MOVED | DENIED | GONE => reading::<WriteAnswer>(&line),
        _ => reading::<ReadAnswer>(&line),
    };
    let expected = verdict.map(|text| {
        let line = base.replacen(member, text, 1);
        serde_json::from_str::<Value>(&line).unwrap()
    });
    let shown: String = line.chars().take(400).collect();
    assert!(read == expected, "{shown} of {} bytes", line.len());
}

fn inside(base: &str, member: &str, written: &str) {
    reads(base, member, written, Some(written));
}

fn outside(base: &str, member: &str, written: &str) {
    reads(base, member, written, None);
}

/// The verdicts are worked by hand from the tables of `docs/portable-contract.md` and from its section on evolution:
/// each bound at its last value inside and its first outside, a member under an outcome that does not carry it, and
/// a capability entry that is dropped. Rejects a decoder that leaves out one of the bounds, is off by one at either
/// end, counts characters or a text's escapes in place of its decoded bytes, or holds a member it does not weigh to
/// its bound; one that keeps a capability of an ill-formed source, or fails its line, or takes a name of 64 bytes for
/// none where an escape spells one of its letters; one that gives an empty or a truncated `versions`; and one that
/// passes over a dropped entry or such a member with no rule on its text and repeats, or that reads a value of another
/// type there.
#[test]
fn each_line_reads_as_the_contracts_tables_and_its_rules_on_members_give_it() {
    let text = |bytes: usize| "\u{e9}".repeat(bytes / 2) + &"x".repeat(bytes % 2);
    for (base, name, value, fewest, most) in [
        (BOUND, "handle", "h", 1, 128),
        (BOUND, "workspace", "w", 1, 256),
        (BOUND, "principal", "p", 1, 256),
        (FOUND, "key", "k", 1, 512),
        (CHANGED, "key", "k", 1, 512),
        (WRITTEN, "key", "k", 1, 512),
        (MOVED, "key", "k", 1, 512),
        (CONTENT, "category", "c", 0, 524_288),
        (CONTENT, "summary", "s", 0, 524_288),
        (CONTENT, "rationale", "r", 0, 524_288),
        (CONTENT, "source_kind", "k", 0, 4_096),
        (CONTENT, "lineage", "l", 0, 4_096),
    ] {
        let member = format!(r#""{name}":"{value}""#);
        let written = |bytes| format!(r#""{name}":"{}""#, text(bytes));
        inside(base, &member, &written(fewest));
        inside(base, &member, &written(most));
        outside(base, &member, &written(most + 1));
        if fewest > 0 {
            outside(base, &member, &written(fewest - 1));
        }
    }
    let escaped = |count| format!(r#""key":"{}""#, r"\u00e9".repeat(count));
    inside(CHANGED, r#""key":"k""#, &escaped(256));
    outside(CHANGED, r#""key":"k""#, &escaped(257));
    for base in [FOUND, CONTENT, CHANGED, WRITTEN, MOVED] {
        for revision in ["0", "9007199254740991"] {
            let written = format!(r#""revision":{revision}"#);
            inside(base, r#""revision":1"#, &written);
        }
        for revision in ["9007199254740992", "18446744073709551615"] {
            let written = format!(r#""revision":{revision}"#);
            outside(base, r#""revision":1"#, &written);
        }
    }
    let longest = "a".repeat(64);
    for (name, well_formed) in [
        ("a", true),
        ("a_0", true),
        (&*longest, true),
        // A first letter written as an escape counts for its one decoded byte.
        (&*format!(r"\u0061{}", &longest[1..]), true),
        ("", false),
        (&*format!("{longest}a"), false),
        (&*format!(r"\u0061{longest}"), false),
        ("Memory", false),
        ("a-b", false),
        ("\u{e9}", false),
    ] {
        for source in [r#""source":"memory""#, r#""source":"notes""#] {
            let written = format!(r#""source":"{name}""#);
            let verdict = well_formed.then_some(&*written);
            reads(FOUND, source, &written, verdict);
        }
        let entry = format!(r#"[{{"source":"{name}","operations":["find"]}}]"#);
        let kept = if well_formed { &*entry } else { "[]" };
        let capabilities = r#"[{"source":"memory","operations":["find"]}]"#;
        reads(BOUND, capabilities, &entry, Some(kept));
    }
    let versions = |count| format!(r#","versions":[{}]"#, vec!["7"; count].join(","));
    let held = r#","versions":[1]"#;
    inside(REFUSED, held, &versions(16));
    inside(REFUSED, held, r#","versions":[0,4294967295]"#);
    for none in [
        versions(0),
        versions(17),
        r#","versions":[1,4294967296]"#.to_owned(),
    ] {
        reads(REFUSED, held, &none, Some(""));
    }

    // Beside `missing`, which carries none of them: the bounds go unweighed, and a value of the defined type keeps
    // the rules on text and on a member that appears twice, inside the object too.
    let missing = r#""outcome":"missing""#;
    let long = text(4_097);
    for (beside, passed_over) in [
        (r#""key":"""#, true),
        (r#""revision":9007199254740992"#, true),
        (&*format!(r#""provenance":{{"lineage":"{long}"}}"#), true),
        (r#""content":["\ud800"]"#, true),
        (r#""content":"\ud800""#, true),
        (r#""content":[{"summary":"a","summary":"b"}]"#, true),
        (r#""content":{"later":"\ud800","later":["\ud800"]}"#, true),
        (r#""revision":"\ud800""#, true),
        (r#""content":{"summary":"\ud800"}"#, false),
        (r#""content":{"summary":"a","summary":"b"}"#, false),
        (r#""content":{"summary":7,"summary":7}"#, false),
        (r#""provenance":{"label":"\ud800"}"#, false),
        (r#""provenance":{"a\ud800":1}"#, false),
    ] {
        let written = format!("{missing},{beside}");
        let verdict = passed_over.then_some(missing);
        reads(MISSING, missing, &written, verdict);
    }
    for (base, outcome) in [(DENIED, r#""outcome":"denied""#), (GONE, missing)] {
        for beside in [r#""key":"""#, r#""revision":9007199254740992"#] {
            reads(base, outcome, &format!("{outcome},{beside}"), Some(outcome));
        }
    }
    // Ahead of a whole capability: a dropped entry leaves the line as it reads without it.
    let whole = r#"[{"source":"memory""#;
    for (entry, dropped) in [
        (r#"{"source":"a"}"#, true),
        (r#"{"source":"a","later":"\ud800"}"#, true),
        (r#""\ud800""#, true),
        (r#"["\ud800"]"#, true),
        (r#"{"source":"a","source":"a"}"#, false),
        (r#"{"source":7,"operations":[],"operations":[]}"#, false),
        (r#"{"source":"\ud800"}"#, false),
        (r#"{"operations":["\ud800"]}"#, false),
        (r#"{"a\ud800":1}"#, false),
    ] {
        let written = format!(r#"[{entry},{{"source":"memory""#);
        reads(BOUND, whole, &written, dropped.then_some(whole));
    }
    // Bounds that rest on the request: an id of no byte or of 129 decodes and is kept, for each reader of one, and so
    // does a found answer of more results than any limit.
    for (base, id) in [
        (BOUND, "b-1"),
        (REFUSED, "b-1"),
        (FOUND, "r-1"),
        (MISSING, "r-1"),
        (REACHED, "h-1"),
        (WRITTEN, "w-1"),
    ] {
        for bytes in [0, 129] {
            let written = format!(r#""request_id":"{}""#, text(bytes));
            inside(base, &format!(r#""request_id":"{id}""#), &written);
        }
    }
    let result = r#"{"source":"memory","key":"k","revision":1}"#;
    inside(FOUND, result, &vec![result; 33].join(","));
    // An unknown word keeps its fallback past the length of a name.
    let label = format!(r#""scope":"workspace","label":"{}""#, "x".repeat(65));
    let disputed = Some(r#""scope":"workspace","label":"disputed""#);
    reads(CONTENT, r#""scope":"workspace""#, &label, disputed);
}

/// A `waiting` beside a searched source and beside `content` reads as the word it holds, and each value of another form,
/// like a word that this crate does not know, as `unknown`. It is never `none`, by which a host would take a decision for
/// settled, and no such value costs the answer. An absent one stays absent, as from a build that knows no such member.
/// Beside another outcome it is not read, and one that stands twice leaves no answer.
#[test]
fn a_waiting_reads_as_its_word_and_as_unknown_where_it_holds_none() {
    let find = |rest: &str| {
        format!(r#"{{"request_id":"r-1","results":[],"sources":[{{"source":"memory",{rest}}}]}}"#)
    };
    let content = r#""outcome":"content","revision":1,"content":{"category":"c","summary":"s","rationale":""},"provenance":{"source_kind":"user","lineage":"l","scope":"workspace"}"#;
    let read = |rest: &str| format!(r#"{{"request_id":"r-1",{rest}}}"#);
    let of_find = |line: &str| match decoded::<FindAnswer>(line).body {
        FindBody::Found { sources, .. } => sources[0].waiting,
        body => panic!("{body:?}"),
    };
    let of_read = |line: &str| decoded::<ReadAnswer>(line).waiting;
    let searched = [
        r#""outcome":"complete","freshness":"current""#,
        r#""outcome":"partial","gap":"deadline","freshness":"stale""#,
    ];
    #[rustfmt::skip]
    let values = [
        (r#"{"outcome":"some"}"#, Waiting::Some),
        (r#"{"outcome":"none"}"#, Waiting::None),
        (r#"{"outcome":"unknown"}"#, Waiting::Unknown),
        (r#"{"more":[1],"outcome":"none"}"#, Waiting::None),
        (r#"{"outcome":"later"}"#, Waiting::Unknown),
        (r#"{"outcome":0}"#, Waiting::Unknown),
        (r#"{"outcome":{"none":1}}"#, Waiting::Unknown),
        (r#"{"messages":0}"#, Waiting::Unknown),
        ("{}", Waiting::Unknown),
        (r#""none""#, Waiting::Unknown),
        (r#"["none"]"#, Waiting::Unknown),
        ("null", Waiting::Unknown),
        ("0", Waiting::Unknown),
        ("false", Waiting::Unknown),
    ];
    for (value, expected) in values {
        let member = format!(r#""waiting":{value}"#);
        for report in searched {
            let line = find(&format!("{report},{member}"));
            assert_eq!(of_find(&line), Some(expected), "{line}");
        }
        let line = read(&format!("{content},{member}"));
        assert_eq!(of_read(&line), Some(expected), "{line}");
        for outcome in ["denied", "unavailable"] {
            let line = find(&format!(r#""outcome":"{outcome}",{member}"#));
            assert_eq!(of_find(&line), None, "{line}");
        }
        for outcome in [
            r#""missing""#,
            r#""denied""#,
            r#""changed","key":"k","revision":2"#,
        ] {
            let line = read(&format!(r#""outcome":{outcome},{member}"#));
            assert_eq!(of_read(&line), None, "{line}");
        }
    }
    for word in ["some", "none", "unknown"] {
        let member = format!(r#""waiting":{{"outcome":"{word}"}}"#);
        round_trip::<FindAnswer>(&find(&format!("{},{member}", searched[0])));
        round_trip::<ReadAnswer>(&read(&format!("{content},{member}")));
        for twice in [
            format!("{member},{member}"),
            format!(r#""waiting":{{"outcome":"{word}","outcome":"{word}"}}"#),
        ] {
            let line = find(&format!("{},{twice}", searched[0]));
            assert_eq!(decode_answer::<FindAnswer>(line.as_bytes()), None, "{line}");
            let line = read(&format!("{content},{twice}"));
            assert_eq!(decode_answer::<ReadAnswer>(line.as_bytes()), None, "{line}");
        }
    }
    assert_eq!(of_find(&find(searched[0])), None);
    assert_eq!(of_read(&read(content)), None);
}
