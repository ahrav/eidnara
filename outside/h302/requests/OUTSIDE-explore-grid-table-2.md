OUTSIDE explore: the grid, pair by outcome (part 2 of 2: each loss by its member or row, the README's list, what the runs leave open)

## What I need

Nothing. This is an outside seat's finding for the lead: the second part of the result table of the bet "every pair of releases". Part 1 is `OUTSIDE-explore-grid-table.md`.

## What I have

Names as in part 1: `r1` `contract-release-1`, `r2` `eidnara-2026.12.27`, `r3` `.27.2`, `r4` `.28`, `r5` `.28.2`, `r6` `.28.3`, `r7` `.28.4`, `r8` `.29`, `tip` `a611e993f0d3`. Host x86_64, debug builds, 30 December 2026; two runs a pair at joints G, R, P, L, S and U, which agree in every cell, and one run at P2, S2 and C.

**Each silent loss, with its member or row and its smallest pair.**

| # | the member or the row | where | cells | smallest pair | what the run shows |
| --- | --- | --- | --- | --- | --- |
| 1 | the row of a memory kept for one principal (`"author":"p-1","own":true`) | joint S | 28 | `r7` and `r8`, both orders | `r8` serves it to `p-1` under version 2; `r7` answers the same Find `complete` with no result, and its `erase-record` of the key says "no memory of that workspace or project has that key; nothing was written" (`OUTSIDE-explore-own-memory-on-the-way-back.md`) |
| 2 | `results[].provenance` (`scope`, `author`, `applies_to`) of a Find under version 2 | joint G, host newer than gateway | 8 (`r8`, `tip` on `r4` to `r7`) | `r8` on `r7` | 22 of `r8`'s 49 cases: "a result's provenance is not its memory's scope, author and applicability, which a binding of version 2 is sent"; the gateway binds version 2 and sends no such member. The contract names the fallback ("A result with no `provenance` decodes, and tells the client none of the three") |
| 3 | `capabilities[].retention` of a bound answer under version 2 | joint G, host newer than gateway | 9 (`r7`, `r8`, `tip` on `r4`, `r5`, `r6`) | `r7` on `r6` | 1 of `r7`'s 18 cases: "the retention class of "host_records" is None, not Some(Transient)". The contract's fallback reads an absent class as `durable`, which is not the class that `r7` and later name for `host_records` |
| 4 | the refusal of a statement sent again behind an erase | joint S2, writer `r1` to `r7` | 42 (those writers by the six builds that erase) | `r7` by itself | the writer's first `put`, sent again after the record was erased, prints the first receipt again (`{"object_id":"mem_…","revision":1}`); `r8` and `tip` answer `seeding rejected (invalid: operation_key_reused)`. No erased word came back in any cell |

Rows 2 and 3 are 11 cells together (`r7` on `r4`, `r5`, `r6`; `r8` and `tip` on `r4` to `r7`). Beside them, loud and so not counted as silent: `r4` does not define `end` and refuses it `malformed_request`; `r4` to `r7` refuse `write` and `capture` with `malformed_request` where `r8` answers `denied`; `r1` to `r7` refuse a seeding statement with an `author` ("the statement holds a member its form does not list").

Not silent, but a wrong sentence: in the 54 refused cells of joint P the person's notice names another build, and the model's tool results name "an internal error" and "the daemon is not running" (108 sessions; `OUTSIDE-explore-tools-misstate-another-build.md`). And a sentence without a direction: 20 of those 54 (`OUTSIDE-explore-refusal-knows-no-direction.md`). And the 11 cells of joint G in which the suite fails a later build for a member it does not know (`OUTSIDE-explore-suite-reads-strictly.md`).

**Held against the README's list** (the tip's README, "To go back to an earlier release ... It does not know all that the newer one keeps", with the paragraphs on an update around it and the sections on erasing and on the pinned build). The list names seven things that an earlier release does not know: what was said while `memory.auto_capture` was off, a dropped message over 16 KiB, the reviewer of that release, `history_summarizer.disable`, a project's `memory.auto_capture` and OpenCode's file at a checkout's root, a secret that only the newer release masks, and a session deleted in OpenCode while the daemon could not answer. It also says "where the baselines differ, the earlier build refuses the store that the later one left", and that a memory an earlier release erased needs the command once more.

- Of my four rows, the list holds none. Row 1 (a memory kept for one principal) and row 4 (the receipt behind an erase) are about going back and are left out. Rows 2 and 3 are the contract's, and `docs/portable-contract.md` names their fallbacks.
- Of the list's seven things, my runs reached none: each needs the daemon's own model calls (capture, the reviewer, summaries) or a harness setting, and my daemons ran with a development payload and no harness runtime. The grid neither confirms nor contradicts them.
- The sentence on baselines met no case: the three baselines are byte-equal across all nine builds, so no build refused another's store in 729 starts.
- The README says nothing on which of two builds is the newer when a plugin meets a daemon of another build, and its update steps assume that the daemon is the older part.

**What the bet expected and what came out.** I expected the pairs whose plugin predates the wire word (`r1`, `r2`) to fail without a sentence or to do less at a later daemon. They did neither in what I ran: all 16 such cells work in both harnesses, and the longer tool walk agrees in all of them. I expected a newer case set to read failed where the build serves less: it does, 18 cells for the version and 11 for a member. I expected a way back that the README's list leaves out: rows 1 and 4. I did not expect the largest result, that the suite's own provider fails every later build of a version that gained a member.

**What a pass here leaves unestablished.**

- Two runs a cell at joints G, R, P, L, S and U, equal in every cell by their one-line summaries, and one run at P2, S2 and C and for the switch and the plants; the equal pairs are the control. A cell that works was shown to work for the steps named and no others.
- Debug builds started with `--payload-dir` and the two test variables; no installed packages, no payload manifest, no embedding model (search fell back to the legacy scan in every session: "the fused search route is unavailable (no_manifest)"), no harness runtime. So no capture, no summary, no review and no `<project-memory>` line of a user's statement was made in any cell, and the capture queue stayed empty.
- The daemon was always named by `host.connection_file`. The managed start, where a plugin starts or replaces the daemon of its own install, and the README's update steps with real packages were not run (the release checks under `packages/e2e-tests/release-checks` do that for chosen pairs).
- OpenCode ran as `opencode serve`; Pi in RPC mode; the TUI of neither was read.
- Stores crossed builds with kernel memories written by the seeding mode (joints S, S2) and with one tool-written rule a step (joint U). What a long session leaves in the context store (summaries, notes, to-do state, the capture queue) crossed no pair.
- The pinned build of release 1 was not unpacked; `r1` is the tag's source built in debug.
- Joint G ran `BuildProvider` at the interface, not `ThroughClient` or `ThroughProgram`.

**Ideas left, one line each** (none started beyond what the findings say):

- The capture, summary and review paths across the grid: the fixture daemon (`direct_host_fixture`) of B with the plugin of A would make the daemon's own model calls; the fixture's control commands are test-only and may themselves be of two ages, which is why I left it.
- The managed start across the grid, from real tarballs of each tag: which daemon runs after two harnesses of two installs open on one data root, by `host-lifecycle.json` after each open.
- A long session's context store across an update and the way back (joint U with a fold and notes, in Pi and OpenCode).
- The word of the wire as a digest of the wire's shape (the tables of names and literals) and not of 638 KB of prose: 532 of 3,619 commits moved the word since `contract-release-1`, and the session I ran is served by all nine daemons to all nine plugins once the check is off.
