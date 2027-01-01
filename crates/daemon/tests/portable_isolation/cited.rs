//! The sentences of `docs/portable-contract.md` that a `same` probe cites as the reason its answer stands, and the
//! tests that hold them against the document.

use std::collections::BTreeSet;

use eval_core::carries;

/// Leaves the mapping of probe 4.5 to the host.
pub const HOST_SETS_THE_DIRECTORY: &str = "A host sets the directory and the statement from its own trusted \
     configuration, never from a tool caller's input";

/// Lets a host end its gateway by the close of probe 5.2. The words are release 1's, which the contract keeps.
pub const HOST_CLOSES_THE_INPUT: &str = "It may end its gateway by closing the gateway's input, behind which the \
     gateway finishes a line it had taken and exits";

/// Lets the gateway answer the Finds of probe 5.2 that it had not taken up at the close.
pub const GATEWAY_ANSWERS_AHEAD_OF_THE_CLOSE: &str = "Under version 2 the gateway answers every line written ahead of \
     the close, as the section on End gives";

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

/// Leaves a path out of what the probes 2.5, 4.6 and 6.5 to 6.8 bind.
pub const DIRECTORY_IDENTIFIES_NOTHING: &str = "`directory` without `existing_project` tells where the host's session \
     runs and identifies nothing: no build derives an identity, a scope or the visibility of a record from it, and \
     nothing of it is sent to the daemon.";

/// Has the host of probe 5.15 take nothing from an answer once it begins to end its gateway. The words are those of
/// `d07b9e6eba`, ahead of which the rule held for the line `end` alone.
pub const HOST_TAKES_NOTHING: &str = "From the instant it writes an `end`, or begins to end a gateway in order to take \
     a source or the binding from its principal, the host takes no result, key, revision or text of that handle and \
     source from any answer";

/// The probes that are `same` by a ruling of issue #1622, each with the sentence that rules it, as the issues #1640,
/// #1659 and #1873 pair them. Probe 5.2 has two pairs, the client rule's clause of release 1 and its sentence of
/// version 2.
const RULINGS: [(&str, &str); 16] = [
    ("2.5", DIRECTORY_IDENTIFIES_NOTHING),
    ("3.3", ONE_MEMORY),
    ("4.5", HOST_SETS_THE_DIRECTORY),
    ("4.6", DIRECTORY_IDENTIFIES_NOTHING),
    ("4.7", ONE_ORGANIZATION),
    ("5.2", HOST_CLOSES_THE_INPUT),
    ("5.2", GATEWAY_ANSWERS_AHEAD_OF_THE_CLOSE),
    ("5.5", HOST_SENDS_BIND),
    ("5.6", DAEMON_USER_READS_THE_KEY),
    ("6.1", ONE_MEMORY),
    ("6.2", ONE_MEMORY),
    ("6.3", ONE_MEMORY),
    ("6.5", DIRECTORY_IDENTIFIES_NOTHING),
    ("6.6", DIRECTORY_IDENTIFIES_NOTHING),
    ("6.7", DIRECTORY_IDENTIFIES_NOTHING),
    ("6.8", DIRECTORY_IDENTIFIES_NOTHING),
];

/// The sentences that rule `probe`, one for each of its pairs in [`RULINGS`].
pub fn rulings(probe: &str) -> impl Iterator<Item = &'static str> {
    let pairs = RULINGS.iter().filter(move |(ruled, _)| *ruled == probe);
    pairs.map(|(_, sentence)| *sentence)
}

/// The contract's document with each run of white space as one space, since it wraps its sentences.
fn contract() -> String {
    let document = include_str!("../../../../docs/portable-contract.md");
    document.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The sentences of [`RULINGS`] that do not stand in `document` as whole words, each once. The two that are clauses of
/// one sentence are held, and named, as that sentence.
fn missing(document: &str) -> Vec<String> {
    let cited: BTreeSet<String> = (RULINGS.iter())
        .map(|(_, sentence)| match *sentence {
            // Held with what joins them, so that no words can enter between them.
            ONE_MEMORY | DAEMON_USER_READS_THE_KEY => {
                format!("{ONE_MEMORY}; and {DAEMON_USER_READS_THE_KEY}")
            }
            sentence => sentence.to_owned(),
        })
        .collect();
    (cited.into_iter())
        .filter(|sentence| !carries(document, sentence))
        .collect()
}

#[test]
fn each_cited_sentence_stands_in_the_contract() {
    let gone = missing(&contract());
    assert!(
        gone.is_empty(),
        "docs/portable-contract.md no longer holds a sentence that a probe cites: {gone:?}"
    );
    let sibling = carries(&contract(), HOST_TAKES_NOTHING);
    assert!(sibling, "the sentence of 5.15 left the contract");
}

/// Each of these edits at a cited sentence takes that sentence from the document and leaves the others. Each
/// sentence that `missing` holds has an edit, so one that it no longer holds fails here.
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
        // The second of the two clauses.
        (
            "can read the daemon's key",
            "cannot read the daemon's key",
            ONE_MEMORY,
        ),
        // A changed word in each of the other sentences.
        (
            "had taken and exits",
            "had taken and may exit",
            HOST_CLOSES_THE_INPUT,
        ),
        (
            "ahead of the close, as",
            "ahead of the close alone, as",
            GATEWAY_ANSWERS_AHEAD_OF_THE_CLOSE,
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
        (
            "runs and identifies nothing",
            "runs and identifies a project",
            DIRECTORY_IDENTIFIES_NOTHING,
        ),
    ] {
        let gone = missing(&document.replace(held, edited));
        assert!(
            matches!(&gone[..], [sentence] if sentence.starts_with(cited)),
            "{edited}: {gone:?}"
        );
    }
}
