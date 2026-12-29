//! Version 2's `capture` on the gateway, which this build denies: the test against [`Workspaces`], the double of the
//! seam, holds that no `capture` calls the daemon and that nothing of one reaches the log.

use portable_contract::{Request, decode_request};
use portable_gateway::Served;
use serde_json::json;

use super::reach::{Bound, Workspaces, bind_of};
use super::scripted::read_request;

/// An `offer` of one part of each author.
fn offer(handle: &str) -> Request {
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
