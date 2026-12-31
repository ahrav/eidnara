//! Outside seat h394 (explore, system; O5.3). A measurement, not a test of the suite: the daemon's statement of the rule
//! "which bytes of a user's message are a block that a plugin put there" laid beside the OpenCode plugin's, on every
//! text of a corpus that `packages/e2e-tests/outside-h394/gen.ts` wrote with the plugin's answer.
//!
//! Two relations are counted, both the repository's own. The block relation is the fixture's sentence "the daemon's
//! `holds_injected_block` finds a block exactly where the two differ"
//! (`a_block_is_found_exactly_where_the_plugin_takes_one_out`). The notice relation is "reminders and white space aside,
//! the ranges are what the plugin takes out" (`a_notice_ends_where_the_plugin_ends_it`), asked of a text without the
//! initiator's comment and word by word: each plain word of a corpus text is another word (`w0`, `w1`, ...), a word
//! inside of a reminder as the daemon pairs the tags is set aside on both sides, and of each other word the daemon says
//! whether a notice holds it (`injected_notice_ranges`) and the plugin whether it kept it.
//!
//! `H394_CORPUS` names the corpus and `H394_OUT` the file for the texts on which a relation does not hold; a summary
//! goes to `H394_OUT` with `.summary` behind it. Without `H394_CORPUS` the test does nothing.

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::sync::OnceLock;

use regex::Regex;
use serde_json::json;

use super::{
    OMO_INTERNAL_INITIATOR_MARKER, holds_injected_block, injected_notice_ranges, pasted_ranges,
    reminder_ranges, replaced_reminders,
};

/// The texts of one relation and direction that a shard writes out; each one behind it is counted alone.
const WRITTEN_PER_RELATION: u64 = 3000;

fn plain_word() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new("w[0-9]+").unwrap())
}

#[test]
#[ignore = "a measurement of an outside seat; it reads the corpus that H394_CORPUS names"]
fn the_plugin_and_the_daemon_find_the_same_blocks() {
    let Ok(corpus) = std::env::var("H394_CORPUS") else {
        return;
    };
    let out = std::env::var("H394_OUT").expect("H394_OUT names the file for the disagreements");
    let reader = BufReader::new(std::fs::File::open(&corpus).expect("the corpus opens"));
    let mut written = BufWriter::new(std::fs::File::create(&out).expect("the output opens"));
    let (mut texts, mut plugin_takes, mut daemon_holds) = (0_u64, 0_u64, 0_u64);
    // The block relation, by its two directions.
    let (mut plugin_alone, mut daemon_alone) = (0_u64, 0_u64);
    // The notice relation: the texts asked, and by direction and by whether the text holds something pasted whole, where
    // the daemon's rule is another by its own word. `[plain, pasted]` each.
    let mut notice_asked = 0_u64;
    let (mut plugin_offers, mut daemon_leaves) = ([0_u64; 2], [0_u64; 2]);
    for line in reader.lines() {
        let line = line.expect("a line of the corpus");
        let row: Vec<String> = serde_json::from_str(&line).expect("a line is an array of texts");
        let text = &row[0];
        let kept = row.get(1);
        texts += 1;
        let holds = holds_injected_block(text);
        plugin_takes += u64::from(kept.is_some());
        daemon_holds += u64::from(holds);
        if holds != kept.is_some() {
            let count = if holds {
                &mut daemon_alone
            } else {
                &mut plugin_alone
            };
            *count += 1;
            if *count <= WRITTEN_PER_RELATION {
                let row = json!({
                    "relation": "block",
                    "text": text,
                    "plugin_kept": kept,
                    "daemon_holds": holds,
                });
                writeln!(written, "{row}").expect("a disagreement is written");
            }
        }
        if text.contains(OMO_INTERNAL_INITIATOR_MARKER) {
            continue;
        }
        notice_asked += 1;
        let reminders = reminder_ranges(text);
        let notices = injected_notice_ranges(text);
        let within = |ranges: &[std::ops::Range<usize>], at: usize| {
            ranges.iter().any(|range| range.contains(&at))
        };
        let (mut aside, mut daemon_user) = (BTreeSet::new(), BTreeSet::new());
        for word in plain_word().find_iter(text) {
            if within(&reminders, word.start()) {
                aside.insert(word.as_str());
            } else if !within(&notices, word.start()) {
                daemon_user.insert(word.as_str());
            }
        }
        let plugin_user: BTreeSet<&str> = plain_word()
            .find_iter(kept.unwrap_or(text))
            .map(|word| word.as_str())
            .filter(|word| !aside.contains(word))
            .collect();
        if plugin_user == daemon_user {
            continue;
        }
        // The plugin offers these as the user's words and the daemon reads them in a notice.
        let offered: Vec<&str> = plugin_user.difference(&daemon_user).copied().collect();
        // The plugin took these out and the daemon leaves them to the user.
        let left: Vec<&str> = daemon_user.difference(&plugin_user).copied().collect();
        let pasted = usize::from(!pasted_ranges(&replaced_reminders(text, " ")).is_empty());
        let mut write = false;
        if !offered.is_empty() {
            plugin_offers[pasted] += 1;
            write |= plugin_offers[pasted] <= WRITTEN_PER_RELATION;
        }
        if !left.is_empty() {
            daemon_leaves[pasted] += 1;
            write |= daemon_leaves[pasted] <= WRITTEN_PER_RELATION;
        }
        if write {
            let row = json!({
                "relation": if pasted == 1 { "notice_pasted" } else { "notice" },
                "text": text,
                "plugin_kept": kept,
                "plugin_offers_daemon_notices": offered,
                "plugin_takes_daemon_leaves": left,
                "daemon_notices": notices.iter().map(|range| [range.start, range.end]).collect::<Vec<_>>(),
                "daemon_reminders": reminders.iter().map(|range| [range.start, range.end]).collect::<Vec<_>>(),
            });
            writeln!(written, "{row}").expect("a disagreement is written");
        }
    }
    written.flush().expect("the disagreements reach the file");
    let summary = json!({
        "corpus": corpus,
        "texts": texts,
        "plugin_takes": plugin_takes,
        "daemon_holds": daemon_holds,
        "block_plugin_alone": plugin_alone,
        "block_daemon_alone": daemon_alone,
        "notice_asked": notice_asked,
        "notice_plugin_offers": plugin_offers[0],
        "notice_daemon_leaves": daemon_leaves[0],
        "notice_pasted_plugin_offers": plugin_offers[1],
        "notice_pasted_daemon_leaves": daemon_leaves[1],
    });
    std::fs::write(format!("{out}.summary"), format!("{summary}\n"))
        .expect("the summary is written");
}
