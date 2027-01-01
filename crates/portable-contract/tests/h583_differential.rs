//! Outside seat h583 (explore, fields), 1 January 2027: the crate's verdicts on a generated set of rejected-approach
//! texts, for a byte comparison with the plugin's verdicts on the same set. The seat's generator writes the set;
//! without `H583_CORPUS` this test does nothing. It stands on the seat's own branch, and no ticket lands it.

use std::fmt::Write as _;

use portable_contract::{REJECTED_APPROACH, expired};

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16).expect("two hex digits"))
        .collect()
}

/// Each line of `H583_CORPUS` is the hex of a summary's UTF-8 and three instants; each line of `H583_OUT` holds
/// `1` where the summary has expired at that instant and `0` where it has not.
#[test]
fn h583_verdicts_on_the_generated_set() {
    let (Ok(corpus), Ok(out)) = (std::env::var("H583_CORPUS"), std::env::var("H583_OUT")) else {
        return;
    };
    let corpus = std::fs::read_to_string(corpus).expect("the corpus is read");
    let mut verdicts = String::new();
    for line in corpus.lines() {
        let mut parts = line.split(' ');
        let summary = String::from_utf8(unhex(parts.next().expect("a summary"))).expect("UTF-8");
        for now in parts {
            let now: u64 = now.parse().expect("an instant");
            verdicts.push(if expired(REJECTED_APPROACH, &summary, now) {
                '1'
            } else {
                '0'
            });
        }
        writeln!(verdicts).unwrap();
    }
    std::fs::write(out, verdicts).expect("the verdicts are written");
}
