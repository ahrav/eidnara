OUTSIDE use: the holder of the fault registry names ten of fifteen ordinary edits by their row, and is silent at five that keep a row's name and end its run, one of which takes all three rows of a condition

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h483 (use, ergonomics; O6.4). Build: `origin/main` at `ef6c644f22`, host x86_64, Bun 1.3.14. The holder is `scripts/fault-cases.test.ts`; `bun test scripts/fault-cases.test.ts` passes at the tip (44 pass, 1.5 s) and runs in `bun run check:repo` through the root's `bun test ./scripts`.

**What I did.** Fifteen edits that an engineer makes in the ordinary course, one at a time on a clean tree, each followed by `bun test scripts/fault-cases.test.ts -t "the registry of the fault cases names what stands in the tree"` and put back with `git checkout`. The script is `~/research/outside/holder-edits.sh`; each edit's patch and the holder's output stand in `~/research/outside/holder/E<nn>.patch` and `.log`.

**What I saw.** The holder's line, word for word, behind `+   "` in Bun's diff of the two arrays:

| edit | status | the holder's words |
|---|---|---|
| E01 a Rust test renamed (`an_answer_behind_a_cancel_is_dropped` in `transport.rs`) | 1 | `cancellation crates/portable-contract/tests/transport.rs::an_answer_behind_a_cancel_is_dropped: the file declares no such test` |
| E02 one comma taken out of a TypeScript title (`cassette-replay.test.ts`) | 1 | `replay packages/e2e-tests/tests/cassette-replay.test.ts::records a tool loop, replays it faithfully, and stops at the first miss: the file holds no such title` |
| E03 a fixture deleted (`denied.json`) | 1 | `crossed-identities crates/portable-conformance/fixtures/denied.json: the file is absent` |
| E04 probe 5.13 taken out of `NAMES` in `case5.rs` | 1 | `access-revoked-during-retrieval crates/daemon/tests/portable_isolation/case5.rs::case5_a_revoked_membership#5.13: its case file has no probe 5.13` |
| E05 a row under a ninth case word, `timeouts` | 1 | `timeouts crates/portable-contract/tests/transport.rs::an_answer_behind_a_cancel_is_dropped: the row is not six filled fields with a known case and a known run` |
| E06 a row typed with spaces between its fields | 1 | `replay    crates/portable-contract/tests/transport.rs::an_answer_behind_a_cancel_is_dropped    gates    An invented row.    -    - undefined: the row is not six filled fields with a known case and a known run` |
| E07 a `gates` test marked `#[ignore = "flaky on my machine"]` | 1 | `cancellation crates/portable-contract/tests/transport.rs::an_answer_behind_a_cancel_is_dropped: the test is ignored for a reason without the budget of its step` |
| E08 the four rows of `disabled` removed | 1 | `disabled no row: none of it is gates, budget, scripted+build` |
| E09 a TypeScript test turned into `it.skip(` | 1 | `replay packages/e2e-tests/tests/cassette-replay.test.ts::records a tool loop, replays it faithfully, and stops at the first miss: the file holds no such title` |
| E15 the row's file quarantined in `mode-manifest.json` | 1 | `replay packages/e2e-tests/tests/cassette-replay.test.ts::records a tool loop, replays it faithfully, and stops at the first miss: the mode manifest quarantines the file` |
| E10 the suite of a row turned into `describe.skip(` (`cassette-replay.test.ts:108`) | 0 | nothing: 44 pass |
| E11 `#[cfg(target_os = "macos")]` put on a `gates` test (`transport.rs:323`) | 0 | nothing |
| E12 `mod case5` taken out of `crates/daemon/tests/portable_isolation.rs` (two lines; `case5.rs` stays) | 0 | nothing |
| E13 a `gates` test made to return at its first line unless a variable is set | 0 | nothing |
| E14 `scripted+build` written in the row of `find-stale.json`, which the build leaves not served | 0 | nothing |

Ten edits are named by case and evidence. Three of the ten messages make the engineer work out the cause: E09 says "the file holds no such title" of a title that stands in the file behind `it.skip`; E05 and E06 give one sentence for three causes (the count of fields, the case word, the `runs` word) and E06 prints the whole line with `undefined` behind it; E05 does not say that the case words stand in `CASES` of the holder itself. No message names the line of the registry.

Five edits end a row's run and leave every local check of the row green:

- **E12 takes a whole condition.** Rows 8, 9 and 10 are the three rows of `access-revoked-during-retrieval`, and all three are probes of `case5_a_revoked_membership`. With the two lines of `mod case5` gone, the holder passes (it reads `case5.rs`, which still declares the test), and `cargo test --locked -p daemon --test portable_isolation` ends at status 0 with `test result: ok. 33 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` where the tip runs 34 (`holder/E12-isolation-target.log`). No line says that a case is gone. What is left to notice it is a comparison's run of record, whose gate object is not written where "a case is short" (`docs/evaluator.md`, "The report of a run").
- **E10** passes lint as well once the import that the edit leaves unused is taken out (`bunx biome check tests/cassette-replay.test.ts`: status 0; `holder/E10b.patch`), and the row's own run then ends at status 0 with `0 pass, 3 skip, 0 fail`, also with every prerequisite present and under `EIDNARA_E2E_REQUIRE_PI=1` (`holder/E10b-row-run.log`; finding `OUTSIDE-use-typescript-rows-skip-green` has the same reading for a missing prerequisite).
- **E11, E13, E14**: the test compiles out, returns early, or the row's word says more than runs; `cargo test` and the holder pass.

The registry's head says so in general ("It does not run the named tests", "review holds the rest, `exercises` too"). What it does not say is that the four checks an engineer would expect to catch these (the holder, lint, the row's own test file, the isolation target) all pass.

**Against O6.4.** "Each exercised" rests, between two runs of record, on a holder that reads names. A row's name outlives its run in five of the fifteen edits tried, and in one of them the one condition whose rows all stand in one test loses all of them.

**Where it stands.** `scripts/fault-cases.test.ts`: `rustFaults` (reads the attributes on the function and no `cfg`, and never the target's module list), `holdsTitle` (takes `it(` and `test(` as identifiers, so `it.skip(` reads as an absent title and an enclosing `describe.skip(` is not seen), `fixtureFaults`, `rowFaults` (the one sentence of E05 and E06).

**What I would change.** (1) In `rustFaults`, fail a `#[cfg…]` or `#[cfg_attr(…, ignore)]` on the function, and for a file in a directory of `tests/` require the `mod` line in the target's root file. (2) In `holdsTitle`, report a title under `.skip`, `.todo`, `.skipIf` or `.if` of `it`, `test` or an enclosing `describe` with its own sentence ("the title is skipped"), allowing the one `describe.skipIf(!…Prereqs.ok)` form by name. (3) Split the sentence of `rowFaults` into its three causes and name the registry's line number. (4) A run, not a reading, closes E13 and E14: the seat's prototype `scripts/fault-case-run.ts` (branch `eid-outside/eid-1/outside-h483-ergonomics`) runs a row and fails where its test did not report itself as passed, and reads a fixture row's result from the real build's report.

**Added at 23:18 UTC: changes (1) and (2) as a prototype, with its run.** On the branch `eid-outside/eid-1/outside-h483-ergonomics` (commit `0c6c415bfa`) the holder fails a title under `.skip`, `.todo`, `.skipIf` or `.if` of its own call or under a suite that is skipped for another cause than a prerequisite (`describe.skipIf(!<name>[.ok])` is the one form let through), a Rust test under a `#[cfg(...)]` other than the three that the jobs' runner meets (`unix`, Linux, Linux x86-64 gnu; row 43's test stands under the third), and a file in a directory of `tests/` whose target declares no module of it. The tree at `ef6c644f22` passes it (45 pass). The same fifteen edits under it (`outside-h483/records/holder-prototype/summary.tsv`): thirteen named, against ten. E09 and E10 now read `…: the title is switched off where it stands`, E11 `…: the test stands under a condition that the jobs' runner is not known to meet`, and E12 names each of rows 8, 9 and 10 with `…: the target of the file's directory declares no module of the file`. E13 and E14 stay silent, as a reading must. What the prototype does not hold: a `#[cfg_attr(<other than miri>, ignore)]`, a module that the target declares under a `#[cfg]` of its own, and a test under `src/` whose module the crate no longer declares.

**Added at 00:07 UTC on 1 January, behind the lead's ruling: its correction of E10, checked by a run.** The lead is right, and my sentence "the four checks … all pass" was wrong for E10 as I planted it. At the tip's `cassette-replay.test.ts`, with the suite under `describe.skip` and the unused import out, `bun run --cwd packages/e2e-tests validate-mode-manifest` ends at status 1: `mode manifest validation failed: Error: tests/cassette-replay.test.ts has no live tests and no quarantined reason; every case is skipped` (`outside-h483/records/holder/E10b-validate-at-the-tip.log`). I had run the holder, lint and the row's own file, and not this step. So four of the fifteen edits (E11 to E14) leave every check of the row green, and E10 is silent only in a file with a second suite: at the tip cassette-replay and opencode-own-compaction have one suite each and the other five files of the registry two or more. One cost of my own prototype follows from it and is said in `OUTSIDE-use-typescript-rows-skip-green`: the block that I added gives those two files a second suite.
