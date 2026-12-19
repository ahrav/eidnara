//! Answer decoding with JSON written by hand: each answer encodes back to an equal JSON value, unknown fields
//! and capabilities are ignored, and each unknown word decodes to its documented fallback.

use portable_contract::{
    BindAnswer, BindBody, BindingScope, Capability, Coverage, FindAnswer, FindBody, FindResult,
    Freshness, Gap, Label, MemoryContent, Operation, Provenance, ReadAnswer, ReadBody, ReadOutcome,
    Refusal, Scope, SourceReport, choose_version, decode_answer,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

fn round_trip<T: Serialize + DeserializeOwned + std::fmt::Debug>(line: &str) -> T {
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

fn decoded<T: DeserializeOwned>(line: &str) -> T {
    decode_answer(line.as_bytes()).unwrap_or_else(|| panic!("{line} does not decode"))
}

fn source_report(answer: FindAnswer) -> Coverage {
    let FindBody::Found { sources, .. } = answer.body else {
        panic!("{answer:?} is a found answer")
    };
    sources[0].coverage
}

fn read_outcome(answer: ReadAnswer) -> ReadOutcome {
    let ReadBody::Answered(outcome) = answer.body else {
        panic!("{answer:?} is answered")
    };
    outcome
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
                    },
                    Capability {
                        source: "notes".to_owned(),
                        operations: vec![Operation::Find],
                        candidates: true,
                    },
                ],
                scope: BindingScope {
                    workspace: "ws-7".to_owned(),
                    principal: "p-1".to_owned(),
                },
            },
        }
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
        ("unsupported_version", Refusal::UnsupportedVersion, false),
        ("malformed_request", Refusal::MalformedRequest, false),
        ("directory_unresolved", Refusal::DirectoryUnresolved, false),
        ("reserved_path_present", Refusal::ReservedPathPresent, false),
        ("daemon_unreachable", Refusal::DaemonUnreachable, true),
        ("already_bound", Refusal::AlreadyBound, false),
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
                },
                FindResult {
                    source: "memory".to_owned(),
                    key: "k-2".to_owned(),
                    revision: 0,
                    label: Some(Label::Inferred),
                },
            ],
            sources: vec![
                SourceReport {
                    source: "memory".to_owned(),
                    coverage: Coverage::Partial {
                        gap: Gap::ScanBound,
                        freshness: Freshness::Current,
                    },
                },
                SourceReport {
                    source: "notes".to_owned(),
                    coverage: Coverage::Denied,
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
        let _: FindAnswer = round_trip(&format!(
            r#"{{"request_id":"r-6","results":[{{"source":"memory","key":"k","revision":1,"label":"{label}"}}],"sources":[{{"source":"memory","outcome":"complete","freshness":"current"}}]}}"#
        ));
    }
}

#[test]
fn read_answers_decode_and_encode_back() {
    let content = r#"{"request_id":"r-1","outcome":"content","revision":7,"content":{"category":"ARCHITECTURE","summary":"Use one writer.","rationale":"Leases fence it."},"provenance":{"source_kind":"agent","lineage":"writer-lease","label":"outdated","scope":"workspace"}}"#;
    let answer: ReadAnswer = round_trip(content);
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
                },
            }),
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
    let bound: BindAnswer = decoded(
        r#"{"request_id":"b-1","version":1,"handle":"h","later":{"x":1},"capabilities":[{"source":"memory","operations":["find","write","read"],"ttl":3},{"tool":"anything"},"plain",{"source":"notes","operations":["summarize"]}],"scope":{"workspace":"ws","principal":"p","tier":"gold"}}"#,
    );
    let BindBody::Bound { capabilities, .. } = bound.body else {
        panic!("a bound answer decodes as bound")
    };
    assert_eq!(
        capabilities,
        vec![
            Capability {
                source: "memory".to_owned(),
                operations: vec![Operation::Find, Operation::Read],
                candidates: false,
            },
            Capability {
                source: "notes".to_owned(),
                operations: vec![],
                candidates: false,
            },
        ]
    );
    let found: FindAnswer = decoded(
        r#"{"request_id":"r-1","took":3,"results":[{"source":"memory","key":"k","revision":1,"rank_hint":2}],"sources":[{"source":"memory","outcome":"complete","freshness":"current","lag":0}]}"#,
    );
    assert!(matches!(found.body, FindBody::Found { results, .. } if results.len() == 1));
    assert_eq!(
        read_outcome(decoded(
            r#"{"request_id":"r-1","outcome":"missing","why":"later"}"#
        )),
        ReadOutcome::Missing
    );
}

#[test]
fn each_unknown_word_decodes_to_its_fallback() {
    let find_with =
        |source: &str| format!(r#"{{"request_id":"r-1","results":[],"sources":[{source}]}}"#);
    assert_eq!(
        source_report(decoded(&find_with(
            r#"{"source":"memory","outcome":"throttled","gap":"x"}"#
        ))),
        Coverage::Unavailable,
        "an unknown outcome reads as unavailable"
    );
    assert_eq!(
        source_report(decoded(&find_with(
            r#"{"source":"memory","outcome":"partial","gap":"quota","freshness":"current"}"#
        ))),
        Coverage::Partial {
            gap: Gap::Unrecognized,
            freshness: Freshness::Current
        },
        "an unknown gap reads as partial coverage"
    );
    assert_eq!(
        source_report(decoded(&find_with(
            r#"{"source":"memory","outcome":"complete","freshness":"lagging"}"#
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
    let refused: BindAnswer = decoded(r#"{"request_id":"b-1","refusal":"quota_exceeded"}"#);
    let BindBody::Refused { refusal, .. } = refused.body else {
        panic!("a refusal decodes as refused")
    };
    assert_eq!(refusal, Refusal::Unrecognized);
    assert!(!refusal.retryable(), "an unknown refusal is not retryable");

    let found: FindAnswer = decoded(
        r#"{"request_id":"r-1","results":[{"source":"memory","key":"k","revision":1,"label":"speculative"}],"sources":[]}"#,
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
        r#"{"request_id":"r-1","outcome":"content","revision":1,"content":{"category":"c","summary":"s","rationale":"r"},"provenance":{"source_kind":"k","lineage":"l","scope":"team"}}"#,
    ));
    let ReadOutcome::Content { provenance, .. } = content else {
        panic!("content decodes as content")
    };
    assert_eq!(provenance.scope, Scope::Unrecognized);
}

#[test]
fn an_answer_over_the_line_bound_or_of_another_shape_is_not_decoded() {
    let line = r#"{"request_id":"r-1","outcome":"missing"}"#;
    let bound = portable_contract::MAX_LINE_BYTES;
    let padded = |total: usize| format!("{line}{}", " ".repeat(total - line.len()));
    assert!(decode_answer::<ReadAnswer>(padded(bound - 1).as_bytes()).is_some());
    assert!(decode_answer::<ReadAnswer>(padded(bound).as_bytes()).is_none());
    assert!(decode_answer::<ReadAnswer>(format!("{}\n", padded(bound - 1)).as_bytes()).is_some());
    assert!(decode_answer::<ReadAnswer>(format!("{}\n", padded(bound)).as_bytes()).is_none());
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
fn a_report_that_leaves_out_its_gap_or_freshness_reads_as_partial_and_not_current() {
    let report = |entry: &str| -> FindAnswer {
        decoded(&format!(
            r#"{{"request_id":"r-1","results":[],"sources":[{entry}]}}"#
        ))
    };
    assert_eq!(
        source_report(report(r#"{"source":"memory","outcome":"partial"}"#)),
        Coverage::Partial {
            gap: Gap::Unrecognized,
            freshness: Freshness::Stale
        }
    );
    assert_eq!(
        source_report(report(r#"{"source":"memory","outcome":"complete"}"#)),
        Coverage::Complete {
            freshness: Freshness::Stale
        }
    );
}

#[test]
fn a_word_decoded_from_an_unknown_one_is_never_encoded() {
    assert!(serde_json::to_string(&Refusal::Unrecognized).is_err());
    assert!(serde_json::to_string(&Gap::Unrecognized).is_err());
    assert!(serde_json::to_string(&Scope::Unrecognized).is_err());
    let unknown_gap: FindAnswer = decoded(
        r#"{"request_id":"r-1","results":[],"sources":[{"source":"memory","outcome":"partial","gap":"quota","freshness":"current"}]}"#,
    );
    assert!(serde_json::to_string(&unknown_gap).is_err());
}

#[test]
fn an_answer_given_with_its_newline_decodes() {
    let answer: Option<ReadAnswer> =
        decode_answer(b"{\"request_id\":\"r-1\",\"outcome\":\"missing\"}\n");
    assert_eq!(answer.map(read_outcome), Some(ReadOutcome::Missing));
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
    let BindBody::Bound { capabilities, .. } = bound.body else {
        panic!("a bound answer decodes as bound")
    };
    assert_eq!(capabilities[0].operations, vec![Operation::Read]);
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
