//! The sentences of `docs/portable-contract.md` that a `same` probe cites as the reason its answer stands, and the
//! test that the document still holds each of them.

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

/// Each run of white space in the document counts as one space, since the document wraps its sentences.
#[test]
fn each_cited_sentence_stands_in_the_contract() {
    let document = include_str!("../../../../docs/portable-contract.md");
    let document = document.split_whitespace().collect::<Vec<_>>().join(" ");
    // Two clauses of one sentence, held with what joins them, so that no words can enter between them.
    let within_one_root = format!("{ONE_MEMORY}; and {DAEMON_USER_READS_THE_KEY}");
    for sentence in [
        HOST_SETS_THE_DIRECTORY,
        HOST_CLOSES_THE_INPUT,
        HOST_SENDS_BIND,
        ONE_ORGANIZATION,
        &within_one_root,
    ] {
        assert!(
            document.contains(sentence),
            "docs/portable-contract.md no longer holds a sentence that a probe cites: {sentence:?}"
        );
    }
}
