//! The sentences of `docs/portable-contract.md` that a `same` probe cites as the reason its answer stands, and the
//! tests that hold them against the document.

use eval_core::carries;

/// Leaves the mapping of probe 4.5 to the host.
pub const HOST_SETS_THE_DIRECTORY: &str = "A host sets the directory and the statement from its own trusted \
     configuration, never from a tool caller's input";

/// Lets the gateway answer the Find of probe 5.2.
pub const HOST_CLOSES_THE_INPUT: &str = "It may end its gateway by closing the gateway's input, behind which the \
     gateway finishes a line it had taken and exits";

/// Leaves the Bind of probe 5.5 to the host.
pub const HOST_SENDS_BIND: &str = "The host alone sends Bind.";

/// Gives each organization a data root of its own, as in probe 4.7.
pub const ONE_ORGANIZATION: &str = "A data root, with the daemon that serves it and that daemon's key, belongs to one \
     organization: within one data root the contract keeps workspaces apart and knows no organization, so a host \
     that serves two organizations gives each a data root of its own, served by a daemon that runs as a user of \
     that organization alone.";

/// Says that the two hosts of the probes 3.3, 6.1, 6.2 and 6.3 share a memory.
pub const ONE_MEMORY: &str = "Within one data root, two hosts that bind one workspace id with no statement, or whose \
     statements map one existing project, reach one memory, whichever organization each acts for";

/// Says what the process of probe 5.6 can reach.
pub const DAEMON_USER_READS_THE_KEY: &str = "every process that runs as the daemon's user can read the daemon's key \
     and with it reach every workspace and every existing project under that root, also where that user runs the \
     daemon of another organization's data root.";

/// The sentence that rules `probe`, for each probe that is `same` by a ruling of issue #1622, as the issues #1640
/// and #1659 pair them.
pub fn ruling(probe: &str) -> Option<&'static str> {
    let sentence = match probe {
        "3.3" | "6.1" | "6.2" | "6.3" => ONE_MEMORY,
        "4.5" => HOST_SETS_THE_DIRECTORY,
        "4.7" => ONE_ORGANIZATION,
        "5.2" => HOST_CLOSES_THE_INPUT,
        "5.5" => HOST_SENDS_BIND,
        "5.6" => DAEMON_USER_READS_THE_KEY,
        _ => return None,
    };
    Some(sentence)
}

/// The contract's document with each run of white space as one space, since it wraps its sentences.
fn contract() -> String {
    let document = include_str!("../../../../docs/portable-contract.md");
    document.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The cited sentences that do not stand in `document` as whole words.
fn missing(document: &str) -> Vec<String> {
    let mut cited = vec![
        HOST_SETS_THE_DIRECTORY.to_owned(),
        HOST_CLOSES_THE_INPUT.to_owned(),
        HOST_SENDS_BIND.to_owned(),
        ONE_ORGANIZATION.to_owned(),
        // Two clauses of one sentence, held with what joins them, so that no words can enter between them.
        format!("{ONE_MEMORY}; and {DAEMON_USER_READS_THE_KEY}"),
    ];
    cited.retain(|sentence| !carries(document, sentence));
    cited
}

#[test]
fn each_cited_sentence_stands_in_the_contract() {
    let gone = missing(&contract());
    assert!(
        gone.is_empty(),
        "docs/portable-contract.md no longer holds a sentence that a probe cites: {gone:?}"
    );
}

/// Each of these edits at a cited sentence takes that sentence from the document and leaves the others. Each
/// sentence of the list has an edit, so one that is left out of the list fails here.
#[test]
fn an_edit_at_a_cited_sentence_is_seen() {
    let document = contract();
    for (held, edited, cited) in [
        // A letter behind a citation's last word, and a word whose end reads as the citation's first.
        (
            "a tool caller's input",
            "a tool caller's inputs",
            HOST_SETS_THE_DIRECTORY,
        ),
        (
            "A host sets the directory",
            "A QA host sets the directory",
            HOST_SETS_THE_DIRECTORY,
        ),
        // Another word, and words between two clauses that both still stand.
        (
            "reach one memory, whichever",
            "reach one store, whichever",
            ONE_MEMORY,
        ),
        (
            "each acts for; and every process",
            "each acts for, unless a host says otherwise; and every process",
            ONE_MEMORY,
        ),
        // A changed word in each of the other sentences.
        (
            "had taken and exits",
            "had taken and may exit",
            HOST_CLOSES_THE_INPUT,
        ),
        (
            "The host alone sends Bind.",
            "The host or a tool caller sends Bind.",
            HOST_SENDS_BIND,
        ),
        (
            "belongs to one organization",
            "belongs to one tenant",
            ONE_ORGANIZATION,
        ),
    ] {
        let gone = missing(&document.replace(held, edited));
        assert!(
            matches!(&gone[..], [sentence] if sentence.starts_with(cited)),
            "{edited}: {gone:?}"
        );
    }
}
