OUTSIDE use: under `review: memory` the list is four hashes, `show` says "not applied" of a rule that left the block, and a proposal can be answered neither yes nor no

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h198 (use, usability), build of the tip `3bf3cb084d`, Pi 1.10.0 and OpenCode 1.19.6, scripted model behind my proxy. The person of this run wants a say in what the review changes, reads section 2 of `docs/memory-reviewer-operations.md`, and takes the two settings that promise it: `"review": "memory"` with the default `contest` in Pi's project, and `"apply": "propose"` in OpenCode's (`~/research/outside/runs/16-memory-mode.txt` to `20-memory-mode-search.txt`).

**Contest (Pi, project `pier`).** 14:42:33 UTC: I type "Print every timestamp in local time, not in UTC."; the store holds "Print every timestamp in UTC.". Daemon log: `selected 4 of 51 memories for review`, `stage 1 job=d620bd2bd3b563f8 ... decision=flagged`, `applied a proposal: job=d620bd2bd3b563f8 disputed`. Then:

    $ eidnara review list
    Project: /data/tsw/tmp/h198.8jxA/p/pier
    3cbf61df06ff3e24aa9e80e25dd817215dcb88c26af45abe68164e66d76dc6ab gen 1 complete selected
    8d34f9666915d7e5a5455dbdcdd11fee4d34c0570b5a99d14c01052c7a3a2803 gen 1 complete selected
    96af59f2d84a63e7d1a6aa396a4272e12474b092d78918343034fdb2909aa865 gen 1 complete selected
    d620bd2bd3b563f8f3bc0e1ab7e32875fa6cc70af8f1ebd4704d374b6891f9ae gen 1 complete selected

Four rows, and none names a memory, an action or a day; which of them changed something is learned by running `show` on each:

    $ eidnara review show 96af59f2...        (and 3cbf61df..., 8d34f966...: 3 of 4)
    The review hold has expired; the proposal is no longer readable.        (exit 1, 90 seconds behind the review)
    $ eidnara review show d620bd2b...
    Action: retire
    Target: memory mem_bcbc15c31f6a7648ba285f8a8e990f41 revision 1 known as of 190 commit token 6
    Support: none
    Contradictions:
      srcev:97645b10b30414d0f430fd69f91136f0f6edd9b4e40c1ce5f114ee7ed1ffe79f [ref-2 0..48]
    Uncertainty: low
    Review expires at: 1799073755886 ms
    Reference only: this proposal is not applied, and viewing it changes nothing.

The target is an id without its text; the reason is a hash and a byte range, with no word of the sentence; the expiry is a count of milliseconds. And "this proposal is not applied" stands beside a rule that has left the block: `/eidnara-memory-mark list timestamp` shows `mem_bcbc15c31f6a7648ba285f8a8e990f41` as `not in block: User stated: Print every timestamp in UTC.`, with no state word at all, and the agent's `eidnara_search` shows the row with `trust=[labeled]` and no `changed_by`, no line that names a dispute or a review. So for this change the count is: surfaces that show the rule out of the block 2, surfaces that say why 0, and the one command that names the review's proposal says it is not applied.

**Propose (OpenCode, project `quay`).** 14:46:28: `"apply": "propose"`. 14:47:03: I type "Keep each function under forty lines from now on."; the store holds "Keep each function under sixty lines.". Daemon log: `left a change proposal for a reader: job=c78b155e662330e0`. `eidnara review show c78b155e...` prints the same form (`Action: retire`, the target's id, `srcev:bf531a58... [ref-2 0..49]`, "Reference only: this proposal is not applied"). Both rules stay in the block (`/eidnara-memory-mark list function`: two rows, both `block`). The reader the proposal was left for then has:

    $ eidnara review accept c78b155e...      -> the usage text, exit 2
    $ eidnara review reject c78b155e...      -> the usage text, exit 2

The document says the proposal "waits for `review.accept` under its review hold", that `review.accept` answers `disabled` until the deployment owner writes `acceptance.json` with both stores' incarnation ids, and that "No record ships"; no packaged program sends `review.accept` either (`grep -rl 'review\.accept' packages/*/src`: one file, a schema's description). So under `propose` a proposal is answered by nobody: it lapses after seven days ("Review expires at"), the memory, by the document, "waits for that proposal" and is reviewed no more until then (the log of the next pass: `1 wait for a pending proposal`), and a person who agrees with it applies it by hand with `/eidnara-memory-mark mark_stale <id>`, which the document does not say.

**One more word a person cannot read.** The same list in `quay` holds `342c61e4... gen 1 abstained (owner_sensitive)`; `show` answers "No selected proposal: there is no completed receipt for this identity, or its outcome selected nothing." Nothing says which memory was passed or what `owner_sensitive` asks of the person.

**Where it stands.** `packages/cli/src/commands/review.ts` (the page and the proposal rendering), `crates/daemon/src/memory_reviewer/wire.rs` (`review.list` items carry the causal identity, generation, outcome and reason alone), `review_cycle.rs` (`apply_proposal`: the contest's `mark_disputed`), `packages/opencode-plugin/src/shared/memory-list.ts` (`listedRow` has no word for a disputed row).

**What I would change.** A list row a person can read: the day, the action, the target's opening words, and whether it was applied (`disputed`, `left for you`, `kept`); in `show`, the target's text and the cited words in place of a hash and a range, a date in place of milliseconds, and for a contest "the rule left the block; the proposal to retire it waits" in place of "not applied". For `propose`, either a command that answers (`eidnara review accept|dismiss <id>`, with whatever record it needs written by `eidnara` itself for the user's own switch), or the document's plain word that under the switch nothing can accept, with the mark that does the same by hand. A legend word in the memory list for a disputed row, with the review named.
