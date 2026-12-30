OUTSIDE use: the resumed task says "the record is gone or marked outdated" of a record that stands unmarked (6 starts in 4 states), and the rule beside it has the host drop the pointer

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h375 (use, usability; for the source's statement O3.2). Build: the default branch's tip `225fe36e0c`, host x86_64. The example `resumed_task` is built from the checkout (debug). Two providers: the pinned build of release 1 (rows c*) and a release build of the tip with the payload of `bun run payload:release` (rows t*), each a daemon under a data root of the seat's own. Every record is written by the README's seeding statement with `directory` and `existing_project:true`. Runs between 21:58 and 22:03 UTC on 30 December; scripts `~/research/outside/cases-pinned.sh` and `cases-tip.sh`, logs `~/research/outside/logs/pinned-run2.log`, `tip-run3.log`, `tip-run4.log`.

**What I did.** One start of the example (it saves source, key, revision and query), then one change, then the second start, then the change taken back and a third start.

| Row | Between the halves | The second start printed (standard error), status | The gateway's log for the Read | The record | The third start, the change taken back |
| --- | --- | --- | --- | --- | --- |
| c7 | the user's file set to `{ "memory": { "enabled": false } }` | `the record is gone or marked outdated; finding again`, `the Find named no result`, 1 | `missing` | stands, revision 1, no mark but `inferred` | `told: content`, revision 1, status 0 |
| t7 | the same, tip | the same two lines, 1 | `missing` | stands | `told: content`, revision 1 |
| t15 | `eidnara-host workspace archive` ("the workspace is archived; its memory is kept ...") | the same two lines, 1 | `missing` | stands | behind `workspace restore`: `told: content`, revision 1 |
| t8b | a record of alice's own, saved under `--principal alice`; the second start under no name | the same two lines, 1 | `missing` | stands | under `--principal alice`: `told: content` |
| t8b | the same, the second start under `--principal bob` | the same two lines, 1 | `missing` | stands | the same |
| c11 | the project's directory renamed, the new path given | the same two lines, 1 | `missing` | stands under the old path | an empty directory made at the old path: `told: content` |

Word for word, row t15:

    [t15.archive] workspace archive exit=0 stdout: {"state":"archived","at":"2026-12-30T22:02:33Z"}
    [t15.second-archived] stderr: resumed_task: the record is gone or marked outdated; finding again
    [t15.second-archived] stderr: resumed_task: the Find named no result
    [t15.second-archived] gateway log: ["c1","bound"] ["c2","missing"] ["c3","complete"]
    [t15.restore] workspace restore exit=0 stdout: {"state":"open"}
    [t15.third-restored] stdout: {"content":{"category":"FACT","rationale":"","summary":"the ferry t15lima sails at nine"},"key":"mem_53b93860b1c7b8a753f31cbd34484168","label":"inferred","revision":1,"source":"memory","told":"content"}

**The counts.** 6 of 6 second starts in 4 states (memory off on both builds, an archive, another reader twice, a moved directory) said that the record "is gone or marked outdated"; in 6 of 6 the record stood, at the saved revision, with no `outdated` mark; in 5 of 5 states the third start read `content` at the saved pair once the state had ended. The two states "memory off" and "archived" are states of the same store, project and principal, so the header's own warning ("under another binding the saved pair can read `missing` though its record stands") does not name them.

**The sentences.**

- The example's line, `crates/portable-conformance/examples/resumed_task.rs` line 265: `say("the record is gone or marked outdated; finding again");`. The run contradicts it in every row above. The tool mode's own text for the same word is careful where this line is not (`crates/portable-gateway/src/tools.rs`, the Read's description): "For `missing`, drop the saved key without inferring why it is missing."
- The example's header, lines 20 to 21: "a host that goes on drops a pair that reads `missing` and saves the pair that it now uses." The contract's client rule on a saved pair (`docs/portable-contract.md` line 1292 and on): "On `missing`, it drops the key for that source". The caller's action for `missing`: "Drop the key stored for that source; the record is gone, never was that source's, or is hidden from the binding."
- The contract on the two states: under memory off "a Read answers `missing`, the answers of a project that holds no memory", and "No answer tells whether the project holds memory"; an archive "withholds that workspace's memory from an existing binding until restore".

**What it means for the statement.** O3.2's second half is "the host rechecks access and fetches the current revision when needed". Here the recheck is right (the reader gets nothing while memory is off, while the workspace is archived, and under another name). What is lost is the pointer: a host that keeps the rule drops source, key and revision in a state that a person ends an hour later, and the Find by the saved query that the rule offers in its place answers nothing in that same state (rows c7, t7, t15: `complete`, no result). The example does not lose it, since it leaves its state file as it is; a host written from the header's last sentence and the client rule does.

**What I would change.** (1) The example's line, to what the Read said and no more: "the saved pair reads `missing` under this binding; finding again" (one string, and the tests that hold the line). (2) One sentence in the client rule and in the header: a `missing` under a binding made while memory is off, or under an archive, ends with that state, so a host that may meet either keeps the pair until a later binding has read it, or accepts the loss. No change of an answer: the contract is right to tell a caller no cause.

**Limits.** Seeded records alone, one record a row, one run a row. A record marked `outdated` by a person's `mark_stale` was not made here, since no command outside a harness makes one; the repository's test `behind_outdated_and_missing_the_task_finds_again_and_takes_an_unmarked_record` holds that case.
