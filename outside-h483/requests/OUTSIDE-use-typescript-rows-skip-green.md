OUTSIDE use: a registry row of a TypeScript test, run by its file and its title where a prerequisite is missing, ends at status 0 with nothing run and, in four of seven files, no word of why

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h483 (use, ergonomics; O6.4). Build: `origin/main` at `ef6c644f22`, host x86_64, Bun 1.3.14, Node 24.24.0 first on PATH, OpenCode 1.19.6 on PATH.

**What I did.** The fault registry (`crates/eval-core/fault-cases.tsv`) names 11 of its 45 rows as `<file>::<title>` of a TypeScript test under `packages/e2e-tests/tests/`, in seven files. No document gives a command for one row; the one documented command, `bun run test:rust`, takes a part of 37 or 38 files (`scripts/run-test-selection.ts --help`: `--mode rust [--part payload|fixture|fixture-1|fixture-2]`). So I ran each row as its words give it, in `packages/e2e-tests`: `bun test tests/<file>.test.ts -t "<title>"`. The checkout stood as a first build leaves it: `bun install --frozen-lockfile`, both plugins built, `cargo build --workspace --all-features --locked --example direct_host_fixture` done, and the shared-memory addon not yet built (`packages/shm-native/shm_native.node` absent; `bun run --cwd packages/shm-native build:native` makes it).

**What I saw.** All 11 rows ended at status 0 in 0.3 to 1.3 s with `0 pass`, every test of the file skipped, `0 fail`. Rows 15, 19, 20 (daemon-restart-pi): `0 pass, 5 skip`. Rows 16, 28, 39 (compare-scripted): `0 pass, 24 skip`. Row 30 (cassette-replay): `0 pass, 3 skip`. Row 38 (opencode-own-compaction): `0 pass, 13 skip`. Row 40 (pi-smoke): `0 pass, 2 skip`. Row 41 (rust-smoke): `0 pass, 1 skip`. Row 45 (standing-rules-older-store): `0 pass, 4 skip`. Row 15 word for word:

```
bun test v1.3.14 (0d9b296a)

tests/daemon-restart-pi.test.ts:
(skip) a Pi session whose daemon ends and comes back > queues each typed statement once, the one typed while no daemon ran among them
(skip) a Pi session whose daemon ends and comes back > queues the statements in the order the user typed them
(skip) a Pi session whose daemon ends and comes back > gives the next session the last statement where the daemon ran throughout
(skip) a Pi session whose daemon ends and comes back > gives the next session the last statement where the daemon was away for the second
(skip) Pi daemon-restart prerequisites > are present when EIDNARA_E2E_REQUIRE_PI=1

 0 pass
 5 skip
 0 fail
Ran 5 tests across 1 file. [301.00ms]
```

No line of the 11 outputs names the missing addon. The reason exists: a whole run of `rust-smoke` or `pi-smoke` (no `-t`) prints `[rust-e2e] SKIPPED: shared-memory channel unavailable on this runtime: addon_unavailable` from a test named "skip visibility", which the `-t` of a row filters out. A whole run of the other files, same state, each at status 0:

| file | whole run | a line that says why |
|---|---|---|
| daemon-restart-pi | 0 pass, 5 skip | none |
| compare-scripted | 0 pass, 28 skip | none |
| cassette-replay | 0 pass, 5 skip | none |
| opencode-own-compaction | 0 pass, 13 skip | none |
| pi-smoke | 1 pass, 4 skip | `[pi-e2e] SKIPPED: shared-memory channel unavailable on this runtime: addon_unavailable` |
| rust-smoke | 1 pass, 3 skip | `[rust-e2e] SKIPPED: shared-memory channel unavailable on this runtime: addon_unavailable` |
| standing-rules-older-store | 0 pass, 6 skip | `[standing-rules-older-store] NOT READ: EIDNARA_E2E_RELEASE_FIXTURE and EIDNARA_E2E_RELEASE_PI_PLUGIN name no built release` |

**The switch that turns a skip into a failure holds in three of the seven files.** With `EIDNARA_E2E_REQUIRE_PI=1` in the same state, whole files: daemon-restart-pi status 1 (`Expected: "present"`, `Received: "shared-memory channel unavailable on this runtime: addon_unavailable"`), compare-scripted status 1, pi-smoke status 1; cassette-replay status 0 (`0 pass, 5 skip`), opencode-own-compaction status 0 (`0 pass, 13 skip`), rust-smoke status 0 (`1 pass, 3 skip`), standing-rules-older-store status 0 (it has its own switch, `EIDNARA_E2E_REQUIRE_RELEASE=1`). So the row of `replay` in cassette-replay, the row of `disabled` in opencode-own-compaction and the row of `adapters-and-old-stores` in rust-smoke have no switch under which their own file fails for a missing prerequisite.

**What holds in the job.** `scripts/run-test-selection.ts` (`runEach`) counts a file by its exit status alone, so a file that skipped whole is a passed file. The job `native-addon` sets `EIDNARA_E2E_REQUIRE_PI: "1"` (`.github/workflows/ci.yml` line 1400) and runs the parts on three runners. `selectedTestFiles` puts pi-smoke and standing-rules-older-store into `fixture-1` and the other five into `fixture-2`, beside compare-scripted and daemon-restart-pi. A runner without the prerequisites therefore turns red through a neighbour file of the part, and through no line of the row's own file. An engineer's run of a row has no such neighbour.

**Against O6.4.** Of the six rows of `stale-updates`, two are TypeScript rows and four are fixtures (finding `OUTSIDE-use-fixture-rows`); of the four rows of `disabled`, two are TypeScript rows. A person who runs a TypeScript row on a checkout that lacks one prerequisite reads status 0 and a count of skips, and the registry's `gates` beside the row; nothing was exercised.

**Where it stands.** `packages/e2e-tests/tests/cassette-replay.test.ts:108` and `opencode-own-compaction.test.ts:147` (`describe.skipIf(!rustPrereqs.ok)` and no second block); `rust-smoke.test.ts:6` and `:51` (a visibility test and no required one); `daemon-restart-pi.test.ts:288,337`, `compare-scripted.test.ts:425,1438` and `pi-smoke.test.ts:32,97,106` (the pattern that fails under the switch); `packages/e2e-tests/scripts/run-test-selection.ts` (`runEach`); the registry's head, which says of its holder "It does not run the named tests" and gives no command.

**What I would change.** (1) Give cassette-replay, opencode-own-compaction and rust-smoke the block that daemon-restart-pi has (`describe.skipIf(prereqs.ok || !PI_REQUIRED)` with one test that expects the reason to read "present"), so that one switch fails every file the registry names. (2) Print the reason once at the load of each such file where its suite is skipped, outside any test, so that a `-t` cannot filter it away. (3) Say in the registry's head how a TypeScript row is run and that a skip is no run. The records: `~/research/outside/rows-noprereq/` (each row's output, `whole/`, `require/`), kept on the seat's branch under `outside-h483/`.

**Added at 23:18 UTC: change (1) as a prototype, with its run.** On the branch `eid-outside/eid-1/outside-h483-ergonomics` (commit `1650a5bd85`) cassette-replay, opencode-own-compaction and rust-smoke carry the block of daemon-restart-pi, and `packages/e2e-tests/README.md` one sentence for it. Without the addon and under `EIDNARA_E2E_REQUIRE_PI=1`, whole files: cassette-replay status 1 (`0 pass, 5 skip, 1 fail`), opencode-own-compaction status 1 (`0 pass, 13 skip, 1 fail`), rust-smoke status 1 (`1 pass, 3 skip, 1 fail`), each with `Received: "shared-memory channel unavailable on this runtime: addon_unavailable"`; without the switch each ends at status 0 as before; with the addon and under the switch each passes (`1 pass`, `3 pass`, `13 pass`). The records: `outside-h483/records/require-prototype/`. One thing the block does not close: a row run by its title (`-t`) filters the block's own test away, so the row's run still ends at status 0 with its test skipped, under the switch too. A judge that asks for the title's own `(pass)` line closes that: the prototype `scripts/fault-case-run.ts` ends at status 1 with `0 of 11 rows ran` and `the test was skipped` at each of the eleven rows (`outside-h483/records/prototype-run-ts-noprereq.txt`).

**Added at 23:58 UTC: the same reading over the whole retained suite.** Each of the 79 files of `packages/e2e-tests/mode-manifest.json`, run whole at the default branch's `ef6c644f22` without the addon and under `EIDNARA_E2E_REQUIRE_PI=1` (`bun test <file>`; `outside-h483/records/census/require-without-addon.tsv`: file, status, passed, skipped, failed): 28 end at status 1; 39 end at status 0 with 0 passed and every test skipped, cassette-replay, opencode-own-compaction and standing-rules-older-store of the registry among them; 12 end at status 0 with a test passed, rust-smoke among them by its "skip visibility" test. So the three files of the registry are no exception: half of the suite's files have no test that fails for a missing prerequisite, and a part of the job turns red through the 28 that do. The prototype's block is in the registry's three files alone; the other 37 are a ticket's scope to rule.

**Added at 00:07 UTC on 1 January, behind the lead's ruling: a cost of the prototype's block.** The block is a second suite with a live test. `packages/e2e-tests/scripts/validate-mode-manifest.ts` refuses a file with no live test, and at the tip it refuses cassette-replay once its one suite stands under `describe.skip` (status 1, `has no live tests and no quarantined reason; every case is skipped`). With the block in the file the same edit passes that step (status 0; `outside-h483/records/holder/E10b-validate-with-the-prototypes-block.log` beside `E10b-validate-at-the-tip.log`). The same holds for opencode-own-compaction, which has one suite at the tip; rust-smoke has two already. On the branch the stricter holder names that edit for a row of the registry; for the other tests of the two files the block takes the step's refusal away. A ticket that takes the block should print the reason at the file's load instead, or let `hasLiveTests` pass over a suite whose one test asks for the prerequisites.
