OUTSIDE use: row 21 of the fault registry still reads as an open gap whose closer, #2285, was closed as completed on 30 December; the holder cannot see a closer's state

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h483 (use, ergonomics; O6.4). Build: `origin/main` at `ef6c644f22`, read at 22:48 UTC on 31 December.

**What I did.** For each of the four rows of `crates/eval-core/fault-cases.tsv` that name a gap (rows 7, 21, 42, 45) I asked GitHub for the closer's state: `gh issue view <n> --repo ahrav/eidnara --json number,state,closedAt,stateReason`.

**What I saw.**

| row | case | closer | state |
|---|---|---|---|
| 7 | crossed-identities | #2150 | OPEN |
| 21 | crashes | #2285 | CLOSED, `COMPLETED`, `2026-12-30T07:47:23Z` |
| 42 | adapters-and-old-stores | #2381 | OPEN |
| 45 | adapters-and-old-stores | #2381 | OPEN |

Row 21 at the tip, its last three fields word for word:

```
A `session.delete` is stopped between the Kernel's step and the Memory Store's by a returned error, and is sent again.	The stop is a returned error, behind which the hand-overs still run: no test ends a delete between its commit and its hand-overs, and the file that such a stop leaves stands behind the retry.	#2285
```

The change of #2285 is on the default branch (`e7ca97ae6b`, "Ask the collector again for the files that a session's delete left", 29 December; `8f070b99f7`, 30 December). It added, in the same file as the row's test, `crates/daemon/src/source_capture_tests.rs:7011`, the test `a_pass_takes_the_files_that_a_stopped_delete_left`, whose comment reads "A delete whose process ended behind the Kernel's step: the delete sent again answers `ok` and leaves the files, since it names no artifact of evidence that has ended, and one pass takes them", over the helper `end_session_with_no_hand_over` ("What a stop of the daemon behind the Kernel's step of a `session.delete` leaves … its pages are committed, and the list of the artifacts that they named is gone with the process"). `cargo test --locked -p daemon --lib a_pass_takes_the_files_that_a_stopped_delete_left`: status 0, `1 passed`, 0.5 s.

So for about 39 hours the registry has named as open, with a closer, a gap whose closer is closed and whose test stands 5,000 lines below the row's own in the same file (lines 1963 and 7011). The registry's file changed in 16 commits of the default branch's history since the closing (`git log origin/main --since=2026-12-30T07:47:23Z -- crates/eval-core/fault-cases.tsv`), and the gap's words changed in none: `git log -S'no test ends a delete between its commit and its hand-overs'` names the one commit that wrote them, `803721a583` of 29 December. `bun test scripts/fault-cases.test.ts` passes (44 pass). Each comparison's report prints the row with its gap (finding `OUTSIDE-use-report-fault-cases`).

**Why nothing noticed.** The registry's head says how a closed gap leaves: "The change that closes a gap edits the row; the holder sees a missed edit where the row names a probe." Row 21 names no probe, and the holder checks a closer's form alone (`CLOSER` in `scripts/fault-cases.test.ts`: units, tickets, `#<n>`, or `#2027 T…`); it reads no issue's state, as a test without the network cannot. The three open rows without a probe (7, 42, 45) stand on the same footing: their edit rests on the closing change's author and its review.

**Against O6.4.** The registry is the record of what is and is not exercised for `crashes`. Its one open gap of that case is, by the tree, closed or at least changed: whether the new test closes it whole (the stop it builds is the state that a stop leaves, not a process ended inside a delete) is the lead's to rule. Either way the row's words no longer describe the tree.

**What I would change.** (1) Now: edit row 21, as a row for `a_pass_takes_the_files_that_a_stopped_delete_left` with gap `-`, or keep the gap in the words that still hold and give it an open closer. (2) For the next one: a step outside the tests that has the network, in the landing's own checks or the campaign's driver, which reads each `#<n>` of the sixth field and fails a closed one (`gh issue view <n> --json state`); or, without the network, a rule that a row with a gap and no probe names the test that will close it, so that the holder fails once that test stands in the tree.

**Added at 23:32 UTC: change (2) as a prototype, with its run.** On the branch `eid-outside/eid-1/outside-h483-ergonomics`, `scripts/fault-case-closers.ts` (with a test of its reading of the sixth field) asks `gh issue view <n> --json state,closedAt` for each issue that a row with a gap names, and ends at 1 where one is not open. Its run at the tip, word for word, exit status 1:

```
#2150 OPEN: the closer of row 7
#2285 CLOSED since 2026-12-30T07:47:23Z: the closer of row 21
#2381 OPEN: the closer of row 42, 45
3 closers of open gaps, 1 of them not open
```

It needs the network and a login of `gh`, so it is a step for a landing or for the driver, and no test of `bun test ./scripts`. A closer of units or tickets (`U8,T3`) is outside it: the holder holds those to their probes' findings.
