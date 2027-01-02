//! Version 2's `write` that a binding does not allow: the test against [`Workspaces`], the double of the seam, holds that
//! none calls the daemon and that no key, no text and no `write_id` of one reaches the log.

use portable_contract::{BindRequest, Request, WriteForm, decode_request};
use portable_gateway::Served;
use serde_json::{Value, json};

use super::reach::{Bound, Workspaces, bind_of};
use super::scripted::read_request;

/// The four forms of a `write` of the source, those with a pair for the key.
pub(super) fn writes(handle: &str, source: &str, key: &str) -> [Request; 4] {
    let pair = format!(r#""key":"{key}","revision":1"#);
    let content = r#""content":{"category":"DECISION","summary":"a velvet harbor","rationale":"a copper lantern"}"#;
    let order = if source == "host_references" {
        r#","order":1"#
    } else {
        ""
    };
    [
        format!(r#""put":{{{content}}}"#),
        format!(r#""correct":{{{pair},{content}}}"#),
        format!(r#""retire":{{{pair}{order}}}"#),
        format!(r#""refer":{{{pair},"order":1,"fields":["a velvet harbor"]}}"#),
    ]
    .map(|form| {
        let line = format!(
            r#"{{"write":{{"request_id":"w-1","handle":"{handle}","source":"{source}","write_id":"a-lamp","deadline_ms":1000,{form}}}}}"#
        );
        decode_request(line.as_bytes()).expect("a `write`")
    })
}

/// A binding of version 3 whose Bind listed no `write`, for a stored key and one that was never written, one of version 1
/// whose Bind did, one that lists an alias and no `memory`, one that lists `host_records` alone, and one that lists `write`,
/// `memory`, an alias and `host_references`, for a mapped alias, for a `put` and a `correct` of `host_references` and a
/// `refer` of `memory`, which are no forms of those sources, and under
/// another handle: every `write` is `denied`, with no call, but for a `refer` on the binding of version 1, which does not
/// define one and refuses it. The Read
/// behind them is the control of the calls. Of a `write` the log holds the outcome, and the form of a `refer` or
/// a `retire` of `host_references`.
#[tokio::test]
async fn a_write_that_no_binding_allows_makes_no_call_and_its_text_reaches_no_log() {
    let double = Workspaces::default();
    double.write("ws-own", 1, "own", "alpha");
    double.write("w-a", 1, "in-a", "alpha");
    let mut bind = bind_of("ws-own", &["a", "host_references"]);
    bind.versions = vec![3];
    let mut unlisted = Bound::reached_by(&double, &bind, &[("a", "w-a")]).await;
    bind.operations.push("write".to_owned());
    let mut listed = Bound::reached_by(&double, &bind, &[("a", "w-a")]).await;
    for refused in [
        BindRequest {
            versions: vec![1],
            ..bind.clone()
        },
        BindRequest {
            sources: vec!["a".to_owned()],
            ..bind.clone()
        },
        BindRequest {
            sources: vec!["host_records".to_owned()],
            ..bind.clone()
        },
    ] {
        let mut bound = Bound::new(&double, &refused).await;
        let before = double.store().seam_calls;
        let handle = bound.handle.clone();
        let sent = ["memory", "host_records"].map(|source| writes(&handle, source, "own"));
        let (_, answers, _) = bound.serve(&sent.concat()).await;
        let denied = json!({"request_id": "w-1", "outcome": "denied"});
        let malformed = json!({"request_id": "w-1", "refusal": "malformed_request"});
        let of_a_refer = if refused.versions == [1] {
            &malformed
        } else {
            &denied
        };
        let expected = [&denied, &denied, &denied, of_a_refer].map(Value::clone);
        assert_eq!(answers, [expected.clone(), expected].concat());
        assert_eq!(double.store().seam_calls, before, "{refused:?}");
    }
    for (bound, sources) in [
        (
            &mut unlisted,
            &[
                ("memory", "own"),
                ("memory", "unwritten"),
                ("host_references", "own"),
            ][..],
        ),
        (&mut listed, &[("a", "in-a"), ("a", "unwritten")][..]),
    ] {
        let handle = bound.handle.clone();
        let named = sources.iter();
        let named = named.flat_map(|(source, key)| writes(&handle, source, key));
        let [.., refer_of_memory] = writes(&handle, "memory", "own");
        let [put, correct, ..] = writes(&handle, "host_references", "own");
        let requests = [
            &Vec::from_iter(named)[..],
            &[refer_of_memory, put, correct],
            &writes("another-handle", "memory", "own"),
        ]
        .concat();
        let count = requests.len();
        let before = double.store().seam_calls;
        let (served, answers, mut log) = bound.serve(&requests).await;
        assert_eq!(served, Served::Ended);
        let denied = json!({"request_id": "w-1", "outcome": "denied"});
        assert_eq!(answers, vec![denied; count]);
        assert_eq!(double.store().seam_calls, before);
        for line in &mut log[..count] {
            assert!(line["duration_us"].take().is_u64(), "{line}");
        }
        let noted = requests.iter().map(|sent| {
            let mut noted = json!({"event": "answered", "request_id": "w-1", "outcome": "denied", "duration_us": null, "wait_us": 0});
            let sent = &json!(sent)["write"];
            let mut forms = ["refer", "retire"].into_iter();
            if let Some(form) = forms.find(|form| sent["source"] == "host_references" && !sent[form].is_null()) {
                noted["form"] = json!(form);
            }
            noted
        });
        let ended = json!({"event": "input_ended"});
        assert_eq!(log, Vec::from_iter(noted.chain([ended])));
        let read = Request::Read(read_request(&handle, "own", 1, 1000));
        let (_, answers, _) = bound.serve(&[read]).await;
        assert_eq!(answers[0]["outcome"], "content");
        assert!(double.store().seam_calls > before);
    }
    let [Request::Write(mut put), ..] = writes(&unlisted.handle, "memory", "own") else {
        panic!("a `put` decodes as a `write`");
    };
    put.request_id.clone_from(&put.write_id);
    let (_, _, log) = unlisted.serve(&[Request::Write(put)]).await;
    assert_eq!(log[0]["request_id"], "a-lamp");
    assert_eq!(json!(log).to_string().matches("a-lamp").count(), 1);
}

/// Versions 1 and 2 define no `refer` and no `order` of a `retire`: each is refused with no call to the daemon, and the log
/// names the member at fault beside the form. Under version 2 a `retire` of an alias named `host_references` holds none and
/// is `denied`, mapped or not. Rejects a gateway that answers one of the two `denied`, one that hands it on, and a log that
/// leaves the fault out.
#[tokio::test]
async fn a_form_of_version_3_is_refused_under_an_earlier_one_and_the_log_names_its_fault() {
    let double = Workspaces::default();
    let mut bind = bind_of("ws-own", &["host_references"]);
    bind.operations.push("write".to_owned());
    for version in [1, 2] {
        bind.versions = vec![version];
        let mut bound = Bound::new(&double, &bind).await;
        let [.., ordered, refer] = writes(&bound.handle, "host_references", "own");
        let Request::Write(mut unordered) = ordered.clone() else {
            panic!("a `retire` decodes as a `write`");
        };
        if let WriteForm::Retire(retire) = &mut unordered.form {
            retire.order = None;
        }
        let before = double.store().seam_calls;
        let requests = [ordered, refer, Request::Write(unordered)];
        let (_, answers, mut log) = bound.serve(&requests).await;
        let malformed = json!({"request_id": "w-1", "refusal": "malformed_request"});
        let denied = json!({"request_id": "w-1", "outcome": "denied"});
        assert_eq!(answers, [malformed.clone(), malformed, denied], "{version}");
        assert_eq!(double.store().seam_calls, before, "{version}");
        let note = |form: &str, outcome: &str| json!({"event": "answered", "request_id": "w-1", "outcome": outcome, "form": form, "duration_us": null, "wait_us": 0});
        let mut expected = [
            note("retire", "malformed_request"),
            note("refer", "malformed_request"),
            note("retire", "denied"),
        ];
        expected[0]["fault"] = json!({"what": "out_of_range", "member": "retire"});
        expected[1]["fault"] = json!({"what": "not_served", "member": "refer"});
        for line in &mut log[..3] {
            assert!(line["duration_us"].take().is_u64(), "{line}");
        }
        assert_eq!(log[..3], expected, "{version}");
    }
}
