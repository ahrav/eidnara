//! What a refused line costs the gateway: one typed decode, whose memory is counted by an allocator of this test's
//! own.

use portable_contract::{MAX_LINE_BYTES, decode_request};
use portable_gateway::{Gateway, GatewayConfig, Served, serve};

/// Counts the bytes the allocator hands out on a thread that asks for it.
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

/// The bytes `work` allocates on this thread, and its answer.
fn allocated<T>(work: impl FnOnce() -> T) -> (usize, T) {
    COUNTED.with(|counted| counted.set(Some(0)));
    let answer = work();
    let bytes = COUNTED.with(|counted| counted.replace(None)).unwrap();
    (bytes, answer)
}

/// The bytes a gateway with no binding allocates as it serves `line`, beside its line's buffer, and its log.
fn served(line: &str) -> (usize, String) {
    let runtime = tokio::runtime::Builder::new_current_thread().build();
    let runtime = runtime.expect("a runtime");
    let mut gateway = Gateway::new(GatewayConfig::new("/nonexistent/connection.json"));
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let (served, ended) =
        allocated(|| runtime.block_on(serve(&mut gateway, line.as_bytes(), &mut output, &mut log)));
    assert_eq!(ended.unwrap(), Served::Ended);
    let log = String::from_utf8(log).unwrap();
    (served.saturating_sub(MAX_LINE_BYTES), log)
}

/// A `reach` that decodes is decoded once: a gateway that checked the request as one built in code would copy its
/// directories, encode them and decode them again.
#[test]
fn a_reach_is_decoded_once() {
    let directory = "d".repeat(4_000);
    let entry = |number: u32| {
        format!(
            r#"{{"source":"s{number}","workspace":"w{number}","directory":"/{directory}","existing_project":true}}"#
        )
    };
    let entries = (0..16).map(entry).collect::<Vec<_>>().join(",");
    let line = format!(r#"{{"reach":{{"request_id":"h-1","handle":"h","sources":[{entries}]}}}}"#);
    let (one, request) = allocated(|| decode_request(line.as_bytes()));
    assert!(request.is_ok() && one > 64_000, "{one}");
    let (beside, log) = served(&line);
    assert!(log.contains(r#""outcome":"denied""#), "{log}");
    assert!(beside < one + one / 2, "{one} bytes, and {beside}");
}

/// A refused line is decoded once for its refusal and its fault: the typed decode's error quotes this line's value at
/// six times its length, so a gateway that decoded the line again for the log would allocate those bytes twice. Beside
/// one decode the gateway allocates its line's buffer, which holds the line bound.
#[test]
fn a_refused_line_is_decoded_once_for_its_answer_and_its_log() {
    let quoted = "\u{7f}".repeat(1 << 20);
    let line = format!(
        r#"{{"find":{{"request_id":"f-1","handle":"h","query":"q","sources":["memory"],"limit":"{quoted}","deadline_ms":500}}}}"#
    );
    let (one, refused) = allocated(|| decode_request(line.as_bytes()));
    assert!(refused.is_err());
    assert!(one > 6 << 20, "the error quotes the value: {one}");

    let (beside, log) = served(&line);
    // The decode stopped right behind the value of another type, which the member `deadline_ms` follows.
    let at = line.find(r#","deadline_ms""#).unwrap();
    let fault = format!(r#""fault":{{"what":"wrong_type","member":"limit","at":{at}}}"#);
    assert!(log.contains(&fault), "{log}");
    assert!(
        (one..one + one / 2).contains(&beside),
        "one decode allocates {one} bytes, and the gateway {beside}"
    );
}
