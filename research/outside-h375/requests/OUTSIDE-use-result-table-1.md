OUTSIDE use: result table, part 1 of 2: the example `resumed_task` between its two starts, 33 rows from 111 starts on two builds

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h375 (use, usability; for the source's statement O3.2). Host x86_64 (`uname -m`). The example `resumed_task` and the reference client are built from the default branch's tip `225fe36e0c` (debug, `cargo build -p portable-conformance --example reference_client --example resumed_task`). Two providers, each a gateway and a daemon of one build under a data root of the seat's own, with a home and a configuration directory of the seat's own: **P**, the pinned build of release 1, unpacked and started by the README's block; **T**, a release build of the tip (`cargo build --release -p daemon --bin eidnara-host --locked`, payload by `bun run inputs:fetch` and `bun run payload:release`, started with `--payload-dir` and the manifest's digest). Every record was written by the README's seeding statement with `directory` and `existing_project:true`; every seeded record reads `inferred` on both builds, for each of the four source kinds (`assistant`, `model`, `memory_classifier`, `user`: 4 of 4 on P and on T). Runs between 21:56 and 22:30 UTC on 30 December, one run a row unless a count is given. Scripts and every answer: `~/research/outside/` (`cases-pinned.sh`, `cases-tip.sh`, `rt.sh`, `out/`, `state/`, `logs/`), and on the branch `eid-outside/eid-1/outside-h375-usability` under `research/outside-h375/`.

"Right" in the last column means: what the task printed is the current revision of the record for its reader, or it printed nothing where nothing stands for that reader.

| Row | Build | Between the two starts | The second start: `told`, or its lines on standard error | Status | Held against what stands |
| --- | --- | --- | --- | --- | --- |
| walk | P | nothing | `content`, revision 1 | 0 | right |
| t0 | T | nothing | `content`, revision 1 | 0 | right |
| c1 | P | corrected once | `the record changed; reading its current revision`; `changed`, revision 2, the new text | 0 | right |
| c2 | P | corrected five times | the same line once; `changed`, revision 6, the fifth text | 0 | right, one follow |
| t1b | T | corrected once; five times | `changed`, revision 2; `changed`, revision 6 | 0 | right |
| c3 | P | retired, no other record with the word | `the record is gone or marked outdated; finding again`, `the Find named no result` | 1 | right: nothing stands |
| c4, c4u | P | retired, a replacement written (source kind `assistant`; `user`) | `...finding again`, `only a record marked `inferred` is left; no result` | 1 | a record stands and is not taken |
| c5 | P | retired, another fact with the word stands | the same | 1 | the same |
| t4 | T | retired, a replacement by `user` | the same; a start with no state file then takes the replacement, `content` | 1; 0 | the resumed start takes none, the fresh one takes it |
| t5a | T | erased by `workspace erase-record` (first answer `{"cause":"claim_artifacts","joined":[],"state":"pending"}`, status 1) | `...finding again`, `the Find named no result` | 1 | right |
| t5b | T | corrected, then the correction erased by the id the correction printed | the same | 1 | right |
| t6 | T | `workspace delete-memory` (`workspace show`: 1 memory, then 0) | the same; with a record written anew: `only a record marked `inferred` is left; no result` | 1 | right; then as c4 |
| c7 | P | memory off in the user's file | `...gone or marked outdated; finding again`, `the Find named no result`; memory on again: `content`, revision 1 | 1; 0 | the record stands; the line says it is gone |
| t7 | T | the same | the same; the same | 1; 0 | the same |
| t15 | T | `workspace archive`; then `workspace restore` | the same; `content`, revision 1 | 1; 0 | the same |
| t8a | T | a record of the workspace; the second start under `--principal alice` | `content`, revision 1 | 0 | right |
| t8b | T | alice's own record, saved under alice; second start under no name, under bob, under alice | `...finding again`, `the Find named no result` (twice); `content` | 1; 1; 0 | right for each reader; the line says "gone" |
| t8c | T | alice's own record saved; a record of the workspace holds the word; second start under no name, under bob | `...finding again`, `only a record marked `inferred` is left; no result` (twice) | 1; 1 | as c4 |
| c9 | P | `stop`, `start`, the second start at once | `content` | 0 | right |
| t9 | T | the same | `content` | 0 | right |
| w1 | P | five plain restarts; five with the README's copy of `context` put back | served 5 of 5; **not served 5 of 5** (`the Read was not served; see the gateway's log`, log `unavailable`), the same start again served 5 of 5 | 0; 1 then 0 | right once it is sent again |
| w1 | T | the same | served 5 of 5; served 5 of 5 | 0 | right |
| c10 | P | no daemon runs | `the Bind was refused; see the gateway's log` (log: `daemon_unreachable`, `"cause":"discovery_failed"`); behind `start`: `content` | 1; 0 | right; the state file stays |
| c11 | P | the directory renamed | the new path: `...finding again`, `the Find named no result`; the old path: `the Bind was refused; see the gateway's log` (log `directory_unresolved`); an empty directory made at the old path: `content` | 1; 1; 0 | the record stands under the old path's name |
| t17 | T | the second start through the pinned build's gateway program, under T's root | `content` | 0 | right |
| t20 | T | the second start under a second data root of the same build, seeded with the same name and another summary | `content`, with the other root's text | 0 | **a text the task never used, told as unchanged** |
| b1 | P | the README's way back: the copy put back, the record corrected anew | at once: not served (as w1); then `content` at the saved revision 2 with the new correction's text | 1; 0 | **the same: one pair, two texts** |
| b2 | P | the copy put back, nothing written | `changed`, revision 1, the older text | 0 | right for the store as it is now |
| stale | T | a state file left by another task (another store, another query) given to a first start | `...finding again`, `the Find named no result`, though a record holds the query that was typed | 1 | the saved query is asked, not the typed one (the header says so) |
| k1 | T | `kill -KILL` at half way, standard input held open | no process left, the state file whole; the second start: `content` | 0 | right, as the header says |
| k2 | T | `kill -KILL` while the gateway comes up (a gateway that waits 4 s) | the waiting gateway alone after 1 s, no process after 6 s (`eidnara-host gateway: broken pipe`), no state file | - | right: the task is at its start |
| q1 | T | the query typed as the record's own words; then the record erased | the state file (130 bytes) holds the summary's bytes, also behind the erase; `...finding again`, `the Find named no result` | 1 | right for the store; the words stay with the host |
| h2 | P, T | a state file whose source is `host_records` | `the Read was not served; see the gateway's log` (log `denied`) | 1 | no request confirms a pointer of the host's own |

**Counted.** 111 starts of the example were kept (82 with status 0, 29 with status 1; 33 first starts that ended half way; 50 printed a result, 44 told `content` and 6 told `changed`). The task printed the current revision for its reader, or rightly nothing, in every row but four kinds: (1) a replacement that stands is not taken, 7 of 7 (`OUTSIDE-use-resumed-half-refuses-what-a-fresh-start-takes.md`); (2) a record that stands is called gone, 6 starts in 4 states (`OUTSIDE-use-missing-for-a-record-that-stands.md`); (3) another text told as unchanged, 2 of 2 (`OUTSIDE-use-one-saved-pair-two-texts.md`); (4) not served where the same start a moment later is, 5 of 5 on P behind the way back (`OUTSIDE-use-first-start-behind-a-put-back-copy-is-not-served.md`). In no row did the task print a text from its state file, and in no row did a reader get a record of another reader.

**What the state file held.** 35 state files that the example wrote, of 94 to 130 bytes: `source`, `key`, `revision`, `query`, each of mode 0600. No text of a record but in row q1, where the query was the record's words. No length and no digest of a text in any.

**What a start leaves in the store.** By modification time, 0 files under T's data root changed in one first start and in one second start; a word that stood in the query alone stood in 0 files of the data root and 0 lines of the daemon's log.
