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

fn refused_with_id(line: &str) {
    assert_eq!(
        refused(line),
        Malformed {
            request_id: Some("r-1".to_owned())
        },
        "{line}"
    );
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

const BIND: &str = r#"{"bind":{"request_id":"b-1","versions":[1,2],"workspace":"ws-7","principal":"alice","host_session":"s-3","sources":["memory"],"operations":["find","read"]}}"#;

#[test]
fn each_request_decodes_to_its_fields_and_encodes_back() {
    assert_eq!(
        decoded(BIND),
        Request::Bind(BindRequest {
            request_id: "b-1".to_owned(),
            versions: vec![1, 2],
            workspace: "ws-7".to_owned(),
            principal: "alice".to_owned(),
            host_session: "s-3".to_owned(),
            sources: vec!["memory".to_owned()],
            operations: vec![Operation::Find, Operation::Read],
            directory: None,
            existing_project: None,
        })
    );
    let mapped = r#"{"bind":{"request_id":"b-2","versions":[1],"workspace":"ws","principal":"p","host_session":"s","sources":["memory"],"operations":["read"],"directory":"/work/app","existing_project":true}}"#;
    let Request::Bind(bind) = decoded(mapped) else {
        panic!("a Bind line decodes as Bind")
    };
    assert_eq!(bind.directory.as_deref(), Some("/work/app"));
    assert_eq!(bind.existing_project, Some(true));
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
        refused_with_id(&format!(
            r#"{{"read":{{"request_id":"r-1","handle":"h","source":"memory","key":"k","revision":0,"deadline_ms":10,"{field}":"x"}}}}"#
        ));
    }
}

#[test]
fn out_of_range_and_ill_typed_values_are_refused_and_each_bound_is_accepted() {
    for limit in ["0", "33", "1.0", "1e1", "-1", r#""10""#, "null"] {
        refused_with_id(&find_with(limit, "10", "q"));
    }
    refused_with_id(&find(
        r#""query":"q","sources":["memory"],"deadline_ms":10"#,
    ));
    for limit in ["1", "32"] {
        decoded(&find_with(limit, "10", "q"));
    }

    for deadline in ["0", "5001"] {
        refused_with_id(&find_with("1", deadline, "q"));
        refused_with_id(&read_with("k", "0", deadline));
    }
    for deadline in ["1", "5000"] {
        decoded(&find_with("1", deadline, "q"));
        decoded(&read_with("k", "0", deadline));
    }

    refused_with_id(&read_with("k", "9007199254740992", "10"));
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
fn a_request_id_out_of_bounds_is_refused_and_not_echoed() {
    for request_id in [String::new(), "r".repeat(129)] {
        let line = read_with("k", "0", "10").replace("r-1", &request_id);
        assert_eq!(refused(&line), Malformed { request_id: None }, "{line}");
    }
    for request_id in ["r".to_owned(), "r".repeat(128)] {
        let line = read_with("k", "0", "10").replace("r-1", &request_id);
        assert_eq!(decoded(&line).request_id(), request_id);
    }
    let multibyte = "\u{e9}".repeat(64);
    assert_eq!(multibyte.len(), 128);
    decoded(&read_with("k", "0", "10").replace("r-1", &multibyte));
    let over = format!("{multibyte}r");
    let line = read_with("k", "0", "10").replace("r-1", &over);
    assert_eq!(refused(&line), Malformed { request_id: None });
}

#[test]
fn unknown_repeated_and_missing_fields_are_refused() {
    refused_with_id(&find(
        r#""query":"q","sources":["memory"],"limit":1,"deadline_ms":10,"score":1"#,
    ));
    refused_with_id(&find(
        r#""query":"q","sources":["memory"],"limit":1,"limit":2,"deadline_ms":10"#,
    ));
    refused_with_id(
        r#"{"read":{"request_id":"r-1","handle":"h","source":"memory","key":"k","deadline_ms":10}}"#,
    );
    // The line names two operations, so it yields no request id.
    let two = format!(
        r#"{{"read":{},"find":{{}}}}"#,
        &read_with("k", "0", "10")[8..read_with("k", "0", "10").len() - 1]
    );
    assert_eq!(refused(&two), Malformed { request_id: None });
    let repeated_id = read_with("k", "0", "10").replace(
        r#""request_id":"r-1","#,
        r#""request_id":"r-1","request_id":"r-2","#,
    );
    assert_eq!(refused(&repeated_id), Malformed { request_id: None });
    for line in [r#"{"write":{"request_id":"r-1"}}"#, "[]", "", "not json"] {
        assert_eq!(refused(line), Malformed { request_id: None }, "{line}");
    }
    // An optional member is left out, never null.
    refused_with_id(&find(
        r#""query":"q","sources":["memory"],"limit":1,"deadline_ms":10,"candidates":null"#,
    ));
}

#[test]
fn bind_refuses_what_its_fields_do_not_allow() {
    let bind_with = |from: &str, to: &str| BIND.replace(from, to);
    let refusals = [
        bind_with("[1,2]", "[]"),
        bind_with("[1,2]", "[0,1]"),
        bind_with("[1,2]", "[1,1]"),
        bind_with("[1,2]", "[1.5]"),
        bind_with(r#""ws-7""#, r#""""#),
        bind_with(r#""alice""#, &format!(r#""{}""#, "a".repeat(257))),
        bind_with(r#"["memory"]"#, "[]"),
        bind_with(r#"["memory"]"#, r#"["Memory"]"#),
        bind_with(r#"["memory"]"#, r#"["memory","memory"]"#),
        bind_with(r#"["find","read"]"#, r#"["find","write"]"#),
        bind_with(r#"["find","read"]"#, r#"["find","find"]"#),
        bind_with(r#""s-3""#, r#""s-3","existing_project":true"#),
        bind_with(
            r#""s-3""#,
            r#""s-3","directory":"/w","existing_project":false"#,
        ),
        bind_with(r#""s-3""#, r#""s-3","directory":"work/app""#),
        bind_with(r#""s-3""#, r#""s-3","project":"/w""#),
    ];
    for line in refusals {
        assert_eq!(
            refused(&line),
            Malformed {
                request_id: Some("b-1".to_owned())
            },
            "{line}"
        );
    }
    decoded(&bind_with(
        r#""alice""#,
        &format!(r#""{}""#, "a".repeat(256)),
    ));
    decoded(&bind_with(
        r#""s-3""#,
        &format!(r#""s-3","directory":"/{}""#, "d".repeat(4095)),
    ));
    refused(&bind_with(
        r#""s-3""#,
        &format!(r#""s-3","directory":"/{}""#, "d".repeat(4096)),
    ));
}

#[test]
fn candidates_are_bounded_and_belong_to_a_requested_source() {
    let with = |candidates: &str| {
        find(&format!(
            r#""query":"q","sources":["notes"],"limit":1,"deadline_ms":10,"candidates":[{candidates}]"#
        ))
    };
    let entry = |key: usize, fields: &str| {
        format!(r#"{{"source":"notes","key":"n-{key}","revision":0,"fields":{fields}}}"#)
    };
    let many = |count: usize| {
        (0..count)
            .map(|key| entry(key, r#"["f"]"#))
            .collect::<Vec<_>>()
            .join(",")
    };
    decoded(&with(&many(1024)));
    refused_with_id(&with(&many(1025)));
    refused_with_id(&with(""));
    refused_with_id(&with(&format!(
        "{},{}",
        entry(1, r#"["f"]"#),
        entry(1, r#"["g"]"#)
    )));
    refused_with_id(&with(&entry(1, "[]")));
    refused_with_id(&with(
        &entry(1, r#"["f"]"#).replace(r#""source":"notes""#, r#""source":"memory""#),
    ));
    refused_with_id(&with(
        &entry(1, r#"["f"]"#).replace(r#""revision":0"#, r#""revision":0,"revision":1"#),
    ));
    let split = format!(r#"["{}","{}"]"#, "a".repeat(2048), "b".repeat(2048));
    decoded(&with(&entry(1, &split)));
    let over = format!(r#"["{}","{}"]"#, "a".repeat(2048), "b".repeat(2049));
    refused_with_id(&with(&entry(1, &over)));
    let sixteen = format!("[{}]", vec![r#""f""#; 16].join(","));
    decoded(&with(&entry(1, &sixteen)));
    let seventeen = format!("[{}]", vec![r#""f""#; 17].join(","));
    refused_with_id(&with(&entry(1, &seventeen)));
}

#[test]
fn a_line_at_the_bound_with_its_newline_decodes_and_a_longer_one_is_refused_unread() {
    let line = read_with("k", "0", "10");
    let padded = |total: usize| format!("{line}{}", " ".repeat(total - line.len()));
    let bound = portable_contract::MAX_LINE_BYTES;
    assert_eq!(bound, 16_777_216);
    decode_request(padded(bound - 1).as_bytes())
        .expect("with its newline, the line holds the bound");
    assert_eq!(
        decode_request(padded(bound).as_bytes()),
        Err(Malformed { request_id: None })
    );
}
