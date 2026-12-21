//! What decoding an answer asks of the allocator: the bytes the answer keeps, and nothing for a member it passes
//! over or does not take.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use portable_contract::{
    FindAnswer, FindBody, FindResult, MAX_LINE_BYTES, MAX_TEXT_FIELD_BYTES, MemoryContent,
    ReadAnswer, ReadBody, ReadOutcome, SourceReport, decode_answer,
};

/// Counts the bytes each thread asks for; a `realloc` counts its new size, since it may be a new block.
struct Counting;

thread_local! {
    static ASKED: Cell<usize> = const { Cell::new(0) };
}

fn count(bytes: usize) {
    // A thread that is ending holds no cell, and its bytes are no test's.
    let _ = ASKED.try_with(|asked| asked.set(asked.get() + bytes));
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

/// What `decode` gives, and the bytes it asked of the allocator.
fn asked<T>(decode: impl FnOnce() -> T) -> (T, usize) {
    let before = ASKED.get();
    let decoded = decode();
    (decoded, ASKED.get() - before)
}

fn missing() -> Option<ReadAnswer> {
    Some(ReadAnswer {
        request_id: Some("r-1".to_owned()),
        body: ReadBody::Answered(ReadOutcome::Missing),
    })
}

/// A `missing` answer whose line is filled to the line bound with `member`, repeated, which the outcome does
/// not carry.
fn filled(member: &str) -> Vec<u8> {
    let head = r#"{"request_id":"r-1","outcome":"missing""#;
    let count = (MAX_LINE_BYTES - 2 - head.len()) / member.len();
    let padding = MAX_LINE_BYTES - 2 - head.len() - count * member.len();
    let line = format!("{head}{}{}}}", member.repeat(count), " ".repeat(padding));
    assert_eq!(
        line.len(),
        MAX_LINE_BYTES - 1,
        "the line stands at the bound"
    );
    line.into_bytes()
}

#[test]
fn a_line_at_the_bound_costs_its_answer_alone_whatever_else_it_holds() {
    // The answer keeps its request id, three bytes. A decoder that collects the members of the line, or their
    // names, before it reads them asks for more than the line's own size here.
    let unknown = [
        r#","u":0"#,
        r#","u":[{"a":"b"},[1.5e3,true,null]]"#,
        r#","later\u0031":"a text with an \"escape\" \ud83d\ude00""#,
    ];
    for member in unknown {
        let line = filled(member);
        let (answer, bytes) = asked(|| decode_answer::<ReadAnswer>(&line));
        assert_eq!(answer, missing(), "{member}");
        assert_eq!(bytes, 3, "{member}");
    }
    // One member that the outcome does not carry, at its full size: nothing is taken of it.
    let text = "x".repeat(MAX_TEXT_FIELD_BYTES);
    let line = format!(
        r#"{{"request_id":"r-1","outcome":"missing","key":"{text}\n","content":{{"summary":"{text}\n"}}}}"#
    );
    let (answer, bytes) = asked(|| decode_answer::<ReadAnswer>(line.as_bytes()));
    assert_eq!(answer, missing());
    assert_eq!(bytes, 3);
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
fn a_find_answer_costs_less_than_twice_what_it_keeps() {
    let results: Vec<String> = (0..32)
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
    assert_eq!((results.len(), sources.len()), (32, 1));
    // The two lists at their lengths and the strings in them. A list grows as its entries arrive, which asks
    // for less than twice its last size; a decoder that builds every value of the line first asks for more.
    let kept = "r-1".len()
        + 32 * (size_of::<FindResult>() + "memory".len() + "decision/one-writer-lease-0000".len())
        + size_of::<SourceReport>()
        + "memory".len();
    assert!(
        (kept..2 * kept).contains(&bytes),
        "{bytes} bytes for {kept} kept"
    );
}
