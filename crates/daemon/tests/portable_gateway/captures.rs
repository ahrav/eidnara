//! Version 2's `capture` on the gateway, which this build denies: the test against [`Workspaces`], the double of the
//! seam, holds that no `capture` calls the daemon and that nothing of one reaches the log.

use portable_contract::{Request, decode_request};
use portable_gateway::{Served, serve};
use serde_json::json;

use super::reach::{Bound, Workspaces, bind_of};
use super::scripted::{json_lines, read_request};

/// An `offer` of one part of each author.
pub(super) fn offer(handle: &str) -> Request {
    let part = |by: &str| format!(r#"{{"id":"a-{by}-kite","by":"{by}","text":"a velvet harbor"}}"#);
    let parts = ["user", "assistant", "tool"].map(part).join(",");
    let line = format!(
        r#"{{"capture":{{"request_id":"c-1","handle":"{handle}","deadline_ms":1000,"offer":{{"parts":[{parts}]}}}}}}"#
    );
    decode_request(line.as_bytes()).expect("a `capture`")
}

/// The Bind listed `capture`, `infer` and `memory` under version 2: every `offer` is `denied` with no
/// call, under the binding's handle, sent again and under another handle, in equal answers. The Read behind them is the
/// control of the calls. The log holds the outcome and nothing else of a `capture`.
#[tokio::test]
async fn every_capture_is_denied_with_no_call_and_its_text_reaches_no_log() {
    let double = Workspaces::default();
    double.write("ws-own", 1, "own", "alpha");
    let mut bind = bind_of("ws-own", &[]);
    bind.operations
        .extend(["capture", "infer"].map(str::to_owned));
    let mut bound = Bound::new(&double, &bind).await;
    assert_eq!(json!(bound.answer)["version"], 2);
    let handle = bound.handle.clone();
    let requests = [offer(&handle), offer(&handle), offer("another-handle")];
    let count = requests.len();
    let before = double.store().seam_calls;
    let (served, answers, mut log) = bound.serve(&requests).await;
    assert_eq!(served, Served::Ended);
    let denied = json!({"request_id": "c-1", "outcome": "denied"});
    assert_eq!(answers, vec![denied; count]);
    assert_eq!(double.store().seam_calls, before);
    for line in &mut log[..count] {
        assert!(line["duration_us"].take().is_u64(), "{line}");
    }
    let noted = json!({"event": "answered", "request_id": "c-1", "outcome": "denied", "duration_us": null, "wait_us": 0});
    let ended = json!({"event": "input_ended"});
    assert_eq!(log, [vec![noted; count], vec![ended]].concat());
    let read = Request::Read(read_request(&handle, "own", 1, 1000));
    let (_, answers, _) = bound.serve(&[read]).await;
    assert_eq!(answers[0]["outcome"], "content");
    assert!(double.store().seam_calls > before);
}

/// A `capture` that the contract refuses leaves its fault in the log and nothing of its part: neither the id, nor the word
/// that is no author, nor the text.
#[tokio::test]
async fn a_refused_capture_leaves_its_fault_and_nothing_of_a_part_in_the_log() {
    let double = Workspaces::default();
    let mut bound = Bound::new(&double, &bind_of("ws-own", &[])).await;
    let part = json!({"id": "a-marked-kite", "by": "a-marked-author", "text": "a marked harbor"});
    let line = json!({"capture": {"request_id": "c-1", "handle": bound.handle, "deadline_ms": 1000,
        "offer": {"parts": [part]}}});
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let input = format!("{line}\n");
    let served = serve(&mut bound.gateway, input.as_bytes(), &mut output, &mut log).await;
    assert_eq!(served.unwrap(), Served::Ended);
    let refused = json!({"request_id": "c-1", "refusal": "malformed_request"});
    assert_eq!(json_lines(output), [refused]);
    let mut log = json_lines(log);
    assert!(log[0]["duration_us"].take().is_u64(), "{}", log[0]);
    let fault = json!({"what": "out_of_range", "member": "offer"});
    let noted = json!({"event": "answered", "request_id": "c-1", "outcome": "malformed_request", "fault": fault,
        "duration_us": null, "wait_us": 0});
    assert_eq!(log[0], noted);
}
