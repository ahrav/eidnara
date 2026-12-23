//! Request decoding with JSON written by hand: what the contract defines decodes and encodes back to an equal
//! JSON value, and every other line is refused with `malformed_request`, nothing clamped.

use portable_contract::{
    BindRequest, Candidate, FindRequest, Malformed, Operation, ReadRequest, Request, decode_request,
};
use serde_json::Value;

fn decoded(line: &str) -> Request {
    let request = decode_request(line.as_bytes())
        .unwrap_or_else(|refusal| panic!("{line} is refused: {refusal:?}"));
    let encoded = serde_json::to_string(&request).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&encoded).unwrap(),
        serde_json::from_str::<Value>(line).unwrap(),
        "encoding the decoded request gives the line's JSON value"
    );
    request
}

fn refused(line: &str) -> Malformed {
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

const BIND: &str = r#"{"bind":{"request_id":"b-1","versions":[1,2],"workspace":"ws-7","principal":"p-1","host_session":"s-3","sources":["memory"],"operations":["find","read"]}}"#;

const READ: &str = r#"{"read":{"request_id":"r-1","handle":"h","source":"memory","key":"k","revision":0,"deadline_ms":10}}"#;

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
}

#[test]
fn find_and_read_hold_no_field_for_a_project_a_user_or_a_harness() {
    for field in ["project", "user", "harness"] {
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
fn handles_and_source_names_are_bounded_in_find_and_in_read() {
    let handle = |handle: &str| {
        [
            find_with("1", "10", "q")
                .replace(r#""handle":"h""#, &format!(r#""handle":"{handle}""#)),
            READ.replace(r#""handle":"h""#, &format!(r#""handle":"{handle}""#)),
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
    }
    decoded(&READ.replace(
        r#""source":"memory""#,
        &format!(r#""source":"{}""#, "s".repeat(64)),
    ));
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
    refused_with_id(r#"{"write":{"request_id":"r-1"}}"#);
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
    let line = BIND.replace(r#"["find","read"]"#, r#"["find","write"]"#);
    let Request::Bind(bind) = decoded(&line) else {
        panic!("a Bind line decodes as Bind")
    };
    assert!(bind.allows(Operation::Find));
    assert!(!bind.allows(Operation::Read));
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
    for line in [BIND.replace("b-1", "r-1"), find] {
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
    use portable_contract::{MAX_CANDIDATE_FIELDS, MAX_CANDIDATES, MAX_LIST_ENTRIES};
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
    vec![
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

/// The fault of a refused line, as its three words on the line: the step, what failed and the member.
fn fault(line: &str) -> (String, String, Option<String>) {
    let fault = portable_contract::request_fault(line.as_bytes())
        .unwrap_or_else(|| panic!("{line} holds no fault"));
    let value = serde_json::to_value(fault).unwrap();
    let word = |name: &str| value.get(name).and_then(Value::as_str).map(str::to_owned);
    (word("step").unwrap(), word("what").unwrap(), word("member"))
}

/// A member of a request's table: its name, a value of its own type within its bounds, and whether it is required.
type Member = (&'static str, &'static str, bool);

/// Each request's members as its table of the contract document lists them.
fn tables() -> [(&'static str, Vec<Member>); 3] {
    let bind = vec![
        ("request_id", r#""r-1""#, true),
        ("versions", "[1]", true),
        ("workspace", r#""ws""#, true),
        ("principal", r#""p""#, true),
        ("host_session", r#""s""#, true),
        ("sources", r#"["memory"]"#, true),
        ("operations", r#"["find"]"#, true),
        ("directory", r#""/srv/app""#, false),
        ("existing_project", "true", false),
    ];
    let find = vec![
        ("request_id", r#""r-1""#, true),
        ("handle", r#""h""#, true),
        ("query", r#""tabs""#, true),
        ("sources", r#"["memory"]"#, true),
        ("limit", "5", true),
        ("deadline_ms", "500", true),
        ("candidates", "[]", false),
    ];
    let read = vec![
        ("request_id", r#""r-1""#, true),
        ("handle", r#""h""#, true),
        ("source", r#""memory""#, true),
        ("key", r#""k""#, true),
        ("revision", "4", true),
        ("deadline_ms", "500", true),
    ];
    [("bind", bind), ("find", find), ("read", read)]
}

/// The request line of `operation` that holds `members` in their order.
fn line_of(operation: &str, members: &[(&str, &str)]) -> String {
    let members: Vec<String> = (members.iter())
        .map(|(name, value)| format!(r#""{name}":{value}"#))
        .collect();
    format!(r#"{{"{operation}":{{{}}}}}"#, members.join(","))
}

/// A refused line names its own cause: a line built from a request's table with one member taken out, written
/// twice, given a value of another type or joined by a member the table does not list names that step, that fault
/// and that member, and a line with no fault names none. The expected words come from the edit, not from the
/// decoder. A decoder that names the first member of the table, or the last, for every fault fails here, and so
/// does one that names a member the contract does not define.
#[test]
fn a_line_with_one_fault_names_its_step_what_failed_and_the_member() {
    let shape = |what: &str, member: Option<&str>| {
        (
            "shape".to_owned(),
            what.to_owned(),
            member.map(str::to_owned),
        )
    };
    for (operation, table) in tables() {
        let whole: Vec<(&str, &str)> = table
            .iter()
            .map(|(name, value, _)| (*name, *value))
            .collect();
        let good = line_of(operation, &whole);
        assert!(decode_request(good.as_bytes()).is_ok(), "{good}");
        assert_eq!(portable_contract::request_fault(good.as_bytes()), None);
        for (at, (name, _, required)) in table.iter().enumerate() {
            let mut without = whole.clone();
            without.remove(at);
            let without = line_of(operation, &without);
            if *required {
                assert_eq!(
                    fault(&without),
                    shape("missing_member", Some(name)),
                    "{without}"
                );
            } else if *name != "directory" {
                // A Bind's statement needs its directory; every other optional member may be left out.
                assert!(decode_request(without.as_bytes()).is_ok(), "{without}");
            }
            let mut twice = whole.clone();
            twice.insert(at, whole[at]);
            let twice = line_of(operation, &twice);
            assert_eq!(
                fault(&twice),
                shape("repeated_member", Some(name)),
                "{twice}"
            );
            let mut null = whole.clone();
            null[at].1 = "null";
            let null = line_of(operation, &null);
            assert_eq!(fault(&null), shape("wrong_type", Some(name)), "{null}");
            let mut other = whole.clone();
            other[at].1 = r#"{"a":1}"#;
            let other = line_of(operation, &other);
            assert_eq!(fault(&other), shape("wrong_type", Some(name)), "{other}");
            let mut unknown = whole.clone();
            unknown.insert(at, ("secret_word", "1"));
            let unknown = line_of(operation, &unknown);
            assert_eq!(fault(&unknown), shape("unknown_member", None), "{unknown}");
            // The fault as it is written holds no part of the member's name.
            let written = portable_contract::request_fault(unknown.as_bytes());
            assert!(!serde_json::to_string(&written).unwrap().contains("secret"));
        }
    }
}

/// Sixteen lines a host's author can write in a first hour, each with one fault, and the fault each names. The
/// expected words are read off the tables of the contract document by hand.
#[test]
fn the_faults_of_a_first_hour_are_named() {
    let bind = |fields: &str| format!(r#"{{"bind":{{"request_id":"r-1",{fields}}}}}"#);
    let rest = r#""workspace":"ws","principal":"p","host_session":"s","sources":["memory"],"operations":["find","read"]"#;
    let named = |step: &str, what: &str, member: Option<&str>| {
        (step.to_owned(), what.to_owned(), member.map(str::to_owned))
    };
    let lines = [
        (bind(&format!(r#""versions":1,{rest}"#)), named("shape", "wrong_type", Some("versions"))),
        (
            bind(r#""versions":[1],"workspace":"ws","principal":"p","sources":["memory"],"operations":["find"]"#),
            named("shape", "missing_member", Some("host_session")),
        ),
        (
            bind(&format!(r#""versions":[1],{rest},"existing_project":true"#)),
            named("ranges", "out_of_range", Some("existing_project")),
        ),
        (
            bind(&format!(r#""versions":[1],{rest},"directory":"src/app""#)),
            named("ranges", "out_of_range", Some("directory")),
        ),
        (
            bind(r#""versions":[1],"workspace":"ws","principal":"p","host_session":"s","sources":["Memory"],"operations":["find"]"#),
            named("ranges", "out_of_range", Some("sources")),
        ),
        (
            find(r#""query":"tabs","sources":["memory"],"limit":5"#),
            named("shape", "missing_member", Some("deadline_ms")),
        ),
        (find_with("50", "500", "tabs"), named("ranges", "out_of_range", Some("limit"))),
        (
            find(r#""query":"tabs","sources":"memory","limit":5,"deadline_ms":500"#),
            named("shape", "wrong_type", Some("sources")),
        ),
        (
            find(r#""query":"tabs","sources":["memory"],"limit":5,"deadline_ms":500,"workspace":"ws""#),
            named("shape", "unknown_member", None),
        ),
        (find_with("5", "10000", "tabs"), named("ranges", "out_of_range", Some("deadline_ms"))),
        (find_with("5.0", "500", "tabs"), named("shape", "wrong_type", Some("limit"))),
        (
            r#"{"read":{"request_id":"r-1","handle":"h","source":"memory","key":"k","deadline_ms":500}}"#.to_owned(),
            named("shape", "missing_member", Some("revision")),
        ),
        (read_with("k", "null", "500"), named("shape", "wrong_type", Some("revision"))),
        (
            r#"{"request_id":"r-1","handle":"h","query":"tabs","sources":["memory"],"limit":5,"deadline_ms":500}"#.to_owned(),
            named("shape", "no_operation", None),
        ),
        (
            r#"{"find":{"request_id":"r-1","handle":"h","query":"tabs","sources":["memory"],"limit":5,"deadline_ms":500,}}"#.to_owned(),
            named("shape", "not_json", None),
        ),
        (find_with("4294967296", "500", "tabs"), named("ranges", "out_of_range", Some("limit"))),
    ];
    for (line, expected) in lines {
        assert_eq!(fault(&line), expected, "{line}");
        refused(&line);
    }
    // A JSON text of another outer form than a request's is no operation and not "no JSON", though the typed
    // decode gives both a syntax error: a decoder that names every syntax error `not_json` fails here. A request
    // written as a list of its values is no operation's object either, and a candidate written so is an entry of
    // another type.
    let read = r#""read":{"request_id":"r-1","handle":"h","source":"memory","key":"k","revision":4,"deadline_ms":500}"#;
    let candidate = find(
        r#""query":"q","sources":["memory"],"limit":5,"deadline_ms":500,"candidates":[["memory","k",1,[]]]"#,
    );
    for (line, expected) in [
        ("[]".to_owned(), named("shape", "no_operation", None)),
        ("{}".to_owned(), named("shape", "no_operation", None)),
        ("5".to_owned(), named("shape", "no_operation", None)),
        ("null".to_owned(), named("shape", "no_operation", None)),
        (
            format!(r#"{{{read},"x":1}}"#),
            named("shape", "no_operation", None),
        ),
        (
            format!(r#"{{{read},"find":{{}}}}"#),
            named("shape", "no_operation", None),
        ),
        (
            r#"{"read":["r-1","h","memory","k",4,500]}"#.to_owned(),
            named("shape", "no_operation", None),
        ),
        (
            r#"{"read":["r-1"]}"#.to_owned(),
            named("shape", "no_operation", None),
        ),
        (candidate, named("shape", "wrong_type", Some("candidates"))),
        (format!("{{{read}}} x"), named("shape", "not_json", None)),
        (
            r#"{"read":{"request_id":"\ud800"}}"#.to_owned(),
            named("shape", "not_json", None),
        ),
        // The same three kinds in lines too long to be read twice.
        (
            format!("[{}]", vec!["1"; 40_000].join(",")),
            named("shape", "no_operation", None),
        ),
        (
            format!("[{}", vec!["1"; 40_000].join(",")),
            named("shape", "not_json", None),
        ),
        (
            find(&format!(
                r#""query":"\ud800{}","sources":["memory"],"limit":5,"deadline_ms":500"#,
                "x".repeat(70_000)
            )),
            named("shape", "not_json", None),
        ),
    ] {
        assert_eq!(fault(&line), expected, "{}", &line[..line.len().min(120)]);
        refused(&line);
    }
    // A line refused unread, and a list past its bound in a line too long to be read twice.
    assert_eq!(
        portable_contract::request_fault(b"{\"find\":\xff}").map(|fault| fault.step),
        Some(portable_contract::Step::Line)
    );
    let long = find(&format!(
        r#""query":"q","sources":[{}],"limit":5,"deadline_ms":500"#,
        vec![r#""memory""#; 20_000].join(",")
    ));
    assert_eq!(
        fault(&long),
        named("ranges", "out_of_range", None),
        "a long list"
    );
}
