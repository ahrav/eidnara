//! What decoding an answer asks of the allocator: the bytes the answer keeps, the growth of its lists, and
//! nothing for what it passes over, compares or reads on a line that is no answer; and that a Read or an `end` the
//! client refuses asks for nothing for its key or its source. The fixtures are the cases
//! named in each test; a figure here is a count of bytes asked, not of bytes live at one time.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use portable_contract::{
    BindAnswer, BindBody, CaptureAnswer, Client, EndAnswer, EndBody, EndRequest, FindAnswer,
    FindBody, FindResult, MAX_LINE_BYTES, MAX_TEXT_FIELD_BYTES, MemoryContent, ReachAnswer,
    ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal, Reply, Retention, SourceReport,
    WriteAnswer, decode_answer,
};

/// Counts the bytes each thread asks for; a `realloc` counts its new size, since it may be a new block.
struct Counting;

thread_local! {
    static ASKED: Cell<usize> = const { Cell::new(0) };
}

fn count(bytes: usize) {
    // A thread that is ending holds no cell, and its bytes are no test's. The count wraps and never panics.
    let _ = ASKED.try_with(|asked| asked.set(asked.get().wrapping_add(bytes)));
}

// SAFETY: every call goes to `System` with the arguments it came with, so `System` keeps the contract of
// `GlobalAlloc` for this type; the count reads and writes one thread-local cell that needs no allocation.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(layout.size());
        // SAFETY: the caller keeps `alloc`'s contract for `layout`.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        // SAFETY: `block` came from `System` through this type with `layout`.
        unsafe { System.dealloc(block, layout) }
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        count(size);
        // SAFETY: `block` came from `System` through this type with `layout`, and the caller keeps
        // `realloc`'s contract for `size`.
        unsafe { System.realloc(block, layout, size) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// What `work` gives, and the bytes it asked of the allocator, exact while it asks for fewer than `usize::MAX`.
fn asked<T>(work: impl FnOnce() -> T) -> (T, usize) {
    let before = ASKED.get();
    let done = work();
    (done, ASKED.get().wrapping_sub(before))
}

/// The bytes a list asks for as `entries` arrive one by one, as a decoder's list does.
fn grown<T>(entries: Vec<T>) -> usize {
    asked(|| {
        entries.into_iter().fold(Vec::new(), |mut list, entry| {
            list.push(entry);
            list
        })
    })
    .1
}

/// Whether the line decodes as Bind, as Find, as Read, as `reach`, as `end`, as `write` and as `capture`, each with the
/// bytes it asked for.
fn as_each(line: &[u8]) -> [(bool, usize); 7] {
    [
        asked(|| decode_answer::<BindAnswer>(line).is_some()),
        asked(|| decode_answer::<FindAnswer>(line).is_some()),
        asked(|| decode_answer::<ReadAnswer>(line).is_some()),
        asked(|| decode_answer::<ReachAnswer>(line).is_some()),
        asked(|| decode_answer::<EndAnswer>(line).is_some()),
        asked(|| decode_answer::<WriteAnswer>(line).is_some()),
        asked(|| decode_answer::<CaptureAnswer>(line).is_some()),
    ]
}

fn missing() -> Option<ReadAnswer> {
    Some(ReadAnswer {
        request_id: Some("r-1".to_owned()),
        body: ReadBody::Answered(ReadOutcome::Missing),
        since: None,
    })
}

/// A line of `head`, then `member` as often as fits under the line bound, then `tail`, at the bound exactly.
fn filled(head: &str, member: &str, tail: &str) -> Vec<u8> {
    let room = MAX_LINE_BYTES - 1 - head.len() - tail.len();
    let padding = " ".repeat(room % member.len());
    let line = format!(
        "{head}{}{padding}{tail}",
        member.repeat(room / member.len())
    );
    assert_eq!(
        line.len(),
        MAX_LINE_BYTES - 1,
        "the line stands at the bound"
    );
    line.into_bytes()
}

#[test]
fn a_line_at_the_bound_costs_its_answer_alone_whatever_its_other_members_hold() {
    // The answer keeps its request id, three bytes. A decoder that collects the members of the line, their
    // names or a decoded copy of a name before it weighs them asks for more than the line's own size here.
    // 64 lists open in one value are the most that cost nothing.
    let deep = format!(r#","u":{}0{}"#, "[".repeat(64), "]".repeat(64));
    let passed_over = [
        r#","u":0"#,
        r#","u":[{"a":"b"},[1.5e3,true,null]]"#,
        r#","later\u0031":"a text with an \"escape\" \ud83d\ude00""#,
        // An escaped name as long as `outcome`, `content` and `refusal`, which is compared and is none of them.
        r#","outcom\u0066":0"#,
        deep.as_str(),
    ];
    for member in passed_over {
        let line = filled(r#"{"request_id":"r-1","outcome":"missing""#, member, "}");
        let (answer, bytes) = asked(|| decode_answer::<ReadAnswer>(&line));
        assert_eq!(answer, missing(), "{member}");
        assert_eq!(bytes, 3, "{member}");
    }
    // Beyond 64, one bit for each list or object open in the value: 200 of them take three words of a list.
    let deeper = format!(r#","u":{}0{}"#, r#"{"a":["#.repeat(100), "]}".repeat(100));
    let line = format!(r#"{{"request_id":"r-1","outcome":"missing"{deeper}}}"#);
    let (answer, bytes) = asked(|| decode_answer::<ReadAnswer>(line.as_bytes()));
    assert_eq!(answer, missing());
    assert_eq!(bytes, 3 + grown(vec![0u64; 3]));
    // Members the outcome does not carry, at their full size and with escapes, and a word spelled with escapes:
    // nothing is taken of the ones, and the other is compared where it stands.
    let (key, text) = ("x".repeat(511), "x".repeat(MAX_TEXT_FIELD_BYTES - 1));
    let since = vec![format!(r#"{{"key":"{key}\n","revision":1}}"#); 32].join(",");
    let line = format!(
        r#"{{"request_id":"r-1","outcome":"m\u0069ssing","key":"{key}\n","content":{{"summary":"{text}\n"}},"since":[{since}]}}"#
    );
    let (answer, bytes) = asked(|| decode_answer::<ReadAnswer>(line.as_bytes()));
    assert_eq!(answer, missing());
    assert_eq!(bytes, 3);
    // An outcome word longer than any word, with an escape, is a word this crate does not know, also where a
    // known word stands at its start.
    let line = format!(
        r#"{{"request_id":"r-1","outcome":"missin\u0067{}"}}"#,
        "x".repeat(4096)
    );
    let (answer, bytes) = asked(|| decode_answer::<ReadAnswer>(line.as_bytes()));
    let unavailable = ReadBody::Answered(ReadOutcome::Unavailable);
    assert_eq!(answer.map(|answer| answer.body), Some(unavailable));
    assert_eq!(bytes, 3);
}

#[test]
fn a_line_that_is_no_answer_costs_nothing_where_it_holds_no_list() {
    let id = "r".repeat(128);
    let no_answers = [
        format!(r#"{{"request_id":"{id}"}}"#),
        format!(r#"{{"request_id":"{id}","outcome":"missing"}} x"#),
        format!(r#"{{"request_id":"{id}","outcome":"changed","key":"k"}}"#),
        format!(r#"{{"request_id":"{id}","refusal":"malformed_request"}} x"#),
        format!(r#"{{"request_id":"{id}","refusal":7}}"#),
    ];
    for line in no_answers {
        let (answer, bytes) = asked(|| decode_answer::<ReadAnswer>(line.as_bytes()));
        assert_eq!((answer, bytes), (None, 0), "{line}");
    }
    // A valid author costs nothing beside an `applies_to` that is no name.
    let line = format!(
        r#"{{"request_id":"{id}","outcome":"content","revision":1,"content":{{"category":"c","summary":"s","rationale":"r"}},"provenance":{{"source_kind":"k","lineage":"l","scope":"workspace","author":"alice","applies_to":7}}}}"#
    );
    let (answer, bytes) = asked(|| decode_answer::<ReadAnswer>(line.as_bytes()));
    assert_eq!((answer, bytes), (None, 0), "{line}");
    let unbound = format!(
        r#"{{"request_id":"{id}","version":1,"scope":{{"workspace":"ws","principal":"p"}}}}"#
    );
    let (answer, bytes) = asked(|| decode_answer::<BindAnswer>(unbound.as_bytes()));
    assert_eq!((answer, bytes), (None, 0), "{unbound}");
    // The checks that come last: a Bind's capabilities, a Find's lists, and the end of each line.
    let bound = format!(
        r#""request_id":"{id}","version":1,"handle":"h","scope":{{"workspace":"ws","principal":"p"}}"#
    );
    let late = [
        format!("{{{bound}}}"),
        format!(r#"{{"request_id":"{id}"}}"#),
        format!(r#"{{{bound},"capabilities":[]}} x"#),
        format!(r#"{{"request_id":"{id}","results":[],"sources":[]}} x"#),
        format!(r#"{{"request_id":"{id}","outcome":"changed","key":"k","revision":1}} x"#),
        format!(r#"{{"request_id":"{id}","outcome":"reached"}} x"#),
    ];
    for line in late {
        assert_eq!(as_each(line.as_bytes()), [(false, 0); 7], "{line}");
    }
}

#[test]
fn a_line_whose_root_is_no_object_costs_nothing() {
    // A root 8,300,000 lists deep, which a pass over it records in a word for each 64, and one long list.
    let deep = "[".repeat(8_300_000) + &"]".repeat(8_300_000);
    let long = format!("[{}1]", "1,".repeat(8_000_000));
    for line in [deep, long] {
        assert_eq!(as_each(line.as_bytes()), [(false, 0); 7]);
    }
}

#[test]
fn a_find_answer_costs_nothing_behind_a_result_that_is_none() {
    let result = |key: &str| format!(r#"{{"source":"memory","key":"{key}","revision":1}}"#);
    let small = vec![result("k"); 100_000].join(",");
    for results in [result(&"k".repeat(512)), small] {
        let line = format!(r#"{{"request_id":"r-1","results":[null,{results}],"sources":[]}}"#);
        assert_eq!(as_each(line.as_bytes()), [(false, 0); 7]);
    }
}

#[test]
fn a_refusal_costs_its_request_id_and_bind_alone_keeps_its_versions() {
    // The longest list a refusal may hold, and one as long as the line allows, of which Bind reads the 16 it may
    // hold and keeps none; each ahead of the refusal and behind it.
    for (count, kept) in [(16, Some(vec![1u32; 16])), (100_001, None)] {
        let versions = vec!["1"; count].join(",");
        let lines = [
            format!(
                r#"{{"request_id":"r-1","refusal":"malformed_request","versions":[{versions}]}}"#
            ),
            format!(
                r#"{{"versions":[{versions}],"request_id":"r-1","refusal":"malformed_request"}}"#
            ),
        ];
        for line in lines {
            let (find, bytes) = asked(|| decode_answer::<FindAnswer>(line.as_bytes()));
            let refused = FindBody::Refused {
                refusal: Refusal::MalformedRequest,
            };
            assert_eq!(find.map(|find| find.body), Some(refused));
            assert_eq!(bytes, 3, "a Find refusal keeps no versions");
            let (read, bytes) = asked(|| decode_answer::<ReadAnswer>(line.as_bytes()));
            let refused = ReadBody::Refused {
                refusal: Refusal::MalformedRequest,
            };
            assert_eq!(read.map(|read| read.body), Some(refused));
            assert_eq!(bytes, 3, "a Read refusal keeps no versions");
            let (reach, bytes) = asked(|| decode_answer::<ReachAnswer>(line.as_bytes()).is_some());
            assert_eq!((reach, bytes), (true, 3), "nor does a `reach`'s");
            let (end, bytes) = asked(|| decode_answer::<EndAnswer>(line.as_bytes()).is_some());
            assert_eq!((end, bytes), (true, 3), "nor does an `end`'s");
            let (write, bytes) = asked(|| decode_answer::<WriteAnswer>(line.as_bytes()).is_some());
            assert_eq!((write, bytes), (true, 3), "nor does a `write`'s");
            let (capture, bytes) = asked(|| decode_answer::<CaptureAnswer>(line.as_bytes()));
            assert_eq!((capture.is_some(), bytes), (true, 3), "nor a `capture`'s");
            let (bind, bytes) = asked(|| decode_answer::<BindAnswer>(line.as_bytes()));
            let refused = BindBody::Refused {
                refusal: Refusal::MalformedRequest,
                versions: kept.clone(),
            };
            assert_eq!(bind.map(|bind| bind.body), Some(refused));
            assert_eq!(bytes, 3 + grown(vec![1u32; 16]), "{count} versions");
        }
    }
}

#[test]
fn an_outcome_of_a_reach_an_end_or_a_capture_costs_its_request_id_alone() {
    // Beside a member that none defines, and one of a Read's.
    let line = |outcome: &str| {
        format!(r#"{{"request_id":"r-1","outcome":"{outcome}","later":[1],"key":"a key"}}"#)
    };
    for outcome in ["reached", "denied"] {
        let line = line(outcome);
        let (answer, bytes) = asked(|| decode_answer::<ReachAnswer>(line.as_bytes()));
        assert_eq!((answer.is_some(), bytes), (true, 3), "{outcome}");
    }
    for outcome in ["ended", "denied"] {
        let line = line(outcome);
        let (answer, bytes) = asked(|| decode_answer::<EndAnswer>(line.as_bytes()));
        assert_eq!((answer.is_some(), bytes), (true, 3), "{outcome}");
    }
    for outcome in [
        "accepted",
        "denied",
        "unavailable",
        "idle",
        "taken",
        "expired",
        "later",
    ] {
        let line = line(outcome);
        let (answer, bytes) = asked(|| decode_answer::<CaptureAnswer>(line.as_bytes()));
        assert_eq!((answer.is_some(), bytes), (true, 3), "{outcome}");
    }
}

#[test]
fn leased_work_costs_each_of_its_strings_once_and_its_line_nothing_where_a_member_is_missing() {
    let texts = r#","work_id":"a w\u006frk","system":"a system","prompt":"a prompt""#;
    let numbers = r#","max_output_tokens":1,"lease_ms":1"#;
    for (outcome, members, kept) in [
        ("work", [texts, numbers], Some(3 + 6 + 8 + 8)),
        ("idle", [texts, numbers], Some(3)),
        ("work", [texts, ""], None),
        ("work", ["", numbers], None),
    ] {
        let [texts, numbers] = members;
        let line = format!(r#"{{"request_id":"r-1","outcome":"{outcome}"{texts}{numbers}}}"#);
        let (answer, bytes) = asked(|| decode_answer::<CaptureAnswer>(line.as_bytes()));
        let expected = (kept.is_some(), kept.unwrap_or(0));
        assert_eq!((answer.is_some(), bytes), expected, "{line}");
    }
    let whole = format!(r#"{{"request_id":"r-1","outcome":"work"{texts}{numbers}}}"#);
    for member in [
        "work_id",
        "system",
        "prompt",
        "max_output_tokens",
        "lease_ms",
    ] {
        let line = whole.replace(&format!(r#""{member}":"#), r#""other":"#);
        let (answer, bytes) = asked(|| decode_answer::<CaptureAnswer>(line.as_bytes()));
        assert_eq!((answer.is_some(), bytes), (false, 0), "{line}");
    }
}

#[test]
fn an_answer_to_a_write_costs_its_request_id_and_the_key_of_the_pair_it_carries() {
    let pair = r#","key":"a k\u0065y","revision":7"#;
    for (outcome, members, kept) in [
        ("written", pair, Some(8)),
        ("changed", pair, Some(8)),
        ("missing", pair, Some(3)),
        ("denied", pair, Some(3)),
        ("unavailable", pair, Some(3)),
        ("stored", pair, Some(3)),
        ("written", r#","key":"a key""#, None),
        ("changed", r#","key":"a key""#, None),
        ("written", r#","revision":7"#, None),
    ] {
        let line = format!(r#"{{"request_id":"r-1","outcome":"{outcome}"{members}}}"#);
        let (answer, bytes) = asked(|| decode_answer::<WriteAnswer>(line.as_bytes()));
        assert_eq!(
            (answer.is_some(), bytes),
            (kept.is_some(), kept.unwrap_or(0)),
            "{line}"
        );
    }
}

#[test]
fn the_largest_read_answer_costs_each_of_its_strings_once_at_its_own_size() {
    // One unit of text as it stands on the line, and as it decodes: escapes of one, two and four bytes among them.
    let (escaped, decoded) = (
        r#"Use one writer.\n\"\u00e9\" \ud83d\ude00 \u0041 "#,
        "Use one writer.\n\"\u{e9}\" \u{1f600} A ",
    );
    let units = MAX_TEXT_FIELD_BYTES / decoded.len();
    let rest = "x".repeat(MAX_TEXT_FIELD_BYTES - units * decoded.len());
    let (escaped, decoded) = (escaped.repeat(units) + &rest, decoded.repeat(units) + &rest);
    assert_eq!(decoded.len(), MAX_TEXT_FIELD_BYTES);
    let line = format!(
        r#"{{"request_id":"r-1","outcome":"content","revision":7,"content":{{"category":"{escaped}","summary":"{escaped}","rationale":"{escaped}"}},"provenance":{{"source_kind":"agent","lineage":"writer-lease","scope":"workspace"}}}}"#
    );
    let (answer, bytes) = asked(|| decode_answer::<ReadAnswer>(line.as_bytes()));
    let Some(ReadBody::Answered(ReadOutcome::Content { content, .. })) =
        answer.map(|answer| answer.body)
    else {
        panic!("the answer decodes as content")
    };
    let field = || decoded.clone();
    assert!(
        content
            == MemoryContent {
                category: field(),
                summary: field(),
                rationale: field(),
            },
        "each field decodes to its text"
    );
    // The strings the answer keeps, and no copy of one beside them.
    let kept = "r-1".len() + 3 * MAX_TEXT_FIELD_BYTES + "agent".len() + "writer-lease".len();
    assert_eq!(bytes, kept);
}

#[test]
fn a_find_answer_costs_its_strings_once_and_the_growth_of_its_two_lists() {
    // A count that is a power of two, where a list's last growth fills it, and one that is none.
    for count in [32, 17] {
        let results: Vec<String> = (0..count)
            .map(|n| format!(r#"{{"source":"memory","key":"decision/one-writer-lease-{n:04}","revision":{n},"rank_hint":[{n}]}}"#))
            .collect();
        let line = format!(
            r#"{{"request_id":"r-1","results":[{}],"sources":[{{"source":"memory","outcome":"complete","freshness":"current"}}]}}"#,
            results.join(",")
        );
        let (answer, bytes) = asked(|| decode_answer::<FindAnswer>(line.as_bytes()));
        let Some(FindBody::Found { results, sources }) = answer.map(|answer| answer.body) else {
            panic!("the answer decodes as found")
        };
        assert_eq!((results.len(), sources.len()), (count, 1));
        // One copy of each string, and the two lists grown entry by entry: a second copy of the keys alone
        // would add thirty bytes a result.
        let strings = "r-1".len()
            + count * ("memory".len() + "decision/one-writer-lease-0000".len())
            + "memory".len();
        let lists = grown::<FindResult>(results) + grown::<SourceReport>(sources);
        assert_eq!(bytes, strings + lists, "{count} results");
    }
}

#[test]
fn an_operation_or_retention_word_this_crate_does_not_know_costs_nothing() {
    let bound = |operations: &str| {
        format!(
            r#"{{"request_id":"b-1","version":1,"handle":"h","capabilities":[{{"source":"memory","operations":["find"{operations},"read"]}}],"scope":{{"workspace":"ws","principal":"p"}}}}"#
        )
    };
    let (known, later) = (bound(""), bound(&r#","erase","infer""#.repeat(1000)));
    let (plain, plain_bytes) = asked(|| decode_answer::<BindAnswer>(known.as_bytes()));
    let (longer, longer_bytes) = asked(|| decode_answer::<BindAnswer>(later.as_bytes()));
    assert!(plain.is_some());
    assert_eq!(longer, plain);
    assert_eq!(longer_bytes, plain_bytes);
    // A retention class costs nothing either, known or not and at any length.
    let known_2 = known.replace(r#""version":1"#, r#""version":2"#);
    for (word, class) in [
        ("transient".to_owned(), Retention::Transient),
        (r"trans\u0069ent".to_owned(), Retention::Transient),
        ("later_".repeat(1000), Retention::Durable),
    ] {
        let classed = known_2.replace(r#""read"]"#, &format!(r#""read"],"retention":"{word}""#));
        let (answer, bytes) = asked(|| decode_answer::<BindAnswer>(classed.as_bytes()));
        let Some(BindBody::Bound { capabilities, .. }) = answer.map(|answer| answer.body) else {
            panic!("{word}")
        };
        assert_eq!(capabilities[0].retention, Some(class), "{word}");
        assert_eq!(bytes, plain_bytes, "{word}");
    }
    // Nor does an entry of `unsupported` that is left out.
    let lacking = |entries: &str| {
        let member = format!(r#""version":2,"unsupported":[{entries}]"#);
        let line = known.replace(r#""version":1"#, &member);
        asked(|| decode_answer::<BindAnswer>(line.as_bytes()))
    };
    let entry = r#"{"operation":"infer","reason":"needs_inference"}"#;
    let plain = lacking("");
    assert!(plain.0.is_some());
    assert_eq!(lacking(&[entry; 1000].join(",")), plain);
    // An escaped word reads as its plain spelling and costs what the plain line costs, a word known or not.
    let refusal = |word: &str| format!(r#"{{"request_id":"b-1","refusal":"{word}"}}"#);
    let spelled: String = "malformed_request"
        .bytes()
        .map(|b| format!("\\u{b:04x}"))
        .collect();
    for (plain, escaped) in [
        (known.clone(), known.replace(r#""find""#, r#""f\u0069nd""#)),
        (
            later.clone(),
            later.replace(r#""erase""#, r#""er\u0061se""#),
        ),
        (refusal("malformed_request"), refusal(&spelled)),
    ] {
        let plain = asked(|| decode_answer::<BindAnswer>(plain.as_bytes()));
        assert!(plain.0.is_some());
        assert_eq!(
            asked(|| decode_answer(escaped.as_bytes())),
            plain,
            "{escaped}"
        );
    }
}

/// A Read that the client refuses itself asks for the same bytes whatever the length of its key: a client that copies
/// the key ahead of the check of its bound asks for more with the longer one.
#[test]
fn a_read_the_client_refuses_costs_nothing_for_its_key() {
    let (_requests, to_peer) = std::io::pipe().unwrap();
    let (from_peer, _answers) = std::io::pipe().unwrap();
    let mut client = Client::new(std::io::BufReader::new(from_peer), to_peer).unwrap();
    let [short, long] = [513, 1 << 20].map(|bytes| {
        let request = ReadRequest {
            request_id: String::new(),
            handle: "h-1".to_owned(),
            source: "memory".to_owned(),
            key: "k".repeat(bytes),
            revision: 4,
            deadline_ms: 5000,
        };
        let (reply, asked) = asked(|| client.read(request));
        assert!(
            matches!(
                reply,
                Reply::Answer(ReadAnswer {
                    body: ReadBody::Refused { .. },
                    ..
                })
            ),
            "{reply:?}"
        );
        asked
    });
    assert_eq!(short, long);
}

/// An `end` that the client refuses itself asks for the same bytes whatever the length of its source: a client that
/// keeps the name as an ended one ahead of the check of its bound asks for more with the longer one.
#[test]
fn an_end_the_client_refuses_costs_nothing_for_its_source() {
    let [short, long] = [65, 1 << 20].map(|bytes| {
        let (requests, to_peer) = std::io::pipe().unwrap();
        let (from_peer, _answers) = std::io::pipe().unwrap();
        let mut client = Client::new(std::io::BufReader::new(from_peer), to_peer).unwrap();
        let request = EndRequest {
            request_id: String::new(),
            handle: "h-1".to_owned(),
            source: Some("s".repeat(bytes)),
        };
        let (reply, asked) = asked(|| client.end(request, std::time::Duration::from_secs(5)));
        assert!(
            matches!(
                reply,
                Reply::Answer(EndAnswer {
                    body: EndBody::Refused {
                        refusal: Refusal::MalformedRequest
                    },
                    ..
                })
            ),
            "{reply:?}"
        );
        assert!(client.take_end(), "the gateway is ended");
        drop(client);
        let written = std::io::read_to_string(requests).unwrap();
        assert_eq!(written, "", "no line is written");
        asked
    });
    assert_eq!(short, long);
}
