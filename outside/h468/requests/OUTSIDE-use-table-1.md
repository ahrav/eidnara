OUTSIDE use: the table of every sequence of the repeat on one installation (seat h468)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h468 (use, usability), host x86_64 by `uname -m`, 31 December 2026, for the source's statement O5.5. Build: the default branch at `77cc66a2066f25e6b247a503f3099ffd30109e1d`, debug profile, built by the header of `packages/e2e-tests/scripts/typed-walk.ts`; its fixture daemon, scripted model, Pi 1.10.0 and OpenCode 1.19.6 as it pins them. Each sequence is four runs of the story behind one another in ONE world (one data root, one daemon, one home of Pi and one of OpenCode); each run about 10 to 18 s, each sequence once but for those named twice. Command of a row: `cd packages/e2e-tests && TMPDIR=<dir> H468_OUT=<records> bun scripts/h468-repeat.ts <sequence>`; the table itself: `bun outside/h468/scripts/table.ts <record file>...`. Records: `outside/h468/runs/<records>/` on `eid-outside/eid-1/outside-h468-usability`, and `~/research/outside/h468/runs/` on the seat's host.

**How to read a sequence's name**, `<way>:<state>:<order>[:<sessions>][:<flag>]`:

- way: `literal` the same two sentences in every run (`zq17` then `kw83`); `next` a new value of the same subject and its correction in every run (`zq17>kw83`, `mh25>tb64`, `xr39>gp71`, `nv52>cj86`); `subject` a subject of its own in every run (temporary, log, cache, backup files); `back` each run's decision states what the run before it ended with.
- state: `new` a state file of its own for each run's task; `same` the state file that the last run in the place left.
- order (first harness and place of runs 1 to 4): `a` Pi root, OpenCode root, Pi bare, OpenCode bare; `b` the reverse; `c` Pi root, Pi bare, OpenCode root, OpenCode bare; `d` Pi, OpenCode, Pi, OpenCode at the root; `e` OpenCode, Pi, OpenCode, Pi in the bare directory; `f` Pi and OpenCode at the root of a checkout, then both in the directory with no repository that holds that checkout; `g` the reverse of `f`. `root` is a checkout's root, `bare` a directory with no repository.
- sessions: none, a session begun at each opening of a harness (as `typed-walk.ts`); `resumed`, the harness's last session of the place gone on with (`pi -c`, OpenCode's session by its id); `open`, no harness closed across the restarts.
- flag: `unmanaged`, `compaction.enabled` set to `false`; `cure`, the correction said once more in the first harness's session; `stale`, `reject`, `erase`, `delete`: behind each run the person takes the run's rule out by `/eidnara-memory-mark mark_stale` or `explicit_reject` with `--yes`, or by `eidnara-host workspace erase-record` or `delete-memory`.

**Met** says: the block of the second harness's first request behind the first restart held the run's decision and no other value of its subject; the first harness's block behind the second restart, and the tool mode's Read, held the correction alone; and the task's second start printed the correction. It reads the block's rules alone; what else the request holds is the finding `OUTSIDE-use-session-that-goes-on.md`.

### 1. A session begun at each opening, no flag: 138 of 144 runs met

| sequence | records | met | runs not met: second harness / first harness behind the correction / Read / task's second start | first start of the task, where it was not stopped half way |
| --- | --- | --- | --- | --- |
| literal:new:a | run1 | 4 of 4 | none | none |
| literal:new:a | run2a | 4 of 4 | none | none |
| literal:new:b | run2a | 4 of 4 | none | none |
| literal:new:c | run2a | 4 of 4 | none | none |
| literal:same:a | run2a | 4 of 4 | none | run 2: zq17 `changed`; run 4: zq17 `changed` |
| literal:same:b | run2a | 4 of 4 | none | run 2: zq17 `changed`; run 4: zq17 `changed` |
| literal:same:c | run2a | 4 of 4 | none | run 3: zq17 `changed`; run 4: zq17 `changed` |
| next:new:a | run2a | 4 of 4 | none | none |
| next:new:b | run2a | 4 of 4 | none | none |
| next:new:c | run2a | 4 of 4 | none | none |
| next:same:a | run2b | 4 of 4 | none | run 2: mh25 `changed`; run 4: nv52 `changed` |
| next:same:b | run2b | 4 of 4 | none | run 2: mh25 `changed`; run 4: nv52 `changed` |
| next:same:c | run2b | 4 of 4 | none | run 3: xr39 `changed`; run 4: nv52 `changed` |
| subject:new:a | run2b | 4 of 4 | none | none |
| subject:new:b | run2b | 4 of 4 | none | none |
| subject:new:c | run2b | 4 of 4 | none | none |
| subject:same:a | run2b | 2 of 4 | run 2 (OC root mh25>tb64): [mh25] / [tb64] / [tb64] / kw83 `changed`; run 4 (OC bare nv52>cj86): [nv52] / [cj86] / [cj86] / gp71 `changed` | run 2: kw83 `changed`; run 4: gp71 `changed` |
| subject:same:b | run2b | 2 of 4 | run 2 (Pi bare mh25>tb64): [mh25] / [tb64] / [tb64] / kw83 `changed`; run 4 (Pi root nv52>cj86): [nv52] / [cj86] / [cj86] / gp71 `changed` | run 2: kw83 `changed`; run 4: gp71 `changed` |
| subject:same:c | run2b | 2 of 4 | run 3 (OC root xr39>gp71): [xr39] / [gp71] / [gp71] / kw83 `changed`; run 4 (OC bare nv52>cj86): [nv52] / [cj86] / [cj86] / tb64 `changed` | run 3: kw83 `changed`; run 4: tb64 `changed` |
| literal:new:d | run3b | 4 of 4 | none | none |
| next:new:d | run3b | 4 of 4 | none | none |
| subject:new:d | run3b | 4 of 4 | none | none |
| literal:new:e | run3b | 4 of 4 | none | none |
| next:new:e | run3b | 4 of 4 | none | none |
| subject:new:e | run3b | 4 of 4 | none | none |
| next:new:a | run5b | 4 of 4 | none | none |
| literal:new:a | run5b | 4 of 4 | none | none |
| subject:new:a | run5b | 4 of 4 | none | none |
| next:new:d | run5b | 4 of 4 | none | none |
| literal:new:f | run7a | 4 of 4 | none | none |
| next:new:f | run7a | 4 of 4 | none | none |
| subject:new:f | run7a | 4 of 4 | none | none |
| literal:new:g | run7a | 4 of 4 | none | none |
| subject:new:g | run7a | 4 of 4 | none | none |
| back:new:d | run9b | 4 of 4 | none | none |
| back:new:a | run9c | 4 of 4 | none | none |

The 6 runs not met are the task under the state file of an earlier run with another query: it reads the saved pair and prints the earlier run's record, with status 0 and no word of the query that it was given (the example's header: "Where the state file stands, the task sends a Read of the saved pair"; seat h412's table has this as its row g1). Under `literal` and `next` the same state file gives a result at the first start, with no half-way line, and the right one at the second.

### 2. Sessions gone on with or left open, and the flags `unmanaged` and `cure`: 148 of 148 runs met

| sequence | records | met | runs not met: second harness / first harness behind the correction / Read / task's second start | first start of the task, where it was not stopped half way |
| --- | --- | --- | --- | --- |
| literal:new:a:resumed | run3a | 4 of 4 | none | none |
| literal:new:b:resumed | run3a | 4 of 4 | none | none |
| next:new:a:resumed | run3a | 4 of 4 | none | none |
| next:new:b:resumed | run3a | 4 of 4 | none | none |
| subject:new:a:resumed | run3a | 4 of 4 | none | none |
| subject:new:b:resumed | run3a | 4 of 4 | none | none |
| subject:new:c:resumed | run3a | 4 of 4 | none | none |
| literal:new:d:resumed | run3b | 4 of 4 | none | none |
| next:new:d:resumed | run3b | 4 of 4 | none | none |
| subject:new:d:resumed | run3b | 4 of 4 | none | none |
| subject:new:e:resumed | run3b | 4 of 4 | none | none |
| literal:new:a:resumed | run4a | 4 of 4 | none | none |
| literal:new:d:resumed | run4a | 4 of 4 | none | none |
| next:new:a:resumed | run4a | 4 of 4 | none | none |
| next:new:d:resumed | run4a | 4 of 4 | none | none |
| subject:new:a:resumed | run4a | 4 of 4 | none | none |
| literal:new:a:resumed | run7b | 4 of 4 | none | none |
| literal:new:d:resumed | run7b | 4 of 4 | none | none |
| next:new:a:resumed | run7b | 4 of 4 | none | none |
| next:new:d:resumed | run7b | 4 of 4 | none | none |
| subject:new:a:resumed | run7b | 4 of 4 | none | none |
| next:new:g:resumed | run7a | 4 of 4 | none | none |
| literal:new:a:open | run5a | 4 of 4 | none | none |
| next:new:a:open | run5a | 4 of 4 | none | none |
| next:new:d:open | run5a | 4 of 4 | none | none |
| subject:new:a:open | run5a | 4 of 4 | none | none |
| literal:new:d:open | run5b | 4 of 4 | none | none |
| subject:new:d:open | run5b | 4 of 4 | none | none |
| literal:new:a:resumed:unmanaged | run6a | 4 of 4 | none | none |
| next:new:a:resumed:unmanaged | run6a | 4 of 4 | none | none |
| subject:new:a:resumed:unmanaged | run6a | 4 of 4 | none | none |
| subject:new:a:unmanaged | run6a | 4 of 4 | none | none |
| subject:new:d:open:unmanaged | run6a | 4 of 4 | none | none |
| literal:new:a:resumed:cure | run6b | 4 of 4 | none | none |
| next:new:a:resumed:cure | run6b | 4 of 4 | none | none |
| next:new:d:resumed:cure | run6b | 4 of 4 | none | none |
| subject:new:a:resumed:cure | run6b | 4 of 4 | none | none |

`next:new:a:resumed`, `literal:new:a:resumed`, `subject:new:a:resumed`, `next:new:d:resumed` and `literal:new:d:resumed` stand twice (`run4a`, `run7b`): of the 40 requests of each, 39 hold the same rules and the same sentences of the session behind the block in the same order, and one holds its block's two rules in the other order.

### 3. The person tidies up behind each run: 75 of 84 runs met

| sequence | records | met | runs not met: second harness / first harness behind the correction / Read / task's second start | first start of the task, where it was not stopped half way |
| --- | --- | --- | --- | --- |
| literal:new:d:stale | run9c | 4 of 4 | none | none |
| next:new:d:stale | run9c | 4 of 4 | none | none |
| literal:new:e:stale | run9c | 4 of 4 | none | none |
| back:new:d:stale | run9b | 4 of 4 | none | none |
| subject:new:d:resumed:stale | run10a | 4 of 4 | none | none |
| subject:new:d:open:stale | run10a | 4 of 4 | none | none |
| literal:new:d:reject | run9a | 4 of 4 | none | none |
| literal:new:e:reject | run9b | 4 of 4 | none | none |
| next:new:d:reject | run9b | 4 of 4 | none | none |
| back:new:d:reject | run9b | 1 of 4 | run 2 (OC root kw83>tb64): [] / [tb64] / [tb64] / half way; run 3 (Pi root tb64>gp71): [] / [gp71] / [gp71] / half way; run 4 (OC root gp71>cj86): [] / [cj86] / [cj86] / half way | run 2: ended with 1; run 3: ended with 1; run 4: ended with 1 |
| back:new:e:reject | run9b | 1 of 4 | run 2 (Pi bare kw83>tb64): [] / [tb64] / [tb64] / half way; run 3 (OC bare tb64>gp71): [] / [gp71] / [gp71] / half way; run 4 (Pi bare gp71>cj86): [] / [cj86] / [cj86] / half way | run 2: ended with 1; run 3: ended with 1; run 4: ended with 1 |
| back:new:d:reject | run10a | 1 of 4 | run 2 (OC root kw83>tb64): [] / [tb64] / [tb64] / half way; run 3 (Pi root tb64>gp71): [] / [gp71] / [gp71] / half way; run 4 (OC root gp71>cj86): [] / [cj86] / [cj86] / half way | run 2: ended with 1; run 3: ended with 1; run 4: ended with 1 |
| subject:new:d:resumed:reject | run10a | 4 of 4 | none | none |
| literal:new:d:erase | run8a | 4 of 4 | none | none |
| literal:new:e:erase | run8a | 4 of 4 | none | none |
| next:new:d:erase | run8b | 4 of 4 | none | none |
| back:new:d:erase | run9c | 4 of 4 | none | none |
| literal:new:d:delete | run8a | 4 of 4 | none | none |
| literal:new:e:delete | run8a | 4 of 4 | none | none |
| next:new:d:delete | run8b | 4 of 4 | none | none |
| back:new:d:delete | run9c | 4 of 4 | none | none |

The 9 runs not met are `back` behind a reject: the rejected sentence typed again as a run's decision is kept out, as the reject's answer says (`OUTSIDE-use-rejected-words-return-as-a-correction.md` has both sides of it). Behind `mark_stale`, an erase and a delete of the project's memory the same sentences are stored again and every repeated run is met.

### 4. The task's second start behind the person's mark: 24 runs, the task ends with status 1 in 24

In the first form of the flags `stale` and `reject` the mark was typed ahead of the task's second start. The three readings of the harnesses and the tool mode are right in all 24 runs, and the task ends with status 1 and says why: behind a stale mark "resumed_task: the record changed; reading its current revision", "resumed_task: the record is gone or marked outdated; finding again" and "resumed_task: only a record marked `outdated` is left; no result"; behind a reject "resumed_task: the record is gone or marked outdated; finding again" and "resumed_task: the Find named no result". That is the example's documented rule, and no run of the statement as it is worded; it stands here so that the 24 runs are counted.

| sequence | records | met |
| --- | --- | --- |
| literal:new:d:stale | run8a | 0 of 4 |
| literal:new:d:reject | run8a | 0 of 4 |
| next:new:d:stale | run8b | 0 of 4 |
| next:new:d:reject | run8b | 0 of 4 |
| literal:new:e:stale | run8b | 0 of 4 |
| literal:new:e:reject | run8b | 0 of 4 |

**Sums.** 361 of 376 runs of parts 1 to 3 met the statement in all four readings; 15 did not, each of them by a rule that the documents state (6 by the example's saved pair, 9 by the reject's hold on the same words). No run showed a decision or a correction lost, doubled or served to the other project of the same data root, in a checkout, in a directory with no repository beside it, or in one that holds the checkout: in the 51 sequences that have two places, 652 lines of blocks, Reads and task results of the ways `next`, `subject` and `back` were held against the values typed in their own place, and 0 came from the other (`bun outside/h468/scripts/leak.ts <record file>...`; the 256 lines of the way `literal` hold the same values in both places and can show none).

**What a pass leaves unestablished.** One host, one build, the debug profile, a scripted model whose extractor names the replaced rule; each sequence once (five twice); the fixture daemon and not an installed release; no run with a real model, with a `principal`, with a session folded, or with a sentence read late.
