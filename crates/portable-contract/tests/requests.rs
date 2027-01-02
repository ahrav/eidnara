//! Request decoding with JSON written by hand: what the contract defines decodes and encodes back to an equal
//! JSON value, and every other line is refused with `malformed_request`, nothing clamped.

use portable_contract::{
    Author, BindRequest, Candidate, CaptureForm, CaptureRequest, CorrectForm, EndRequest,
    FindRequest, Malformed, MemoryContent, OfferForm, Operation, Part, PutForm, ReachRequest,
    ReachSource, ReadRequest, ReferForm, Request, ResultForm, RetireForm, WorkForm, WorkOutcome,
    WorkResult, WriteForm, WriteRequest, decode_request, decode_request_or_fault, request_fault,
};
use serde_json::{Value, json};

/// The request `line` decodes to; a line that decodes has no fault.
fn decoded(line: &str) -> Request {
    let request = decode_request(line.as_bytes())
        .unwrap_or_else(|refusal| panic!("{line} is refused: {refusal:?}"));
    assert_eq!(request_fault(line.as_bytes()), None, "{line}");
    let fed = format!("{line}\n");
    assert_eq!(request_fault(fed.as_bytes()), None, "{line}");
    assert_eq!(decode_request_or_fault(fed.as_bytes()), Ok(request.clone()));
    let encoded = serde_json::to_string(&request).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&encoded).unwrap(),
        serde_json::from_str::<Value>(line).unwrap(),
        "encoding the decoded request gives the line's JSON value"
    );
    request
}

/// The refusal of `line`; a line that is refused has a fault.
fn refused(line: &str) -> Malformed {
    let fault = request_fault(line.as_bytes());
    assert!(fault.is_some(), "{line}");
    // The decode that answers both gives the same two.
    let both = decode_request_or_fault(line.as_bytes()).expect_err(line);
    assert_eq!(
        (decode_request(line.as_bytes()), fault),
        (Err(both.0), Some(both.1))
    );
    match decode_request(line.as_bytes()) {
        Ok(request) => panic!("{line} decodes: {request:?}"),
        Err(refusal) => refusal,
    }
}

/// Asserts the line is refused with the request id `id`.
fn refused_echoing(line: &str, id: &str) {
    assert_eq!(
        refused(line),
        Malformed {
            request_id: Some(id.to_owned())
        },
        "{line}"
    );
}

fn refused_with_id(line: &str) {
    refused_echoing(line, "r-1");
}

fn refused_without_id(line: &str) {
    assert_eq!(refused(line), Malformed { request_id: None }, "{line}");
}

/// A Find with `{fields}` spliced in after its handle.
fn find(fields: &str) -> String {
    format!(r#"{{"find":{{"request_id":"r-1","handle":"h",{fields}}}}}"#)
}

/// A Find whose limit, deadline and query are given.
fn find_with(limit: &str, deadline: &str, query: &str) -> String {
    find(&format!(
        r#""query":"{query}","sources":["memory"],"limit":{limit},"deadline_ms":{deadline}"#
    ))
}

/// A Read whose key, revision and deadline are given.
fn read_with(key: &str, revision: &str, deadline: &str) -> String {
    format!(
        r#"{{"read":{{"request_id":"r-1","handle":"h","source":"memory","key":"{key}","revision":{revision},"deadline_ms":{deadline}}}}}"#
    )
}

/// A `reach` of the given entries.
fn reach(entries: &str) -> String {
    format!(r#"{{"reach":{{"request_id":"r-1","handle":"h","sources":[{entries}]}}}}"#)
}

/// `count` entries of a `reach`, each of an alias and a workspace of its own.
fn reach_entries(count: usize) -> String {
    let entry = |n| format!(r#"{{"source":"s{n}","workspace":"ws-{n}"}}"#);
    (0..count).map(entry).collect::<Vec<_>>().join(",")
}

const BIND: &str = r#"{"bind":{"request_id":"b-1","versions":[1,2],"workspace":"ws-7","principal":"p-1","host_session":"s-3","sources":["memory"],"operations":["find","read"]}}"#;

const READ: &str = r#"{"read":{"request_id":"r-1","handle":"h","source":"memory","key":"k","revision":0,"deadline_ms":10}}"#;

const END: &str = r#"{"end":{"request_id":"r-1","handle":"h","source":"team"}}"#;

const CONTENT: &str = r#"{"category":"DECISION","summary":"s","rationale":""}"#;

/// A `write` that ends with these members, its form among them.
fn write(form: &str) -> String {
    format!(
        r#"{{"write":{{"request_id":"r-1","handle":"h","source":"memory","write_id":"w","deadline_ms":10,{form}}}}}"#
    )
}

/// Each form of a `write`: its member on the line.
fn write_forms() -> [String; 4] {
    [
        format!(r#""put":{{"content":{CONTENT}}}"#),
        format!(r#""correct":{{"key":"k","revision":0,"content":{CONTENT}}}"#),
        r#""retire":{"key":"k","revision":0}"#.to_owned(),
        r#""refer":{"key":"k","revision":0,"order":0,"fields":["f",""]}"#.to_owned(),
    ]
}

const PART: &str = r#"{"id":"p-1","by":"user","text":"t"}"#;

/// A `capture` that ends with these members, its form among them.
fn capture_of(form: &str) -> String {
    format!(r#"{{"capture":{{"request_id":"r-1","handle":"h","deadline_ms":10,{form}}}}}"#)
}

const WORK: &str = r#""work":{}"#;

const RESULT: &str = r#""result":{"work_id":"w","output":"o"}"#;

/// A `capture` that offers these parts.
fn offer(parts: &str) -> String {
    capture_of(&format!(r#""offer":{{"parts":[{parts}]}}"#))
}

/// `count` parts, each of an id of its own and of a text of `bytes` bytes.
fn parts(count: usize, bytes: usize) -> String {
    let text = "x".repeat(bytes);
    let part = |n| format!(r#"{{"id":"p{n}","by":"tool","text":"{text}"}}"#);
    (0..count).map(part).collect::<Vec<_>>().join(",")
}

#[test]
fn each_request_decodes_to_its_fields_and_encodes_back() {
    assert_eq!(
        decoded(BIND),
        Request::Bind(BindRequest {
            request_id: "b-1".to_owned(),
            versions: vec![1, 2],
            workspace: "ws-7".to_owned(),
            principal: "p-1".to_owned(),
            host_session: "s-3".to_owned(),
            sources: vec!["memory".to_owned()],
            operations: vec!["find".to_owned(), "read".to_owned()],
            directory: None,
            existing_project: false,
        })
    );
    let mapped = r#"{"bind":{"request_id":"b-2","versions":[1],"workspace":"ws","principal":"p","host_session":"s","sources":["memory"],"operations":["read"],"directory":"/work/app","existing_project":true}}"#;
    let Request::Bind(bind) = decoded(mapped) else {
        panic!("a Bind line decodes as Bind")
    };
    assert_eq!(bind.directory.as_deref(), Some("/work/app"));
    assert!(bind.existing_project);
    assert!(bind.allows(Operation::Read) && !bind.allows(Operation::Find));
    let directory_only = r#"{"bind":{"request_id":"b-3","versions":[1],"workspace":"ws","principal":"p","host_session":"s","sources":["memory"],"operations":["find"],"directory":"/work/app"}}"#;
    decoded(directory_only);

    assert_eq!(
        decoded(&find_with("5", "1000", "lease fencing")),
        Request::Find(FindRequest {
            request_id: "r-1".to_owned(),
            handle: "h".to_owned(),
            query: "lease fencing".to_owned(),
            sources: vec!["memory".to_owned()],
            limit: 5,
            deadline_ms: 1000,
            candidates: None,
        })
    );
    let with_candidates = find(
        r#""query":"q","sources":["notes"],"limit":1,"deadline_ms":10,"candidates":[{"source":"notes","key":"n-1","revision":4,"fields":["title","body"]}]"#,
    );
    let Request::Find(find) = decoded(&with_candidates) else {
        panic!("a Find line decodes as Find")
    };
    assert_eq!(
        find.candidates,
        Some(vec![Candidate {
            source: "notes".to_owned(),
            key: "n-1".to_owned(),
            revision: 4,
            fields: vec!["title".to_owned(), "body".to_owned()],
        }])
    );

    assert_eq!(
        decoded(&read_with("k-9", "12", "250")),
        Request::Read(ReadRequest {
            request_id: "r-1".to_owned(),
            handle: "h".to_owned(),
            source: "memory".to_owned(),
            key: "k-9".to_owned(),
            revision: 12,
            deadline_ms: 250,
        })
    );

    let entry = |source: &str, workspace: &str| ReachSource {
        source: source.to_owned(),
        workspace: workspace.to_owned(),
        directory: None,
        existing_project: false,
    };
    assert_eq!(
        decoded(&reach(
            r#"{"source":"team","workspace":"ws-9"},{"source":"shop","workspace":"ws-4","directory":"/srv/shop","existing_project":true},{"source":"notes","workspace":"ws-5","directory":"/srv/notes"}"#
        )),
        Request::Reach(ReachRequest {
            request_id: "r-1".to_owned(),
            handle: "h".to_owned(),
            sources: vec![
                entry("team", "ws-9"),
                ReachSource {
                    directory: Some("/srv/shop".to_owned()),
                    existing_project: true,
                    ..entry("shop", "ws-4")
                },
                ReachSource {
                    directory: Some("/srv/notes".to_owned()),
                    ..entry("notes", "ws-5")
                },
            ],
        })
    );
}

/// A `reach` holds 1 to 16 entries of closed members, each an alias of its own under Bind's rules for its workspace.
/// Two entries that reach one memory decode, by one workspace id or by statements that map one directory: a provider
/// answers `denied` ahead of that refusal, which the decoder cannot tell, so a decoder that refused them would take the
/// answer from it.
#[test]
fn a_reach_is_closed_and_each_of_its_entries_is_bounded() {
    for count in [1, 16] {
        decoded(&reach(&reach_entries(count)));
    }
    for count in [0, 17] {
        refused_with_id(&reach(&reach_entries(count)));
    }
    decoded(&reach(
        r#"{"source":"a","workspace":"ws"},{"source":"b","workspace":"ws"}"#,
    ));
    decoded(&reach(
        r#"{"source":"a","workspace":"ws-1","directory":"/w","existing_project":true},{"source":"b","workspace":"ws-2","directory":"/w","existing_project":true}"#,
    ));

    let whole = r#"{"source":"team","workspace":"ws-9","directory":"/w","existing_project":true}"#;
    let with = |from: &str, to: &str| {
        assert!(whole.contains(from), "{from}");
        reach(&whole.replace(from, to))
    };
    for line in [
        with(r#""ws-9""#, &format!(r#""{}""#, "w".repeat(256))),
        with(r#""/w""#, &format!(r#""/{}""#, "d".repeat(4095))),
        with(r#""team""#, &format!(r#""{}""#, "s".repeat(64))),
    ] {
        decoded(&line);
    }
    for line in [
        with(r#""team""#, r#""memory""#),
        with(r#""team""#, r#""host_records""#),
        with(r#""ws-9""#, r#""""#),
        with(r#""ws-9""#, &format!(r#""{}""#, "w".repeat(257))),
        with(r#""/w""#, r#""w""#),
        with(r#""/w""#, r#""/w\u0000""#),
        with(r#""/w""#, &format!(r#""/{}""#, "d".repeat(4096))),
        with("true", "null"),
        // A statement needs its directory.
        with(r#""directory":"/w","#, ""),
        with(r#""source":"team","#, ""),
        with(r#""workspace":"ws-9","#, ""),
        with(r#""source":"team""#, r#""source":"team","source":"team""#),
        with(r#""source":"team""#, r#""source":"team","principal":"p""#),
        // One alias twice, also for another workspace.
        reach(r#"{"source":"a","workspace":"ws-1"},{"source":"a","workspace":"ws-2"}"#),
        // An entry behind the first is held to the same rules.
        reach(r#"{"source":"a","workspace":"ws-1"},{"source":"memory","workspace":"ws-2"}"#),
        reach(r#"["team","ws-9","/w",true]"#),
        reach(whole).replace(r#""handle":"h""#, r#""handle":"h","deadline_ms":10"#),
        reach(whole).replace(r#""handle":"h","#, ""),
    ] {
        refused_with_id(&line);
    }
}

#[test]
fn a_false_statement_of_a_reach_entry_reads_as_absent() {
    for (stated, absent) in [
        (
            r#"{"source":"a","workspace":"ws-1","existing_project":false}"#,
            r#"{"source":"a","workspace":"ws-1"}"#,
        ),
        (
            r#"{"source":"a","workspace":"ws-1"},{"source":"b","workspace":"ws-2","directory":"/w","existing_project":false}"#,
            r#"{"source":"a","workspace":"ws-1"},{"source":"b","workspace":"ws-2","directory":"/w"}"#,
        ),
    ] {
        assert_eq!(
            decode_request(reach(stated).as_bytes()),
            Ok(decoded(&reach(absent))),
            "{stated}"
        );
    }
}

/// An `end` holds a `source` or none, a word of the name form that is no source of the contract's own: the decoder
/// refuses `memory` and `host_records` from the line alone, whatever binding the handle names.
#[test]
fn an_end_is_closed_and_names_no_source_of_the_contracts_own() {
    let request = |source: Option<&str>| {
        Request::End(EndRequest {
            request_id: "r-1".to_owned(),
            handle: "h".to_owned(),
            source: source.map(str::to_owned),
        })
    };
    assert_eq!(decoded(END), request(Some("team")));
    let whole = END.replace(r#","source":"team""#, "");
    assert_eq!(decoded(&whole), request(None));
    let long = "s".repeat(64);
    decoded(&END.replace("team", &long));
    for source in [
        r#""memory""#,
        r#""host_records""#,
        &format!(r#""{long}s""#),
        "null",
        r#"["team"]"#,
        r#""team","sources":["team"]"#,
        r#""team","deadline_ms":10"#,
        r#""team","source":"team""#,
    ] {
        refused_with_id(&END.replace(r#""team""#, source));
    }
    refused_with_id(&END.replace(r#""handle":"h","#, ""));
}

/// Rejects another name of a member of a form or of its content, and a form that lacks one of its members. An empty
/// rationale decodes.
#[test]
fn each_form_of_a_write_decodes_to_its_members_and_encodes_back() {
    let content = || MemoryContent {
        category: "DECISION".to_owned(),
        summary: "s".to_owned(),
        rationale: String::new(),
    };
    let (key, revision) = ("k".to_owned(), 0);
    let expected = [
        WriteForm::Put(PutForm { content: content() }),
        WriteForm::Correct(CorrectForm {
            key: key.clone(),
            revision,
            content: content(),
        }),
        WriteForm::Retire(RetireForm {
            key: key.clone(),
            revision,
            order: None,
        }),
        WriteForm::Refer(ReferForm {
            key,
            revision,
            order: 0,
            fields: vec!["f".to_owned(), String::new()],
        }),
    ];
    for (form, expected) in write_forms().iter().zip(expected) {
        let request = Request::Write(WriteRequest {
            request_id: "r-1".to_owned(),
            handle: "h".to_owned(),
            source: "memory".to_owned(),
            write_id: "w".to_owned(),
            deadline_ms: 10,
            form: expected,
        });
        let line = write(form);
        assert_eq!(decoded(&line), request, "{line}");
    }
    let [put, _, retire, refer] = write_forms();
    let no_rationale = put.replace(r#","rationale":"""#, "");
    for form in [
        no_rationale,
        retire.replace(r#","revision":0"#, ""),
        r#""put":{}"#.to_owned(),
        refer.replace(r#","order":0"#, ""),
        refer.replace(r#","fields":["f",""]"#, ""),
    ] {
        refused_with_id(&write(&form));
    }
}

/// A `write` holds one form. A second one, also the same one twice or one that is `null`, and none are refused, and the
/// fault of two forms names the one that stands later in the contract's table, whichever of them the line holds first.
#[test]
fn a_write_of_two_forms_or_of_none_is_refused() {
    let forms = write_forms();
    for (at, one) in forms.iter().enumerate() {
        for (other_at, other) in forms.iter().enumerate() {
            let two = write(&format!("{one},{other}"));
            refused_with_id(&two);
            if at != other_at {
                let later = ["put", "correct", "retire", "refer"][at.max(other_at)];
                faults(&two, "not_one_form", Some(later));
            }
        }
        let other = &forms[(at + 1) % forms.len()];
        let (name, _) = other.split_once(':').unwrap();
        refused_with_id(&write(&format!("{one},{name}:null")));
    }
    refused_with_id(&write(&forms.join(",")));
    let none = write("").replace(r#""deadline_ms":10,"#, r#""deadline_ms":10"#);
    faults(&none, "not_one_form", None);
}

/// A `write_id` is required of a `write` of `host_references` too, where it tells nothing, and a `retire` names its `order`
/// there and for no other source, whose `retire` may not hold a `null` either. Rejects a decoder that reads a missing
/// `order` as 0, and one that passes over an `order` which the source gives no meaning.
#[test]
fn a_write_of_a_reference_names_its_write_id_and_a_retire_its_order() {
    let [.., retire, refer] = write_forms();
    let of =
        |source: &str, form: &str| write(form).replace(r#""memory""#, &format!(r#""{source}""#));
    let ordered = |order: &str| {
        retire.replace(
            r#""revision":0"#,
            &format!(r#""revision":0,"order":{order}"#),
        )
    };
    for form in [&ordered("0"), &refer] {
        let line = of("host_references", form);
        decoded(&line);
        let without = line.replace(r#""write_id":"w","#, "");
        refused_with_id(&without);
        faults(&without, "missing_member", Some("write_id"));
    }
    let unordered = of("host_references", &retire);
    refused_with_id(&unordered);
    faults(&unordered, "out_of_range", Some("retire.order"));
    for source in ["memory", "host_records", "team"] {
        decoded(&of(source, &retire));
        let line = of(source, &ordered("0"));
        refused_with_id(&line);
        faults(&line, "out_of_range", Some("retire.order"));
    }
    for source in ["memory", "host_references"] {
        for order in ["null", r#""1""#, "1.5", "-1", "9007199254740992"] {
            refused_with_id(&of(source, &ordered(order)));
        }
    }
    decoded(&of("host_references", &ordered("9007199254740991")));
}

/// No member of a `write`, of a form or of its content names an authority: each of these, in each of the three objects,
/// is refused as one that no table lists. Rejects a decoder that passes over a member it does not know.
#[test]
fn a_write_holds_no_member_that_names_an_authority() {
    let names = "workspace principal project harness writer source_kind class user";
    for name in names.split(' ') {
        let member = format!(r#""{name}":"x","#);
        for form in write_forms() {
            let line = write(&form);
            let word = form.split('"').nth(1).expect("the form's word");
            for (object, holder) in [
                (r#"{"request_id""#, String::new()),
                (r#"{"content""#, word.to_owned()),
                (r#"{"key""#, word.to_owned()),
                (r#"{"category""#, format!("{word}.content")),
            ] {
                let with = line.replace(object, &format!("{{{member}{}", &object[1..]));
                if with != line {
                    refused_with_id(&with);
                    faults(&with, "unknown_member", Some(&format!("{holder}#1")));
                }
            }
        }
    }
}

/// The tests check each `write` limit at the largest allowed byte length and one byte beyond, using the decoded text.
#[test]
fn each_value_of_a_write_is_held_to_its_bound() {
    let [put, correct, retire, refer] = write_forms();
    let holds = |line: String, is_inside: bool| {
        assert_eq!(decode_request(line.as_bytes()).is_ok(), is_inside);
    };
    let text = |bytes: usize| "\u{e9}".repeat(bytes / 2) + &"x".repeat(bytes % 2);
    let write_ids = [
        (0, false),
        (1, true),
        (127, true),
        (128, true),
        (129, false),
    ];
    for (bytes, is_inside) in write_ids {
        let write_id = format!(r#""write_id":"{}""#, text(bytes));
        let line = write(&put).replace(r#""write_id":"w""#, &write_id);
        holds(line, is_inside);
    }
    for (deadline, is_inside) in [("0", false), ("1", true), ("5000", true), ("5001", false)] {
        let deadline = format!(r#""deadline_ms":{deadline}"#);
        let line = write(&put).replace(r#""deadline_ms":10"#, &deadline);
        holds(line, is_inside);
    }
    for form in [&correct, &retire, &refer] {
        for (bytes, is_inside) in [(0, false), (1, true), (512, true), (513, false)] {
            let key = format!(r#""key":"{}""#, text(bytes));
            holds(write(&form.replace(r#""key":"k""#, &key)), is_inside);
        }
        for (revision, is_inside) in [("9007199254740991", true), ("9007199254740992", false)] {
            let form = form.replace(r#""revision":0"#, &format!(r#""revision":{revision}"#));
            holds(write(&form), is_inside);
        }
    }
    for (order, is_inside) in [("9007199254740991", true), ("9007199254740992", false)] {
        let form = refer.replace(r#""order":0"#, &format!(r#""order":{order}"#));
        holds(write(&form), is_inside);
    }
    for (count, bytes, is_inside) in [
        (0, 0, true),
        (1, 512, true),
        (1, 513, false),
        (16, 512, true),
        (16, 513, false),
        (17, 0, false),
    ] {
        let mut fields = vec![String::new(); count];
        // Spread over two fields where there are two, so the sum alone passes the bound.
        if let [.., other, last] = &mut fields[..] {
            (*other, *last) = (text(bytes / 2), text(bytes - bytes / 2));
        } else if let Some(last) = fields.last_mut() {
            *last = text(bytes);
        }
        let fields = format!(r#""fields":{}"#, json!(fields));
        holds(
            write(&refer.replace(r#""fields":["f",""]"#, &fields)),
            is_inside,
        );
    }
    for form in [&put, &correct] {
        let with = |category: usize, summary: usize, rationale: usize| {
            let [category, summary, rationale] = [category, summary, rationale].map(text);
            let content = format!(
                r#"{{"category":"{category}","summary":"{summary}","rationale":"{rationale}"}}"#
            );
            write(&form.replace(CONTENT, &content))
        };
        for (category, summary, rationale, is_inside) in [
            (0, 1, 0, false),
            (1, 1, 0, true),
            (255, 1, 0, true),
            (256, 1, 0, true),
            (257, 1, 0, false),
            (256, 65_408, 65_407, true),
            (256, 65_408, 65_408, true),
            (256, 65_408, 65_409, false),
            (1, 0, 1, false),
            (1, 131_071, 0, true),
            (1, 131_072, 0, false),
            (1, 1, 131_070, true),
            (1, 1, 131_071, false),
        ] {
            holds(with(category, summary, rationale), is_inside);
        }
        for (category, is_inside) in [
            (" ", false),
            (r"\t\n", false),
            ("\u{3000}", false),
            // It is no `White_Space` of Unicode, though JavaScript trims it.
            ("\u{feff}", true),
            (" x ", true),
        ] {
            let named = format!(r#""category":"{category}""#);
            let form = form.replace(r#""category":"DECISION""#, &named);
            holds(write(&form), is_inside);
        }
    }
}

#[test]
fn find_and_read_hold_no_field_for_a_project_a_user_or_a_harness() {
    for field in ["project", "workspace", "user", "principal", "harness"] {
        refused_with_id(&find(&format!(
            r#""query":"q","sources":["memory"],"limit":1,"deadline_ms":10,"{field}":"x""#
        )));
        refused_with_id(&READ.replace(
            r#""deadline_ms":10"#,
            &format!(r#""deadline_ms":10,"{field}":"x""#),
        ));
        let candidate = format!(
            r#""query":"q","sources":["notes"],"limit":1,"deadline_ms":10,"candidates":[{{"source":"notes","key":"n","revision":0,"fields":["f"],"{field}":"x"}}]"#
        );
        refused_with_id(&find(&candidate));
    }
}

/// No request states what a provider keeps: a member that names a retention class is refused in each of the seven, a
/// `write` of each form among them, and in an entry of a `reach` or of `candidates`, whatever word it holds. Each line
/// without the member decodes. Rejects a request that can raise what is kept.
#[test]
fn a_request_that_names_a_retention_class_is_refused() {
    let find = find(
        r#""query":"q","sources":["host_records"],"limit":1,"deadline_ms":10,"candidates":[{"source":"host_records","key":"k","revision":1,"fields":[]}]"#,
    );
    let reach = reach(&reach_entries(1));
    let bind = BIND.replace("b-1", "r-1");
    let writes = write_forms().map(|form| write(&form));
    let capture = offer(PART);
    let (work, result) = (capture_of(WORK), capture_of(RESULT));
    let rows = [
        (&bind, r#""request_id":"r-1""#),
        (&find, r#""request_id":"r-1""#),
        (&find, r#""key":"k""#),
        (&READ.to_owned(), r#""request_id":"r-1""#),
        (&END.to_owned(), r#""request_id":"r-1""#),
        (&reach, r#""request_id":"r-1""#),
        (&reach, r#""workspace":"ws-0""#),
        (&writes[0], r#""request_id":"r-1""#),
        (&writes[1], r#""request_id":"r-1""#),
        (&writes[2], r#""request_id":"r-1""#),
        (&writes[3], r#""key":"k""#),
        (&capture, r#""request_id":"r-1""#),
        (&capture, r#""by":"user""#),
        (&work, r#""request_id":"r-1""#),
        (&result, r#""work_id":"w""#),
    ];
    for (line, beside) in rows {
        decoded(line);
        for class in ["durable", "reference", "transient"] {
            let named = format!(r#"{beside},"retention":"{class}""#);
            refused_with_id(&line.replacen(beside, &named, 1));
        }
    }
}

#[test]
fn out_of_range_and_ill_typed_values_are_refused_and_each_bound_is_accepted() {
    for limit in ["0", "33", "1.0", "1e1", "-1", "-0", r#""10""#, "null"] {
        refused_with_id(&find_with(limit, "10", "q"));
    }
    refused_with_id(&find(
        r#""query":"q","sources":["memory"],"deadline_ms":10"#,
    ));
    for limit in ["1", "32"] {
        decoded(&find_with(limit, "10", "q"));
    }

    for deadline in ["0", "5001", "1.0", "1e1", "-0", r#""10""#, "null"] {
        refused_with_id(&find_with("1", deadline, "q"));
        refused_with_id(&read_with("k", "0", deadline));
    }
    for deadline in ["1", "5000"] {
        decoded(&find_with("1", deadline, "q"));
        decoded(&read_with("k", "0", deadline));
    }

    for revision in ["9007199254740992", "-0", "1.0", "1e1", r#""0""#, "null"] {
        refused_with_id(&read_with("k", revision, "10"));
    }
    for revision in ["0", "9007199254740991"] {
        decoded(&read_with("k", revision, "10"));
    }

    refused_with_id(&read_with(&"k".repeat(513), "0", "10"));
    refused_with_id(&read_with("", "0", "10"));
    for key in ["k".to_owned(), "k".repeat(512)] {
        decoded(&read_with(&key, "0", "10"));
    }

    refused_with_id(&find_with("1", "10", &"q".repeat(4097)));
    for query in [String::new(), "q".repeat(4096)] {
        decoded(&find_with("1", "10", &query));
    }
}

#[test]
fn handles_and_source_names_are_bounded_in_each_request_that_holds_one() {
    let handle = |handle: &str| {
        [
            find_with("1", "10", "q")
                .replace(r#""handle":"h""#, &format!(r#""handle":"{handle}""#)),
            READ.replace(r#""handle":"h""#, &format!(r#""handle":"{handle}""#)),
            reach(&reach_entries(1)).replace(r#""handle":"h""#, &format!(r#""handle":"{handle}""#)),
            END.replace(r#""handle":"h""#, &format!(r#""handle":"{handle}""#)),
            write(&write_forms()[2]).replace(r#""handle":"h""#, &format!(r#""handle":"{handle}""#)),
            offer(PART).replace(r#""handle":"h""#, &format!(r#""handle":"{handle}""#)),
        ]
    };
    for line in handle("").into_iter().chain(handle(&"h".repeat(129))) {
        refused_with_id(&line);
    }
    for line in handle(&"h".repeat(128)) {
        decoded(&line);
    }

    let sixteen: Vec<String> = (0..16).map(|n| format!(r#""s{n}""#)).collect();
    let seventeen: Vec<String> = (0..17).map(|n| format!(r#""s{n}""#)).collect();
    let sources = |sources: &str| {
        find(&format!(
            r#""query":"q","sources":{sources},"limit":1,"deadline_ms":10"#
        ))
    };
    for list in [
        "[]".to_owned(),
        r#"["memory","memory"]"#.to_owned(),
        r#"["Memory"]"#.to_owned(),
        r#"["m\u00e9moire"]"#.to_owned(),
        format!(r#"["{}"]"#, "s".repeat(65)),
        format!("[{}]", seventeen.join(",")),
    ] {
        refused_with_id(&sources(&list));
    }
    for list in [
        format!(r#"["{}"]"#, "s".repeat(64)),
        format!("[{}]", sixteen.join(",")),
        r#"["notes_2","memory"]"#.to_owned(),
    ] {
        decoded(&sources(&list));
    }
    // Each place that takes a word of the name form refuses every word outside it.
    let long = "s".repeat(65);
    for word in [
        "",
        "Memory",
        "mem-ory",
        "mem ory",
        "mem.ory",
        "m\u{e9}moire",
        "memory\u{663}",
        long.as_str(),
    ] {
        let list = format!(r#"["{word}"]"#);
        refused_with_id(&sources(&list));
        refused_echoing(&BIND.replace(r#"["memory"]"#, &list), "b-1");
        refused_echoing(&BIND.replace(r#"["find","read"]"#, &list), "b-1");
        refused_with_id(&READ.replace(r#""source":"memory""#, &format!(r#""source":"{word}""#)));
        refused_with_id(&reach(&format!(
            r#"{{"source":"{word}","workspace":"ws"}}"#
        )));
        refused_with_id(&END.replace("team", word));
        refused_with_id(&write(&write_forms()[2]).replace("memory", word));
    }
    // A `write` names any source of the form, and the provider denies every one but `memory` and `host_references`.
    for source in ["host_records", "team", &"s".repeat(64)] {
        decoded(&write(&write_forms()[2]).replace("memory", source));
    }
    decoded(&READ.replace(
        r#""source":"memory""#,
        &format!(r#""source":"{}""#, "s".repeat(64)),
    ));
}

/// Rejects a decoder that reads one author as another, that sorts the parts, that takes an id for a text or that keeps no
/// `source` of a part or gives one to a part that states none.
#[test]
fn an_offer_decodes_to_its_parts_in_their_order_and_encodes_back() {
    let line = offer(
        r#"{"id":"b","by":"tool","text":"one","source":"team"},{"id":"a","by":"user","text":"two"},{"id":"c","by":"assistant","text":"one","source":"memory"}"#,
    );
    let part = |id: &str, by, text: &str, source: Option<&str>| Part {
        id: id.to_owned(),
        by,
        text: text.to_owned(),
        source: source.map(str::to_owned),
    };
    let parts = vec![
        part("b", Author::Tool, "one", Some("team")),
        part("a", Author::User, "two", None),
        part("c", Author::Assistant, "one", Some("memory")),
    ];
    let request = Request::Capture(CaptureRequest {
        request_id: "r-1".to_owned(),
        handle: "h".to_owned(),
        deadline_ms: 10,
        form: CaptureForm::Offer(OfferForm { parts }),
    });
    assert_eq!(decoded(&line), request);
}

/// Rejects a decoder that takes the `work_id` for the `output`, one of the two forms for the other, or one outcome for
/// another.
#[test]
fn a_work_and_a_result_decode_to_their_forms_and_encode_back() {
    let request = |form| {
        Request::Capture(CaptureRequest {
            request_id: "r-1".to_owned(),
            handle: "h".to_owned(),
            deadline_ms: 10,
            form,
        })
    };
    let work = request(CaptureForm::Work(WorkForm {}));
    assert_eq!(decoded(&capture_of(WORK)), work);
    let result = |result| {
        let work_id = "w".to_owned();
        request(CaptureForm::Result(ResultForm { work_id, result }))
    };
    let output = WorkResult::Output("o".to_owned());
    assert_eq!(decoded(&capture_of(RESULT)), result(output));
    for (word, outcome) in [
        ("refused", WorkOutcome::Refused),
        ("cancelled", WorkOutcome::Cancelled),
        ("failed", WorkOutcome::Failed),
    ] {
        let line = capture_of(&format!(r#""result":{{"work_id":"w","outcome":"{word}"}}"#));
        assert_eq!(decoded(&line), result(WorkResult::Outcome(outcome)));
    }
}

/// The bounds count bytes, and an output may be empty. Rejects a bound off by one and one that counts characters.
#[test]
fn each_value_of_a_result_is_held_to_its_bound() {
    for (work_id, output, is_inside) in [
        (String::new(), String::new(), false),
        ("w".to_owned(), String::new(), true),
        ("w".repeat(128), "o".repeat(131_072), true),
        ("w".repeat(129), String::new(), false),
        ("\u{e9}".repeat(65), String::new(), false),
        ("w".to_owned(), "o".repeat(131_073), false),
        ("w".to_owned(), "\u{e9}".repeat(65_536), true),
        ("w".to_owned(), "\u{e9}".repeat(65_537), false),
    ] {
        let form = format!(r#""result":{{"work_id":"{work_id}","output":"{output}"}}"#);
        let line = capture_of(&form);
        if is_inside {
            decoded(&line);
        } else {
            refused_with_id(&line);
            let is_named = (1..=128).contains(&work_id.len());
            let member = if is_named { "output" } else { "work_id" };
            faults(&line, "out_of_range", Some(&format!("result.{member}")));
        }
        // An outcome lifts no bound of the name beside it.
        let form = format!(r#""result":{{"work_id":"{work_id}","outcome":"failed"}}"#);
        let line = capture_of(&form);
        if (1..=128).contains(&work_id.len()) {
            decoded(&line);
        } else {
            refused_with_id(&line);
            faults(&line, "out_of_range", Some("result.work_id"));
        }
    }
}

/// A `capture` holds one form, an object, and a `result` one of `output` and `outcome`. Rejects a decoder that takes the
/// first form and passes over a second, one that takes a member of a `work`, and one that takes a `result` of both answers,
/// of none or of an `outcome` that is none of the contract's three words, the words that an answer carries among them.
#[test]
fn a_capture_of_two_forms_of_none_or_of_a_form_out_of_its_shape_is_refused() {
    let one = format!(r#""offer":{{"parts":[{PART}]}}"#);
    let and = |other: &str| format!("{one},{other}");
    let (unknown, repeated) = ("unknown_member", "repeated_member");
    let of_result = Some("result.outcome");
    let outcome = |word| format!(r#""result":{{"work_id":"w","outcome":"{word}"}}"#);
    for (form, what, member) in [
        (and(WORK), "not_one_form", Some("work")),
        (and(RESULT), "not_one_form", Some("result")),
        (format!("{RESULT},{WORK}"), "not_one_form", Some("result")),
        (
            format!("{one},{WORK},{RESULT}"),
            "not_one_form",
            Some("work"),
        ),
        (and(&one), repeated, Some("offer")),
        (format!("{WORK},{WORK}"), repeated, Some("work")),
        (format!("{RESULT},{RESULT}"), repeated, Some("result")),
        (
            r#""work":{"work_id":"w"}"#.to_owned(),
            unknown,
            Some("work#1"),
        ),
        (r#""work":[]"#.to_owned(), "wrong_type", Some("work")),
        (r#""work":null"#.to_owned(), "wrong_type", Some("work")),
        (r#""work":true"#.to_owned(), "wrong_type", Some("work")),
        (r#""result":null"#.to_owned(), "wrong_type", Some("result")),
        (
            r#""result":["w","o"]"#.to_owned(),
            "wrong_type",
            Some("result"),
        ),
        (
            r#""result":{"work_id":"w","output":null}"#.to_owned(),
            "wrong_type",
            Some("result.output"),
        ),
        (
            r#""result":{"work_id":"w"}"#.to_owned(),
            "not_one_form",
            Some("result"),
        ),
        (
            r#""result":{"output":"o"}"#.to_owned(),
            "missing_member",
            Some("result.work_id"),
        ),
        (
            r#""result":{"work_id":"w","output":"o","outcome":"refused"}"#.to_owned(),
            "not_one_form",
            of_result,
        ),
        (
            r#""result":{"work_id":"w","outcome":"failed","outcome":"failed"}"#.to_owned(),
            repeated,
            of_result,
        ),
        (
            r#""result":{"work_id":"w","outcome":null}"#.to_owned(),
            "wrong_type",
            of_result,
        ),
        (
            r#""result":{"work_id":"w","outcome":7}"#.to_owned(),
            "wrong_type",
            of_result,
        ),
        (outcome("taken"), "out_of_range", of_result),
        (outcome("Refused"), "out_of_range", of_result),
        (outcome("canceled"), "out_of_range", of_result),
        (outcome(""), "out_of_range", of_result),
        (
            r#""result":{"outcome":"refused"}"#.to_owned(),
            "missing_member",
            Some("result.work_id"),
        ),
        (
            format!(r#""offer":[[{PART}]]"#),
            "wrong_type",
            Some("offer"),
        ),
        (r#""offer":"parts""#.to_owned(), "wrong_type", Some("offer")),
        (r#""offer":null"#.to_owned(), "wrong_type", Some("offer")),
        (
            r#""offer":{}"#.to_owned(),
            "missing_member",
            Some("offer.parts"),
        ),
        (
            format!(r#""offer":{{"parts":{PART}}}"#),
            "wrong_type",
            Some("offer.parts"),
        ),
        (
            format!(r#""offer":{{"parts":[{PART}],"source":"memory"}}"#),
            "unknown_member",
            Some("offer#2"),
        ),
    ] {
        let line = capture_of(&form);
        refused_with_id(&line);
        faults(&line, what, member);
    }
    let none = capture_of("").replace(r#""deadline_ms":10,"#, r#""deadline_ms":10"#);
    refused_with_id(&none);
    faults(&none, "not_one_form", None);
}

/// Every part states one author, a word of the contract as a string. Rejects a decoder that supplies an author where a
/// part states none, that takes one of two or the one of a list, and one that reads a word in other letters.
#[test]
fn a_part_of_no_author_of_two_or_of_an_undefined_word_is_refused() {
    for (by, what) in [
        ("", "missing_member"),
        (r#""by":["user","tool"]"#, "wrong_type"),
        (r#""by":["user"]"#, "wrong_type"),
        (r#""by":"user","by":"tool""#, "repeated_member"),
        (r#""by":"system""#, "out_of_range"),
        (r#""by":"User""#, "out_of_range"),
        (r#""by":"""#, "out_of_range"),
        (r#""by":null"#, "wrong_type"),
        (r#""by":0"#, "wrong_type"),
        (r#""by":{"user":null}"#, "wrong_type"),
    ] {
        // The author at fault stands ahead of the text and as the part's last member, behind which the decode reads on.
        let comma = if by.is_empty() { "" } else { "," };
        let ahead = PART.replace(r#""by":"user","#, &format!("{by}{comma}"));
        let last = format!(r#"{{"id":"p-1","text":"t"{comma}{by}}}"#);
        for part in [ahead, last] {
            // The part at fault stands alone and behind a whole one.
            for (at, parts) in [part.clone(), format!("{},{part}", parts(1, 1))]
                .iter()
                .enumerate()
            {
                let line = offer(parts);
                refused_with_id(&line);
                faults(&line, what, Some(&format!("offer.parts[{at}].by")));
            }
        }
    }
}

/// The bounds count parts, the bytes of an id and the bytes of all texts together. Rejects a bound off by one, one that
/// counts characters, one that holds each text alone to the bound of all, and one that takes an empty text beside another.
#[test]
fn each_value_of_an_offer_is_held_to_its_bound() {
    let holds = |line: &str, is_inside: bool| {
        if is_inside {
            decoded(line);
        } else {
            refused_with_id(line);
        }
    };
    let of_id = |id: &str| offer(&PART.replace("p-1", id));
    let of_text =
        |text: &str| offer(&PART.replace(r#""text":"t""#, &format!(r#""text":"{text}""#)));
    for (count, is_inside) in [(0, false), (1, true), (32, true), (33, false)] {
        holds(&offer(&parts(count, 1)), is_inside);
    }
    for (id, is_inside) in [
        (String::new(), false),
        ("i".repeat(128), true),
        ("i".repeat(129), false),
        ("\u{e9}".repeat(64), true),
        ("\u{e9}".repeat(65), false),
    ] {
        holds(&of_id(&id), is_inside);
    }
    for (text, is_inside) in [
        (String::new(), false),
        (" ".to_owned(), true),
        ("x".repeat(65_536), true),
        ("x".repeat(65_537), false),
        ("\u{e9}".repeat(32_768), true),
        ("\u{e9}".repeat(32_769), false),
    ] {
        holds(&of_text(&text), is_inside);
    }
    // 32 texts of 2,048 bytes fill the bound, and one byte more in one of them passes it.
    let full = parts(32, 2_048);
    holds(&offer(&full), true);
    holds(&offer(&full.replacen("xx", "xxx", 1)), false);
    let two = parts(2, 1);
    holds(&offer(&two), true);
    holds(
        &offer(&two.replacen(r#""text":"x""#, r#""text":"""#, 1)),
        false,
    );
    // An id stands once, whatever else the two parts say.
    let other = r#"{"id":"p-1","by":"tool","text":"u"}"#;
    holds(&offer(&format!("{PART},{other}")), false);
    holds(
        &offer(&format!("{PART},{}", other.replace("p-1", "P-1"))),
        true,
    );
    for (deadline, is_inside) in [("0", false), ("1", true), ("5000", true), ("5001", false)] {
        let deadline = format!(r#""deadline_ms":{deadline}"#);
        holds(
            &offer(PART).replace(r#""deadline_ms":10"#, &deadline),
            is_inside,
        );
    }
}

/// A `result` of no answer names the `result`, and one of both its second, wherever it stands in its line and whatever
/// stands between it and the next member, which is at no fault.
#[test]
fn a_count_of_answers_is_told_wherever_the_result_stands() {
    let both = RESULT.replace('}', r#","outcome":"failed"}"#);
    for (form, member) in [
        (r#""result":{"work_id":"w"}"#, "result"),
        (both.as_str(), "result.outcome"),
    ] {
        for ahead_of_the_next in [",", " ,"] {
            let line = capture_of(form);
            let deadline = r#","deadline_ms":10,"#;
            let first = format!(",{form}{ahead_of_the_next}\"deadline_ms\":10");
            let line = line.replace(&format!("{deadline}{form}"), &first);
            refused_with_id(&line);
            faults(&line, "not_one_form", Some(member));
        }
    }
}

/// A part's `source` is one word of the form of a source name, whichever it is: what a binding makes of it is the
/// provider's to say. Rejects a decoder that holds it to the contract's own two names or takes any string.
#[test]
fn a_part_names_any_source_of_the_name_form_and_one_alone() {
    let of_source = |source: &str| {
        offer(&PART.replace(r#""text":"t""#, &format!(r#""text":"t","source":{source}"#)))
    };
    let longest = format!("\"{}\"", "s".repeat(64));
    for source in [r#""memory""#, r#""host_records""#, r#""team_2""#, &longest] {
        decoded(&of_source(source));
    }
    let too_long = format!("\"{}\"", "s".repeat(65));
    let twice = r#""memory","source":"memory""#;
    for (source, what) in [
        (r#""""#, "out_of_range"),
        (r#""Memory""#, "out_of_range"),
        (r#""te am""#, "out_of_range"),
        (&too_long, "out_of_range"),
        ("null", "wrong_type"),
        (r#"["memory"]"#, "wrong_type"),
        (twice, "repeated_member"),
    ] {
        let line = of_source(source);
        refused_with_id(&line);
        faults(&line, what, Some("offer.parts[0].source"));
    }
    // The derive refuses `null` by its JSON type, so that refusal does not rest on the check of the encoded form alone:
    // a derive that read it as no source would pass the row above.
    let null = serde_json::from_str::<Request>(&of_source("null"));
    assert!(null.is_err(), "the derive reads `null` as no source");
}

/// No member of a `capture`, of its form or of a part names an authority or turns a word on: each of these, in each
/// object of each form, is refused as one that no table lists. A part alone may name a `source`, and gains nothing by it.
#[test]
fn a_capture_holds_no_member_that_names_an_authority() {
    let names =
        "workspace principal host_session project harness model credential source operations user";
    let lines = [offer(PART), capture_of(WORK), capture_of(RESULT)];
    let objects = [
        (&lines[0], r#"{"request_id""#, "#1"),
        (&lines[0], r#"{"parts""#, "offer#1"),
        (&lines[0], r#"{"id""#, "offer.parts[0]#1"),
        (&lines[1], r#"{"request_id""#, "#1"),
        (&lines[1], "{}", "work#1"),
        (&lines[2], r#"{"request_id""#, "#1"),
        (&lines[2], r#"{"work_id""#, "result#1"),
    ];
    for name in names.split(' ') {
        for (line, object, member) in objects {
            decoded(line);
            if name == "source" && object == r#"{"id""# {
                continue;
            }
            let comma = if object == "{}" { "" } else { "," };
            let with = format!(r#"{{"{name}":"x"{comma}{}"#, &object[1..]);
            let with = line.replace(object, &with);
            assert_ne!(with, *line);
            refused_with_id(&with);
            faults(&with, "unknown_member", Some(member));
        }
    }
}

/// Only a `capture` hands a part in, asks for work or ends a lease: a Find, a Read, a `write`, a `reach` and an `end` that
/// carries a whole form is refused for that member.
#[test]
fn a_form_of_a_capture_in_any_other_request_is_refused() {
    let form = format!(r#""offer":{{"parts":[{PART}]}}"#);
    let find = find_with("1", "10", "q");
    let writes = write_forms().map(|form| write(&form));
    let others = [
        find,
        READ.to_owned(),
        reach(&reach_entries(1)),
        END.to_owned(),
    ];
    for line in others.into_iter().chain(writes) {
        decoded(&line);
        for form in [form.as_str(), WORK, RESULT] {
            decoded(&capture_of(form));
            let with = line.replace(r#""handle":"h""#, &format!(r#""handle":"h",{form}"#));
            refused_with_id(&with);
            faults(&with, "unknown_member", Some("#3"));
        }
    }
}

#[test]
fn a_request_id_out_of_bounds_is_refused_and_not_echoed() {
    for request_id in [String::new(), "r".repeat(129)] {
        refused_without_id(&READ.replace("r-1", &request_id));
        // The line fails its shape as well, so the id is weighed by the refusal's own reading of the line.
        refused_without_id(
            &READ
                .replace("r-1", &request_id)
                .replace(r#""key":"k""#, r#""key":"k","x":1"#),
        );
    }
    for request_id in ["r".to_owned(), "r".repeat(128)] {
        assert_eq!(
            decoded(&READ.replace("r-1", &request_id)).request_id(),
            request_id
        );
    }
    let multibyte = "\u{e9}".repeat(64);
    assert_eq!(multibyte.len(), 128);
    decoded(&READ.replace("r-1", &multibyte));
    refused_without_id(&READ.replace("r-1", &format!("{multibyte}r")));
}

#[test]
fn byte_bounds_count_the_decoded_text_and_escapes_decode() {
    let accented = "\u{e9}".repeat(2048);
    decoded(&find_with("1", "10", &accented));
    refused_with_id(&find_with("1", "10", &format!("{accented}q")));
    let escaped = "\\u0041".repeat(4096);
    let Request::Find(find) = decoded(&find_with("1", "10", &escaped)) else {
        panic!("a Find line decodes as Find")
    };
    assert_eq!(find.query, "A".repeat(4096));
    refused_with_id(&find_with("1", "10", &format!("{escaped}A")));
    let Request::Read(read) = decoded(&read_with(r#"a\"b\nc"#, "0", "10")) else {
        panic!("a Read line decodes as Read")
    };
    assert_eq!(read.key, "a\"b\nc");
    // A directory and a candidate's fields are bounded by checks of their own, and those count bytes as well.
    let directory =
        |directory: &str| BIND.replace(r#""s-3""#, &format!(r#""s-3","directory":"{directory}""#));
    decoded(&directory(&format!("/{}d", "\u{e9}".repeat(2047))));
    refused_echoing(&directory(&format!("/{}", "\u{e9}".repeat(2048))), "b-1");
    let fields = |fields: &str| {
        self::find(&format!(
            r#""query":"q","sources":["notes"],"limit":1,"deadline_ms":10,"candidates":[{{"source":"notes","key":"n","revision":0,"fields":{fields}}}]"#
        ))
    };
    decoded(&fields(&format!(r#"["{}"]"#, "\u{e9}".repeat(2048))));
    refused_with_id(&fields(&format!(r#"["{}","f"]"#, "\u{e9}".repeat(2048))));
}

#[test]
fn unknown_repeated_missing_and_misshapen_fields_are_refused() {
    refused_with_id(&find(
        r#""query":"q","sources":["memory"],"limit":1,"deadline_ms":10,"score":1"#,
    ));
    refused_with_id(&find(
        r#""query":"q","sources":["memory"],"limit":1,"limit":2,"deadline_ms":10"#,
    ));
    refused_with_id(
        r#"{"read":{"request_id":"r-1","handle":"h","source":"memory","key":"k","deadline_ms":10}}"#,
    );
    refused_without_id(
        r#"{"read":{"request_id":"r-1","handle":"h","source":"memory","key":"k","revision":0,"deadline_ms":10},"find":{}}"#,
    );
    refused_without_id(&READ.replace(
        r#""request_id":"r-1","#,
        r#""request_id":"r-1","request_id":"r-2","#,
    ));
    // Of these the first four are words of Bind's `operations` that no request stands behind. Each is refused alone and
    // around the members of a whole Find and of a whole Read, so that it is the name that the line is refused for.
    let whole = find_with("5", "10", "q");
    decoded(&whole);
    decoded(READ);
    for word in ["select", "summarize", "edit", "infer", "erase"] {
        for line in [
            format!(r#"{{"{word}":{{"request_id":"r-1"}}}}"#),
            whole.replacen("find", word, 1),
            READ.replacen("read", word, 1),
        ] {
            refused_with_id(&line);
            faults(&line, "no_operation", None);
        }
    }
    refused_with_id(r#"{"later_operation":{"x":[1],"request_id":"r-1"}}"#);
    refused_without_id(r#"{"later":{"request_id":"r-1"},"later":{"request_id":"r-2"}}"#);
    refused_without_id(r#"{"read":{"request_id":"r-1"},"read":{"request_id":"r-1"}}"#);
    for line in ["[]", "", "not json", "{}"] {
        refused_without_id(line);
    }
    // A request object is a JSON object; the same values in an array are refused and yield no request id.
    for line in [
        r#"{"read":["r-1","h","memory","k",0,10]}"#,
        r#"{"find":["r-1","h","q",["memory"],1,10]}"#,
        r#"{"bind":["b-1",[1],"ws","p","s",["memory"],["find"]]}"#,
        r#"{"read":["r-1"]}"#,
    ] {
        refused_without_id(line);
    }
    refused_with_id(&find(
        r#""query":"q","sources":["notes"],"limit":1,"deadline_ms":10,"candidates":[["notes","n-1",4,["f"]]]"#,
    ));
    // An optional member is left out, never null.
    refused_with_id(&find(
        r#""query":"q","sources":["memory"],"limit":1,"deadline_ms":10,"candidates":null"#,
    ));
}

#[test]
fn a_line_that_is_not_utf8_is_refused_unread() {
    let mut line = READ
        .replace(r#""key":"k""#, r#""key":"k","zz":"?""#)
        .into_bytes();
    let mark = line.iter().position(|byte| *byte == b'?').unwrap();
    line[mark] = 0xff;
    assert_eq!(decode_request(&line), Err(Malformed { request_id: None }));
}

#[test]
fn bind_refuses_what_its_fields_do_not_allow() {
    let bind_with = |from: &str, to: &str| {
        assert!(BIND.contains(from), "{from}");
        BIND.replace(from, to)
    };
    let seventeen: Vec<String> = (1..=17).map(|n| n.to_string()).collect();
    let refusals = [
        bind_with("[1,2]", "[]"),
        bind_with("[1,2]", "[0,1]"),
        bind_with("[1,2]", "[1,1]"),
        bind_with("[1,2]", "[1.5]"),
        bind_with("[1,2]", "[4294967296]"),
        bind_with("[1,2]", &format!("[{}]", seventeen.join(","))),
        bind_with(r#""ws-7""#, r#""""#),
        bind_with(r#""ws-7""#, &format!(r#""{}""#, "w".repeat(257))),
        bind_with(r#""p-1""#, r#""""#),
        bind_with(r#""p-1""#, &format!(r#""{}""#, "a".repeat(257))),
        bind_with(r#""s-3""#, r#""""#),
        bind_with(r#""s-3""#, &format!(r#""{}""#, "s".repeat(257))),
        bind_with(r#"["memory"]"#, "[]"),
        bind_with(r#"["memory"]"#, r#"["Memory"]"#),
        bind_with(r#"["memory"]"#, r#"["memory","memory"]"#),
        bind_with(r#"["find","read"]"#, "[]"),
        bind_with(r#"["find","read"]"#, r#"["find","find"]"#),
        bind_with(r#"["find","read"]"#, r#"["Find"]"#),
        bind_with(r#"["find","read"]"#, r#"["f\u00efnd"]"#),
        bind_with(r#"["memory"]"#, r#"["m\u00e9moire"]"#),
        bind_with(r#"["find","read"]"#, r#"["find",""]"#),
        bind_with(r#""s-3""#, r#""s-3","existing_project":true"#),
        bind_with(r#""s-3""#, r#""s-3","directory":"work/app""#),
        bind_with(r#""s-3""#, r#""s-3","directory":"/a\u0000b""#),
        bind_with(
            r#""s-3""#,
            &format!(r#""s-3","directory":"/{}""#, "d".repeat(4096)),
        ),
        bind_with(r#""s-3""#, r#""s-3","directory":null"#),
        bind_with(
            r#""s-3""#,
            r#""s-3","directory":"/w","existing_project":null"#,
        ),
        bind_with(r#""s-3""#, r#""s-3","project":"/w""#),
    ];
    for line in refusals {
        refused_echoing(&line, "b-1");
    }
    decoded(&bind_with(r#""p-1""#, &format!(r#""{}""#, "a".repeat(256))));
    decoded(&bind_with(r#""s-3""#, &format!(r#""{}""#, "s".repeat(256))));
    decoded(&bind_with(
        r#""ws-7""#,
        &format!(r#""{}""#, "w".repeat(256)),
    ));
    decoded(&bind_with("[1,2]", "[4294967295]"));
    let sixteen: Vec<String> = (1..=16).map(|n| n.to_string()).collect();
    decoded(&bind_with("[1,2]", &format!("[{}]", sixteen.join(","))));
    decoded(&bind_with(
        r#""s-3""#,
        &format!(r#""s-3","directory":"/{}""#, "d".repeat(4095)),
    ));
}

#[test]
fn bind_takes_operation_words_a_later_version_defines_and_allows_only_the_words_it_names() {
    let line = BIND.replace(r#"["find","read"]"#, r#"["find","erase"]"#);
    let Request::Bind(bind) = decoded(&line) else {
        panic!("a Bind line decodes as Bind")
    };
    assert!(bind.allows(Operation::Find));
    assert!(!bind.allows(Operation::Read) && !bind.allows(Operation::Write));
    let writes = BIND.replace(r#"["find","read"]"#, r#"["write"]"#);
    let Request::Bind(bind) = decoded(&writes) else {
        panic!("a Bind line decodes as Bind")
    };
    assert!(bind.allows(Operation::Write) && !bind.allows(Operation::Find));
    let four = [
        ("capture", Operation::Capture),
        ("select", Operation::Select),
        ("summarize", Operation::Summarize),
        ("edit", Operation::Edit),
    ];
    for (word, operation) in four {
        let Request::Bind(bind) =
            decoded(&BIND.replace(r#"["find","read"]"#, &format!(r#"["{word}","infer"]"#)))
        else {
            panic!("a Bind line decodes as Bind")
        };
        let allowed = four.into_iter().filter(|(_, other)| bind.allows(*other));
        assert_eq!(allowed.collect::<Vec<_>>(), [(word, operation)]);
    }
    // A word that only begins or ends like an operation's word allows neither operation.
    let near = BIND.replace(
        r#"["find","read"]"#,
        r#"["finder","find2","rea","read_all","unread"]"#,
    );
    let Request::Bind(bind) = decoded(&near) else {
        panic!("a Bind line decodes as Bind")
    };
    assert!(!bind.allows(Operation::Find) && !bind.allows(Operation::Read));
    let words = |count: usize| {
        (0..count)
            .map(|n| format!(r#""w{n}""#))
            .collect::<Vec<_>>()
            .join(",")
    };
    for list in [
        format!("[{}]", words(16)),
        format!(r#"["{}"]"#, "w".repeat(64)),
    ] {
        decoded(&BIND.replace(r#"["find","read"]"#, &list));
        decoded(&BIND.replace(r#"["memory"]"#, &list));
    }
    for list in [
        format!("[{}]", words(17)),
        format!(r#"["{}"]"#, "w".repeat(65)),
    ] {
        refused_echoing(&BIND.replace(r#"["find","read"]"#, &list), "b-1");
        refused_echoing(&BIND.replace(r#"["memory"]"#, &list), "b-1");
    }
}

#[test]
fn the_request_id_is_read_past_an_unknown_deep_value_and_only_as_a_string() {
    let deep = format!("{}0{}", "[".repeat(200), "]".repeat(200));
    refused_with_id(&READ.replace(r#""key":"k""#, &format!(r#""key":"k","x":{deep}"#)));
    refused_without_id(&READ.replace(r#""request_id":"r-1""#, r#""request_id":7"#));
    refused_without_id(&READ.replace(r#""request_id":"r-1""#, r#""request_id":null"#));
}

#[test]
fn candidates_are_bounded_and_belong_to_a_requested_source() {
    let with = |candidates: &str| {
        find(&format!(
            r#""query":"q","sources":["notes"],"limit":1,"deadline_ms":10,"candidates":[{candidates}]"#
        ))
    };
    let entry = |key: &str, revision: &str, fields: &str| {
        format!(r#"{{"source":"notes","key":"{key}","revision":{revision},"fields":{fields}}}"#)
    };
    let many = |count: usize| {
        (0..count)
            .map(|key| entry(&format!("n-{key}"), "0", r#"["f"]"#))
            .collect::<Vec<_>>()
            .join(",")
    };
    decoded(&with(&many(1024)));
    refused_with_id(&with(&many(1025)));
    decoded(&with(""));
    refused_with_id(&with(&format!(
        "{},{}",
        entry("n-1", "0", r#"["f"]"#),
        entry("n-1", "1", r#"["g"]"#)
    )));
    decoded(&with(&entry("n-1", "0", "[]")));
    refused_with_id(&with(
        &entry("n-1", "0", r#"["f"]"#).replace(r#""source":"notes""#, r#""source":"memory""#),
    ));
    refused_with_id(&with(
        &entry("n-1", "0", r#"["f"]"#).replace(r#""revision":0"#, r#""revision":0,"revision":1"#),
    ));
    refused_with_id(&with(&entry("", "0", r#"["f"]"#)));
    refused_with_id(&with(&entry(&"k".repeat(513), "0", r#"["f"]"#)));
    refused_with_id(&with(&entry("n-1", "9007199254740992", r#"["f"]"#)));
    for revision in ["-0", "1.0", "1e1", r#""0""#, "null"] {
        let line = with(&entry("n-1", revision, r#"["f"]"#));
        refused_with_id(&line);
        // The derive refuses each by its JSON type, so the refusal does not rest on the check of the encoded form
        // alone: a derive that read a quoted number or `null` as a revision would pass the line above.
        assert!(
            serde_json::from_str::<Request>(&line).is_err(),
            "the derive reads {revision} as a revision"
        );
    }
    decoded(&with(&entry(
        &"k".repeat(512),
        "9007199254740991",
        r#"["f"]"#,
    )));
    let split = format!(r#"["{}","{}"]"#, "a".repeat(2048), "b".repeat(2048));
    decoded(&with(&entry("n-1", "0", &split)));
    let over = format!(r#"["{}","{}"]"#, "a".repeat(2048), "b".repeat(2049));
    refused_with_id(&with(&entry("n-1", "0", &over)));
    let sixteen = format!("[{}]", vec![r#""f""#; 16].join(","));
    decoded(&with(&entry("n-1", "0", &sixteen)));
    let seventeen = format!("[{}]", vec![r#""f""#; 17].join(","));
    refused_with_id(&with(&entry("n-1", "0", &seventeen)));
}

#[test]
fn a_line_at_the_bound_with_its_newline_decodes_and_a_longer_one_is_refused_unread() {
    // The padding stands before the request, so the line's last byte at the bound is the request's own.
    let padded = |total: usize| format!("{}{READ}", " ".repeat(total - READ.len()));
    let bound = portable_contract::MAX_LINE_BYTES;
    assert_eq!(bound, 16_777_216);
    let read = decoded(READ);
    assert_eq!(
        decode_request(padded(bound - 1).as_bytes()),
        Ok(read.clone()),
        "with its newline, the line holds the bound"
    );
    assert_eq!(
        decode_request(format!("{}\n", padded(bound - 1)).as_bytes()),
        Ok(read),
        "the line may be given with its newline"
    );
    assert_eq!(
        decode_request(padded(bound).as_bytes()),
        Err(Malformed { request_id: None })
    );
    assert_eq!(
        decode_request(format!("{}\n", padded(bound)).as_bytes()),
        Err(Malformed { request_id: None })
    );
    // The carriage return counts toward the bound: at the bound with it the line decodes, one byte over it is
    // refused unread.
    assert_eq!(
        decode_request(format!("{}\r\n", padded(bound - 2)).as_bytes()),
        Ok(decoded(READ))
    );
    assert_eq!(
        decode_request(format!("{}\r\n", padded(bound - 1)).as_bytes()),
        Err(Malformed { request_id: None })
    );
    // One line feed ends the line, and a second is a line feed within it.
    assert_eq!(
        decode_request(format!("{READ}\n\n").as_bytes()),
        Err(Malformed { request_id: None })
    );
    // The bound counts bytes: a line that holds one character of two bytes is refused at the bound's bytes, where it
    // holds one character fewer, and decodes one byte shorter.
    let wide = READ.replace(r#""key":"k""#, r#""key":"é""#);
    let padded = |total: usize| format!("{}{wide}", " ".repeat(total - wide.len()));
    assert_eq!(
        decode_request(padded(bound - 1).as_bytes()),
        Ok(decoded(&wide))
    );
    assert_eq!(
        decode_request(padded(bound).as_bytes()),
        Err(Malformed { request_id: None })
    );
}

#[test]
fn the_request_id_of_each_operation_is_bounded_and_read_back() {
    let find = find_with("1", "10", "q");
    let bind = BIND.replace("b-1", "r-1");
    let write = write(&write_forms()[2]);
    let reach = reach(&reach_entries(1));
    for line in [bind, find, reach, END.to_owned(), write, offer(PART)] {
        for request_id in [String::new(), "r".repeat(129)] {
            refused_without_id(&line.replace("r-1", &request_id));
        }
        for request_id in ["r".to_owned(), "r".repeat(128)] {
            assert_eq!(
                decoded(&line.replace("r-1", &request_id)).request_id(),
                request_id
            );
        }
    }
}

#[test]
fn key_order_whitespace_and_escapes_carry_no_meaning_and_the_id_is_read_wherever_it_stands() {
    let reordered = "{ \"read\" : { \"deadline_ms\" : 10 ,\t \"revision\" : 0 , \"key\" : \"k\" , \"source\" : \"memory\" , \"handle\" : \"h\" , \"request_id\" : \"r-1\" } }";
    assert_eq!(decode_request(reordered.as_bytes()), Ok(decoded(READ)));
    let unknown_first = r#"{"read":{"x":1,"handle":"h","source":"memory","key":"k","revision":0,"deadline_ms":10,"request_id":"r\u002d1"}}"#;
    refused_echoing(unknown_first, "r-1");
    let escaped_bound = format!(
        r#"{{"read":{{"x":1,"handle":"h","source":"memory","key":"k","revision":0,"deadline_ms":10,"request_id":"{}"}}}}"#,
        "\\u0072".repeat(128)
    );
    refused_echoing(&escaped_bound, &"r".repeat(128));
    refused_without_id(&format!("{READ} {READ}"));
    refused_without_id(&format!("{READ}x"));
    let split = READ.replace(r#""key":"k","#, "\"key\":\"k\",\n");
    refused_without_id(&split);
    refused_without_id(&format!("{split}\n"));
    refused_without_id(&format!("{READ}\n{READ}"));
    let escaped_line_feed = READ.replace(r#""key":"k""#, r#""key":"k\nl""#);
    let Ok(Request::Read(read)) = decode_request(escaped_line_feed.as_bytes()) else {
        panic!("{escaped_line_feed} is refused")
    };
    assert_eq!(read.key, "k\nl");
}

#[test]
fn candidates_of_two_sources_may_share_a_key_and_each_holds_its_own_field_bytes() {
    let fields = format!(r#"["{}"]"#, "f".repeat(4096));
    let line = find(&format!(
        r#""query":"q","sources":["notes","tickets"],"limit":1,"deadline_ms":10,"candidates":[{{"source":"notes","key":"k","revision":0,"fields":{fields}}},{{"source":"tickets","key":"k","revision":0,"fields":{fields}}}]"#
    ));
    let Request::Find(find) = decoded(&line) else {
        panic!("a Find line decodes as Find")
    };
    assert_eq!(find.candidates.map(|candidates| candidates.len()), Some(2));
}

#[test]
fn a_false_statement_reads_as_absent_and_maps_nothing() {
    let unmapped = decode_request(BIND.as_bytes()).unwrap();
    let with_false = BIND.replace(r#""s-3""#, r#""s-3","existing_project":false"#);
    assert_eq!(decode_request(with_false.as_bytes()), Ok(unmapped));
    let directory = BIND.replace(r#""s-3""#, r#""s-3","directory":"/w""#);
    let directory_and_false = BIND.replace(
        r#""s-3""#,
        r#""s-3","directory":"/w","existing_project":false"#,
    );
    let Ok(Request::Bind(bind)) = decode_request(directory_and_false.as_bytes()) else {
        panic!("{directory_and_false} is refused")
    };
    assert!(!bind.existing_project);
    assert_eq!(Request::Bind(bind), decoded(&directory));
    refused_echoing(
        &BIND.replace(
            r#""s-3""#,
            r#""s-3","existing_project":false,"existing_project":false"#,
        ),
        "b-1",
    );
}

#[test]
fn an_escape_of_a_surrogate_outside_a_pair_is_no_text() {
    let Request::Find(find) = decoded(&find_with("1", "10", r"\ud83d\ude00")) else {
        panic!("a Find line decodes as Find")
    };
    assert_eq!(find.query, "\u{1f600}");
    assert_eq!(find.query.len(), 4);
    let pairs = r"\ud83d\ude00".repeat(1024);
    decoded(&find_with("1", "10", &pairs));
    refused_with_id(&find_with("1", "10", &format!("{pairs}q")));
    // In a value the id is still read; in the id or in a member name of either object it is not.
    refused_with_id(&find_with("1", "10", r"q\ud800"));
    refused_with_id(&find_with("1", "10", r"\ude00q"));
    refused_without_id(&READ.replace("r-1", r"r-1\ud800"));
    refused_without_id(&READ.replace(r#""key":"k""#, r#""key":"k","x\ud800":1"#));
    refused_without_id(&READ.replace(r#"{"read":"#, r#"{"re\ud800ad":"#));
}

#[test]
fn white_space_and_a_carriage_return_before_the_line_feed_are_allowed() {
    // Each variant decodes to the plain line's request: a decoder that refuses them all fails here.
    let read = decoded(READ);
    for line in [
        format!("{READ}\r\n"),
        format!("{READ} \t\n"),
        format!("{READ}\r"),
    ] {
        assert_eq!(
            decode_request(line.as_bytes()),
            Ok(read.clone()),
            "{line:?}"
        );
    }
}

/// Counts the bytes the allocator hands out on a thread that asks for it, so a test can bound what one decode
/// builds; every other allocation passes through uncounted.
struct Counting;

thread_local! {
    static COUNTED: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

// SAFETY: each call passes its arguments to the system allocator unchanged, and the count allocates nothing.
unsafe impl std::alloc::GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        let _ = COUNTED.try_with(|counted| {
            if let Some(bytes) = counted.get() {
                counted.set(Some(bytes + layout.size()));
            }
        });
        // SAFETY: the layout the caller gave `GlobalAlloc::alloc`.
        unsafe { std::alloc::System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        // SAFETY: `ptr` came from `alloc` above, which the system allocator served with this layout.
        unsafe { std::alloc::System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// The bytes `decode` allocates on this thread, and its answer.
fn allocated<T>(decode: impl FnOnce() -> T) -> (usize, T) {
    COUNTED.with(|counted| counted.set(Some(0)));
    let answer = decode();
    let bytes = COUNTED.with(|counted| counted.replace(None)).unwrap();
    (bytes, answer)
}

/// A bounded list of a request: its limit, the line that holds the given entries in its place, and the entry `i`
/// of a list that would pass every other check.
type Bounded = (usize, Box<dyn Fn(&str) -> String>, fn(usize) -> String);

/// Each list that the range check bounds.
fn bounded_lists() -> Vec<Bounded> {
    use portable_contract::{
        MAX_CANDIDATE_FIELDS, MAX_CANDIDATES, MAX_LIST_ENTRIES, MAX_OFFER_PARTS,
    };
    let bind = |versions: &str, sources: &str, operations: &str| {
        format!(
            r#"{{"bind":{{"request_id":"r-1","versions":[{versions}],"workspace":"w","principal":"p","host_session":"s","sources":[{sources}],"operations":[{operations}]}}}}"#
        )
    };
    let candidates = |entries: &str| {
        find(&format!(
            r#""query":"q","sources":["s"],"limit":1,"deadline_ms":10,"candidates":[{entries}]"#
        ))
    };
    let number = |i: usize| (i + 1).to_string();
    let word = |i: usize| format!("\"w{i}\"");
    let candidate = |i: usize| format!(r#"{{"source":"s","key":"k{i}","revision":0,"fields":[]}}"#);
    let field = |_: usize| "\"f\"".to_owned();
    let entry = |i: usize| format!(r#"{{"source":"s{i}","workspace":"w"}}"#);
    let part = |i: usize| format!(r#"{{"id":"p{i}","by":"tool","text":"t"}}"#);
    vec![
        (MAX_LIST_ENTRIES, Box::new(reach), entry),
        (MAX_OFFER_PARTS, Box::new(offer), part),
        (
            MAX_LIST_ENTRIES,
            Box::new(move |e: &str| bind(e, r#""memory""#, r#""find""#)),
            number,
        ),
        (
            MAX_LIST_ENTRIES,
            Box::new(move |e: &str| bind("1", e, r#""find""#)),
            word,
        ),
        (
            MAX_LIST_ENTRIES,
            Box::new(move |e: &str| bind("1", r#""memory""#, e)),
            word,
        ),
        (
            MAX_LIST_ENTRIES,
            Box::new(|e: &str| {
                find(&format!(
                    r#""query":"q","sources":[{e}],"limit":1,"deadline_ms":10"#
                ))
            }),
            word,
        ),
        (MAX_CANDIDATES, Box::new(candidates), candidate),
        (
            MAX_CANDIDATE_FIELDS,
            Box::new(move |e: &str| {
                candidates(&format!(
                    r#"{{"source":"s","key":"k","revision":0,"fields":[{e}]}}"#
                ))
            }),
            field,
        ),
    ]
}

/// Each bounded list decodes at its limit and is refused one entry past it, and a line of some megabytes of
/// entries is refused without building them: the decode allocates less than a mebibyte, where a decoder that
/// builds the list whole and checks its length afterwards allocates tens of mebibytes.
#[test]
fn a_bounded_list_ends_its_decode_at_the_first_entry_past_its_limit() {
    for (limit, line, entry) in bounded_lists() {
        let entries = |count: usize| (0..count).map(entry).collect::<Vec<_>>().join(",");
        decoded(&line(&entries(limit)));
        refused_with_id(&line(&entries(limit + 1)));
        // Derived deserialization enforces each list's bound.
        assert!(serde_json::from_str::<Request>(&line(&entries(limit))).is_ok());
        assert!(
            serde_json::from_str::<Request>(&line(&entries(limit + 1))).is_err(),
            "the derive refuses {} entries",
            limit + 1
        );
        // The first entry again and again: the line stays some megabytes, below the line bound.
        let first = entry(0);
        let many = line(&vec![first.as_str(); 4_000_000 / (first.len() + 1)].join(","));
        let (bytes, answer) = allocated(|| decode_request(many.as_bytes()));
        assert_eq!(
            answer.map_err(|refusal| refusal.request_id),
            Err(Some("r-1".to_owned()))
        );
        assert!(
            bytes < 1 << 20,
            "a refused decode of {} bytes allocated {bytes}",
            many.len()
        );
        // Both inputs have a trailing entry after the first excess entry, where `decode_request` stops.
        let past = line(&vec![first.as_str(); limit + 2].join(","));
        let (one_past, _) = allocated(|| decode_request(past.as_bytes()));
        assert_eq!(
            bytes, one_past,
            "the decode stopped at the first entry past {limit}"
        );
        // `decode_request` allocates the same number of bytes whether the first excess entry is a 1-byte or 1-MiB
        // string.
        let held = |text: &str| {
            let prefix = vec![first.as_str(); limit].join(",");
            line(&format!("{prefix},\"{text}\",{first}"))
        };
        let (small, large) = (held("x"), held(&"x".repeat(1 << 20)));
        let (small_bytes, small_answer) = allocated(|| decode_request(small.as_bytes()));
        let (large_bytes, large_answer) = allocated(|| decode_request(large.as_bytes()));
        for answer in [small_answer, large_answer] {
            assert_eq!(
                answer.map_err(|refusal| refusal.request_id),
                Err(Some("r-1".to_owned()))
            );
        }
        assert_eq!(small_bytes, large_bytes, "the entry past {limit} was built");
    }
}

/// Asserts that `line` is refused with the fault `what` at `member`, as a log writes it: the member's path and, behind a
/// `#`, the place of a member that the contract does not define in the object at that path.
fn faults(line: &str, what: &str, member: Option<&str>) {
    refused(line);
    let mut expected = json!({"what": what});
    let (path, place) = member.map_or(("", None), |member| match member.split_once('#') {
        Some((path, place)) => (path, Some(place.parse::<u64>().expect("a place"))),
        None => (member, None),
    });
    if !path.is_empty() {
        expected["member"] = json!(path);
    }
    if let Some(place) = place {
        expected["place"] = json!(place);
    }
    let fault = serde_json::to_value(request_fault(line.as_bytes())).unwrap();
    assert_eq!(fault, expected, "{line}");
}

/// A member of a request's table: its name, a value within its bounds, one of its type outside them, and whether it
/// is required.
type Member = (&'static str, &'static str, String, bool);

/// Each request's members as its table of the contract document lists them.
fn tables() -> [(&'static str, Vec<Member>); 7] {
    let member = |name, good, bad: &str, required| (name, good, bad.to_owned(), required);
    let long_query = format!("\"{}\"", "q".repeat(4097));
    let bind = vec![
        member("request_id", r#""r-1""#, r#""""#, true),
        member("versions", "[1]", "[0]", true),
        member("workspace", r#""ws""#, r#""""#, true),
        member("principal", r#""p""#, r#""""#, true),
        member("host_session", r#""s""#, r#""""#, true),
        member("sources", r#"["memory"]"#, "[]", true),
        member("operations", r#"["find"]"#, r#"["Find"]"#, true),
        member("directory", r#""/srv/app""#, r#""srv/app""#, false),
        member("existing_project", "true", "", false),
    ];
    let find = vec![
        member("request_id", r#""r-1""#, r#""""#, true),
        member("handle", r#""h""#, r#""""#, true),
        member("query", r#""tabs""#, &long_query, true),
        member("sources", r#"["memory"]"#, "[]", true),
        member("limit", "5", "-1", true),
        member("deadline_ms", "500", "4294967296", true),
        member("candidates", "[]", r#"{}"#, false),
    ];
    let read = vec![
        member("request_id", r#""r-1""#, r#""""#, true),
        member("handle", r#""h""#, r#""""#, true),
        member("source", r#""memory""#, r#""Memory""#, true),
        member("key", r#""k""#, r#""""#, true),
        member("revision", "4", "9007199254740992", true),
        member("deadline_ms", "500", "0", true),
    ];
    let reach = vec![
        member("request_id", r#""r-1""#, r#""""#, true),
        member("handle", r#""h""#, r#""""#, true),
        member(
            "sources",
            r#"[{"source":"team","workspace":"ws"}]"#,
            r#"[{"source":"memory","workspace":"ws"}]"#,
            true,
        ),
    ];
    let end = vec![
        member("request_id", r#""r-1""#, r#""""#, true),
        member("handle", r#""h""#, r#""""#, true),
        member("source", r#""team""#, r#""memory""#, false),
    ];
    let write = vec![
        member("request_id", r#""r-1""#, r#""""#, true),
        member("handle", r#""h""#, r#""""#, true),
        member("source", r#""memory""#, r#""Memory""#, true),
        member("write_id", r#""w""#, r#""""#, true),
        member("deadline_ms", "500", "0", true),
        member(
            "retire",
            r#"{"key":"k","revision":4}"#,
            r#"{"key":"","revision":4}"#,
            false,
        ),
    ];
    let capture = vec![
        member("request_id", r#""r-1""#, r#""""#, true),
        member("handle", r#""h""#, r#""""#, true),
        member("deadline_ms", "500", "0", true),
        member(
            "offer",
            r#"{"parts":[{"id":"p","by":"user","text":"t"}]}"#,
            r#"{"parts":[]}"#,
            false,
        ),
    ];
    [
        ("bind", bind),
        ("find", find),
        ("read", read),
        ("reach", reach),
        ("end", end),
        ("write", write),
        ("capture", capture),
    ]
}

/// A line that holds these members of an object.
type Around = Box<dyn Fn(&str) -> String>;

/// Each object inside a request with members of its own: its path in the line, the line around its members, and the members
/// as the table of the contract document lists them. An entry stands behind a whole one.
fn inner_tables() -> [(&'static str, Around, Vec<Member>); 9] {
    let member = |name, good, bad: &str, required| (name, good, bad.to_owned(), required);
    let (key, revision) = (
        || member("key", r#""k""#, r#""""#, true),
        || member("revision", "4", "9007199254740992", true),
    );
    let order = || member("order", "1", "9007199254740992", true);
    let long = |bytes| format!("[\"{}\"]", "f".repeat(bytes));
    let content = vec![
        member("category", r#""c""#, r#"" ""#, true),
        member("summary", r#""s""#, r#""""#, true),
        member("rationale", r#""""#, "", true),
    ];
    let candidate = vec![
        member("source", r#""memory""#, r#""other""#, true),
        key(),
        revision(),
        member("fields", r#"["f"]"#, &long(4097), true),
    ];
    let entry = vec![
        member("source", r#""b""#, r#""memory""#, true),
        member("workspace", r#""ws""#, r#""""#, true),
        member("directory", r#""/srv""#, r#""srv""#, false),
        member("existing_project", "true", "", false),
    ];
    let correct = vec![key(), revision(), member("content", CONTENT, "", true)];
    let refer = vec![
        key(),
        revision(),
        order(),
        member("fields", r#"["f"]"#, &long(513), true),
    ];
    let part = vec![
        member("id", r#""p""#, r#""""#, true),
        member("by", r#""user""#, r#""system""#, true),
        member("text", r#""t""#, r#""""#, true),
        member("source", r#""memory""#, r#""Memory""#, false),
    ];
    let result = vec![
        member("work_id", r#""w""#, r#""""#, true),
        member("outcome", r#""failed""#, r#""taken""#, false),
    ];
    let find = |members: &str| {
        let whole = r#"{"source":"memory","key":"a","revision":1,"fields":[]}"#;
        find(&format!(
            r#""query":"q","sources":["memory"],"limit":5,"deadline_ms":500,"candidates":[{whole},{{{members}}}]"#
        ))
    };
    let to_references = |form: String| write(&form).replace(r#""memory""#, r#""host_references""#);
    [
        ("candidates[1]", Box::new(find), candidate),
        (
            "sources[1]",
            Box::new(|members| reach(&format!("{},{{{members}}}", reach_entries(1)))),
            entry,
        ),
        (
            "put.content",
            Box::new(|members| write(&format!(r#""put":{{"content":{{{members}}}}}"#))),
            content.clone(),
        ),
        (
            "correct",
            Box::new(|members| write(&format!(r#""correct":{{{members}}}"#))),
            correct,
        ),
        (
            "correct.content",
            Box::new(|members| {
                let ahead = r#""key":"k","revision":4"#;
                write(&format!(r#""correct":{{{ahead},"content":{{{members}}}}}"#))
            }),
            content,
        ),
        (
            "retire",
            Box::new(move |members| to_references(format!(r#""retire":{{{members}}}"#))),
            vec![
                key(),
                revision(),
                member("order", "1", "9007199254740992", false),
            ],
        ),
        (
            "refer",
            Box::new(move |members| to_references(format!(r#""refer":{{{members}}}"#))),
            refer,
        ),
        (
            "offer.parts[1]",
            Box::new(|members| offer(&format!("{},{{{members}}}", parts(1, 1)))),
            part,
        ),
        (
            "result",
            Box::new(|members| capture_of(&format!(r#""result":{{{members}}}"#))),
            result,
        ),
    ]
}

/// Each member of each request and of each object inside one, at its place in a whole line, taken out, written twice, given
/// a value of another type and given one out of its range, names that rule and the member's path, worked here by hand; a
/// member no table lists, put at each place, is named by that place. So is each on a line of more than 64 KiB. Rejects a
/// decoder that names a fixed member, the one ahead of the fault or the one behind it, one that names the list or the form
/// for its member, and one that tells no member of a long line, as the release of 29 December does.
#[test]
fn each_member_at_fault_is_named_with_the_rule_it_broke() {
    let past_every_type = "9".repeat(400);
    let of_request = tables().map(|(operation, table)| {
        let around = move |members: &str| format!(r#" {{"{operation}" : {{ {members} }} }}"#);
        ("", Box::new(around) as Around, table)
    });
    let pads = ["".to_owned(), " ".repeat(70_000)];
    for (path, around, table) in of_request.into_iter().chain(inner_tables()) {
        for pad in &pads {
            let line = |members: &[(&str, &str)]| {
                let members = members
                    .iter()
                    .map(|(name, value)| format!("\"{name}\": {value}"));
                let members = members.collect::<Vec<_>>().join(" , ");
                around(&format!("{pad}{members}"))
            };
            let named = |member: &str| match path {
                "" => member.to_owned(),
                path => format!("{path}.{member}"),
            };
            let whole: Vec<(&str, &str)> = table
                .iter()
                .map(|(name, good, ..)| (*name, *good))
                .collect();
            decoded(&line(&whole));
            for (at, (name, good, bad, required)) in table.iter().enumerate() {
                let with = |value| {
                    let mut members = whole.clone();
                    members[at].1 = value;
                    line(&members)
                };
                let joined = |member| {
                    let mut members = whole.clone();
                    members.insert(at, member);
                    line(&members)
                };
                let (member, unknown) = (named(name), format!("{path}#{}", at + 1));
                let mut without = whole.clone();
                without.remove(at);
                let without = line(&without);
                if *required {
                    faults(&without, "missing_member", Some(&member));
                } else if *name == "directory" {
                    // The statement that is left needs a directory.
                    let left = named("existing_project");
                    faults(&without, "out_of_range", Some(&left));
                } else if path.is_empty() && ["retire", "offer"].contains(name) {
                    faults(&without, "not_one_form", None);
                } else if *name == "outcome" {
                    faults(&without, "not_one_form", Some("result"));
                } else if *name == "order" {
                    faults(&without, "out_of_range", Some(&member));
                } else {
                    decoded(&without);
                }
                // The second one stands at the end, behind the table's last member.
                let mut twice = whole.clone();
                twice.push((*name, *good));
                faults(&line(&twice), "repeated_member", Some(&member));
                for value in ["null", r#"{"a":[1]}"#, "1.5", "1e999", &past_every_type] {
                    // These are objects, so a member at fault is their own.
                    if ["retire", "offer", "content"].contains(name) && value.starts_with('{') {
                        faults(&with(value), "unknown_member", Some(&format!("{member}#1")));
                    } else {
                        faults(&with(value), "wrong_type", Some(&member));
                    }
                }
                // The ends of a request's own members that hold an object or a list of them stand in the tables of those.
                let is_held = ["candidates", "retire", "offer"].contains(name)
                    || *name == "sources" && bad.contains("workspace");
                if !bad.is_empty() && !is_held {
                    faults(&with(bad), "out_of_range", Some(&member));
                }
                faults(
                    &joined(("no_member_of_any", "1")),
                    "unknown_member",
                    Some(&unknown),
                );
                // The decode's error quotes the name, which is longer than what is read of the error.
                let long = "é".repeat(64);
                faults(&joined((&long, "1")), "unknown_member", Some(&unknown));
            }
        }
    }
}

/// JSON of another outer form than a request is `no_operation`, also where the derived decode reads it, and text that
/// is no JSON is `not_json`; the typed decode gives most of both one class of error. Neither has a member, but for the one
/// whose value or name holds an escape that stands for no character, or in whose value the text breaks: where an object or
/// a list lacks its end, that one, and not the whole value that stands last in it.
#[test]
fn a_line_of_another_outer_form_is_told_from_one_that_is_no_json() {
    let read = &READ[1..READ.len() - 1];
    for line in [
        "[]".to_owned(),
        "{}".to_owned(),
        "5".to_owned(),
        r#""bind""#.to_owned(),
        r#"{"bind":5}"#.to_owned(),
        r#"{"find":[5]}"#.to_owned(),
        r#"{"read":["r-1","h","memory","k",4,500]}"#.to_owned(),
        r#"{"erase":{"request_id":"r-1"}}"#.to_owned(),
        r#"{"write":["r-1","h","memory","w",500]}"#.to_owned(),
        r#"{"capture":["r-1","h",500,{"parts":[{"id":"p","by":"user","text":"t"}]}]}"#.to_owned(),
        format!("{{{read},{read}}}"),
        format!(r#"{{{read},"find":{{}}}}"#),
        // The first operation is at fault, and the second is whole or names members of its own.
        format!(r#"{{"find":null,{read}}}"#),
        format!(r#"{{{read},"find":{{"query":"q"}}}}"#),
        r#"{"find":1e999}"#.to_owned(),
        r#"{"read":["r-1","h","memory","k",4,500,6]}"#.to_owned(),
        // A request written as a list is no operation's object, also where a value of it is out of its range.
        r#"{"read":["r-1","h","memory","",4,500]}"#.to_owned(),
        r#"{"reach":["r-1","h",[{"source":"a","workspace":"ws"}]]}"#.to_owned(),
        r#"{"end":["r-1","h","team"]}"#.to_owned(),
    ] {
        faults(&line, "no_operation", None);
    }
    for line in [
        String::new(),
        format!("{READ} x"),
        READ[..READ.len() - 1].to_owned(),
        // The request lacks its end, and the last value in it is whole.
        READ[..READ.len() - 2].to_owned(),
        format!("{} ", &READ[..READ.len() - 2]),
        r#"{"find":{"query":"har""#.to_owned(),
        r#"{"bind":{"versions":[1,2]"#.to_owned(),
        r#"{"bind":{"sources":["memory"]"#.to_owned(),
        r#"{"find":{"#.to_owned(),
    ] {
        faults(&line, "not_json", None);
    }
    for (line, member) in [
        (r#"{"read":{"request_id":"\ud800"}}"#, "request_id"),
        (r#"{"read":{"request_id":"\udc00"}}"#, "request_id"),
        (r#"{"read":{"request_id":"\ud800\u0041"}}"#, "request_id"),
        (r#"{"read":{"request_id":"r-1","\ud800":1}}"#, "#2"),
        (r#"{"read":{"request_id":"r-1","key":"\q"}}"#, "key"),
        (r#"{"find":{"limit":5,"query":"har"#, "query"),
        (r#"{"find":{"limit":-"#, "limit"),
        (r#"{"bind":{"versions":[1,2"#, "versions"),
        (r#"{"bind":{"sources":["memory""#, "sources"),
        (r#"{"bind":{"sources":["mem"#, "sources[0]"),
        (r#"{"find":{"candidates":[{"key":"k""#, "candidates[0]"),
        (r#"{"find":{"candidates":[{"key":"k" "#, "candidates[0]"),
        (r#"{"find":{"candidates":[{"#, "candidates[0]"),
        (
            r#"{"write":{"put":{"content":{"category":"c""#,
            "put.content",
        ),
        (
            r#"{"write":{"put":{"content":{"category":"c","summary":"s","rationale":""}"#,
            "put",
        ),
        (
            r#"{"write":{"put":{"content":{"summary":"\ud800"}}}}"#,
            "put.content.summary",
        ),
        // A list that lacks its end is at fault, and no entry that never began.
        (r#"{"find":{"candidates":["#, "candidates"),
        (
            r#"{"find":{"candidates":[{"source":"a","key":"k","revision":1,"fields":[]}, "#,
            "candidates",
        ),
        (r#"{"bind":{"sources":["memory" "#, "sources"),
        (r#"{"bind":{"sources":["memory"}"#, "sources"),
        (r#"{"bind":{"sources":["mem"#, "sources[0]"),
    ] {
        faults(line, "not_json", Some(member));
    }
    for unread in [b"{\"find\":\xff}".as_slice(), b"{}\n{}"] {
        let fault = serde_json::to_value(request_fault(unread)).unwrap();
        assert_eq!(fault, json!({"what": "unread"}));
    }
}

/// A list past its bound is at fault itself, and so are the texts of a `write`, and the texts of an `offer`, that pass
/// their bound together. An object written as a list of its values is at fault itself too, where the typed decode reads it
/// and where it does not. An entry of `sources` has its number, as one of a list of objects has.
#[test]
fn a_fault_of_a_list_or_of_an_object_names_it_and_no_member_of_it() {
    let candidates = |entries: &str| {
        find(&format!(
            r#""query":"q","sources":["memory"],"candidates":[{entries}],"limit":5,"deadline_ms":500"#
        ))
    };
    let whole = r#"{"source":"memory","key":"k","revision":1,"fields":[]}"#;
    let versions = BIND.replace("[1,2]", "[1,4294967296]");
    faults(&versions, "out_of_range", Some("versions[1]"));
    // A list of strings or of numbers names its entry as a list of objects does.
    let operations = BIND.replace(r#"["find","read"]"#, r#"["find",{}]"#);
    faults(&operations, "wrong_type", Some("operations[1]"));
    let fields = candidates(&format!("{whole},{}", whole.replace("[]", r#"["a",7]"#)));
    faults(&fields, "wrong_type", Some("candidates[1].fields[1]"));
    let sources = BIND.replace(r#"["memory"]"#, r#"["memory",7]"#);
    faults(&sources, "wrong_type", Some("sources[1]"));
    // What stands behind the value at fault is not read, also where it is no JSON.
    let broken = BIND.replace(r#"["memory"]"#, r#"["memory",7 x]"#);
    faults(&broken, "wrong_type", Some("sources[1]"));
    let words = |count: usize| {
        let words: Vec<String> = (0..count).map(|n| format!("s{n}")).collect();
        format!("{words:?}")
    };
    for count in [17, 18] {
        let past = BIND.replace("[1,2]", &format!("{:?}", (1..=count).collect::<Vec<_>>()));
        faults(&past, "out_of_range", Some("versions"));
        let past = BIND.replace(r#"["memory"]"#, &words(count));
        faults(&past, "out_of_range", Some("sources"));
        faults(
            &reach(&reach_entries(count)),
            "out_of_range",
            Some("sources"),
        );
        let fields = whole.replace("[]", &words(count));
        let past = candidates(&format!("{whole},{fields}"));
        faults(&past, "out_of_range", Some("candidates[1].fields"));
    }
    faults(&reach(""), "out_of_range", Some("sources"));
    let keys: Vec<String> = (0..1025)
        .map(|n| whole.replace(r#""k""#, &format!("\"k-{n}\"")))
        .collect();
    faults(
        &candidates(&keys.join(",")),
        "out_of_range",
        Some("candidates"),
    );
    // The decode passes over the first entry past the bound, so nothing in it is at fault, and the read for the member goes
    // as deep into it as the decode did: a read that enters it ends the process on a nest of this depth.
    let depth = 200_000;
    let [open, close] = [r#"{"put":"#, "}"].map(|it| it.repeat(depth));
    let deep = format!("{open}1{close}");
    for excess in [
        r#"{"put":{"x":1}}"#,
        r#"{"parts":[{"x":1}]}"#,
        &deep,
        r#"["a",""]"#,
    ] {
        for behind in ["", ",7"] {
            let line = candidates(&format!("{},{excess}{behind}", keys[1..].join(",")));
            faults(&line, "out_of_range", Some("candidates"));
            let line = reach(&format!("{},{excess}{behind}", reach_entries(16)));
            faults(&line, "out_of_range", Some("sources"));
            let sources = format!("{},{excess}{behind}]", words(16).trim_end_matches(']'));
            let line = BIND.replace(r#"["memory"]"#, &sources);
            faults(&line, "out_of_range", Some("sources"));
            let line = offer(&format!("{},{excess}{behind}", parts(32, 1)));
            faults(&line, "out_of_range", Some("offer.parts"));
        }
    }
    let line = candidates(&format!("{},{open}", keys[1..].join(",")));
    let cut = &line[..line.find(&open).unwrap() + open.len()];
    faults(cut, "not_json", Some("candidates[1024]"));
    // The second of two equal keys is the one at fault.
    faults(
        &candidates(&format!("{whole},{whole}")),
        "out_of_range",
        Some("candidates[1].key"),
    );
    let twice = format!("{0},{0}", reach_entries(1));
    faults(&reach(&twice), "out_of_range", Some("sources[1].source"));
    // An object written as a list holds no member to name, also where one of its values is out of its range.
    for entry in [
        r#"["memory","l",1,[]]"#,
        r#"["memory","l",1,[],5]"#,
        r#"["memory","",1,[]]"#,
        r#"["memory","l",1,["","","","","","","","","","","","","","","","",""]]"#,
        "7",
    ] {
        let line = candidates(&format!("{whole},{entry}"));
        faults(&line, "wrong_type", Some("candidates[1]"));
    }
    for entry in [
        r#"["a","ws"]"#,
        r#"["a","ws","/w",true]"#,
        r#"["a","ws","w",true]"#,
    ] {
        faults(&reach(entry), "wrong_type", Some("sources[0]"));
    }
    // An object in a list of strings is at fault itself, whatever it holds.
    for entry in ["{}", r#"{"source":"memory"}"#, r#" {"heliotrope":1}"#] {
        let sources = format!(r#"["memory",{entry}]"#);
        let line = BIND.replace(r#"["memory"]"#, &sources);
        faults(&line, "wrong_type", Some("sources[1]"));
        let line = candidates("").replace(r#"["memory"]"#, &sources);
        faults(&line, "wrong_type", Some("sources[1]"));
    }
    // A `null` that read as absent would fail as a statement with no directory, which is `out_of_range`.
    let null = r#"{"source":"a","workspace":"ws","directory":null,"existing_project":true}"#;
    faults(&reach(null), "wrong_type", Some("sources[0].directory"));
    let listed = r#""correct":{"key":"k","revision":4,"content":["c","s",""]}"#;
    let [put, correct, ..] = write_forms();
    let long = "r".repeat(131_072);
    let longer =
        |form: &str| form.replace(r#""rationale":"""#, &format!(r#""rationale":"{long}""#));
    for (form, what, member) in [
        (r#""put":{"content":7}"#, "wrong_type", "put.content"),
        (r#""retire":["k",4]"#, "wrong_type", "retire"),
        (listed, "wrong_type", "correct.content"),
        (&longer(&put), "out_of_range", "put.content"),
        (&longer(&correct), "out_of_range", "correct.content"),
        (r#""refer":["k",4,1,[]]"#, "wrong_type", "refer"),
    ] {
        faults(&write(form), what, Some(member));
    }
    for values in [
        r#"["p-2","user","t"]"#,
        r#"["p-2","nobody","t"]"#,
        r#"["","user","t"]"#,
    ] {
        let listed = offer(&format!("{PART},{values}"));
        faults(&listed, "wrong_type", Some("offer.parts[1]"));
    }
    let listed = r#""put":{"content":["","s",""]}"#;
    faults(&write(listed), "wrong_type", Some("put.content"));
    for count in [0, 33, 34] {
        faults(
            &offer(&parts(count, 1)),
            "out_of_range",
            Some("offer.parts"),
        );
    }
    faults(
        &offer(&parts(2, 65_536)),
        "out_of_range",
        Some("offer.parts"),
    );
}

/// The place of a fault is counted in bytes of the line as it stands: a member behind text of several bytes a
/// character, and one whose name is written with an escape, are named.
#[test]
fn a_member_at_fault_is_named_behind_multi_byte_text_and_an_escaped_name() {
    faults(
        &find_with("\"5\"", "500", &"é".repeat(40)),
        "wrong_type",
        Some("limit"),
    );
    let escaped = find_with("\"5\"", "500", "é").replace("limit", r"lim\u0069t");
    faults(&escaped, "wrong_type", Some("limit"));
}

/// Each member of the request types, and of each object inside them, is one a fault can name: a member added to a type and
/// not to the list the fault takes its names from would end the read for the fault there, which then names no member.
#[test]
fn every_member_of_the_request_types_can_be_named() {
    let text = || "k".to_owned();
    let requests = [
        Request::Bind(BindRequest {
            request_id: text(),
            versions: vec![1],
            workspace: text(),
            principal: text(),
            host_session: text(),
            sources: vec![text()],
            operations: vec![text()],
            directory: Some("/".to_owned()),
            existing_project: true,
        }),
        Request::Find(FindRequest {
            request_id: text(),
            handle: text(),
            query: text(),
            sources: vec![text()],
            limit: 1,
            deadline_ms: 1,
            candidates: Some(vec![Candidate {
                source: text(),
                key: text(),
                revision: 1,
                fields: vec![text()],
            }]),
        }),
        Request::Read(ReadRequest {
            request_id: text(),
            handle: text(),
            source: text(),
            key: text(),
            revision: 1,
            deadline_ms: 1,
        }),
        Request::Reach(ReachRequest {
            request_id: text(),
            handle: text(),
            sources: vec![ReachSource {
                source: text(),
                workspace: text(),
                directory: Some("/".to_owned()),
                existing_project: true,
            }],
        }),
        Request::End(EndRequest {
            request_id: text(),
            handle: text(),
            source: Some(text()),
        }),
    ];
    let writes = write_forms().map(|form| decoded(&write(&form)));
    let part = PART.replace('}', r#","source":"k"}"#);
    let outcome = r#""result":{"work_id":"w","outcome":"failed"}"#;
    let captures = [
        offer(&part),
        capture_of(WORK),
        capture_of(RESULT),
        capture_of(outcome),
    ]
    .map(|it| decoded(&it));
    let mut named = 0;
    for request in requests.into_iter().chain(writes).chain(captures) {
        let whole = serde_json::to_value(&request).unwrap();
        let (operation, body) = whole.as_object().unwrap().iter().next().unwrap();
        let mut inside = vec![(String::new(), body)];
        while let Some((path, value)) = inside.pop() {
            let entries = value.as_array().into_iter().flatten().enumerate();
            let entries = entries.filter(|(_, entry)| entry.is_object());
            inside.extend(entries.map(|(at, entry)| (format!("{path}[{at}]"), entry)));
            for (member, value) in value.as_object().into_iter().flatten() {
                let dot = if path.is_empty() { "" } else { "." };
                let member = format!("{path}{dot}{member}");
                let pointer = member.replace(['.', '['], "/").replace(']', "");
                let mut line = whole.clone();
                *line
                    .pointer_mut(&format!("/{operation}/{pointer}"))
                    .unwrap() = Value::Null;
                faults(&line.to_string(), "wrong_type", Some(&member));
                named += 1;
                inside.push((member, value));
            }
        }
    }
    // Bind 9, Find 7 and 4, Read 6, `reach` 3 and 4, `end` 3, the forms of a `write` 10, 12, 8 and 10, those of a `capture`
    // 9, 4 and twice 6.
    assert_eq!(
        named, 101,
        "every member of every object was held to its path"
    );
}

/// The fault of this one line costs no more memory than its refusal: its decode ends with a data error that quotes a
/// value at up to six times its length, and a `request_fault` that copied the error's text would allocate those bytes
/// again. The test bounds no other line. For a syntax error the fault reads the line once more and holds a byte for
/// each list or object open around its place, which for a line of opened lists alone is more than its refusal costs.
#[test]
fn the_fault_of_a_line_whose_error_quotes_a_value_allocates_no_more_than_its_refusal() {
    let quoted = "\u{7f}".repeat(1 << 20);
    let line = find_with(&format!("\"{quoted}\""), "500", "q");
    let (refusal, answer) = allocated(|| decode_request(line.as_bytes()));
    assert!(answer.is_err());
    let (fault, named) = allocated(|| request_fault(line.as_bytes()));
    assert!(named.is_some());
    assert!(refusal > 6 << 20, "the error quotes the value: {refusal}");
    assert!(
        fault <= refusal,
        "the fault allocated {fault} bytes, the refusal {refusal}"
    );
}
