OUTSIDE use: a fixture row of the fault registry names a case file and no test; its runners are found by a search, and a passing run names no case

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h483 (use, ergonomics; O6.4). Build: `origin/main` at `ef6c644f22`, host x86_64, cargo 1.98.1.

**What I did.** Seven of the 45 rows of `crates/eval-core/fault-cases.tsv` name a conformance case file as their evidence and nothing behind it: rows 5 and 6 (`crossed-identities`: `denied.json`, `rebind-to-another-workspace.json`), rows 11 to 14 (`stale-updates`: `read-changed.json`, `changed-after-two-corrections.json`, `find-stale.json`, `find-stale-corrected.json`) and row 35 (`replay`: `shared-case-3-replay-and-fresh-work.json`). Their `runs` word is `scripted+build` (five) or `scripted` (two), which the head explains as "a conformance fixture that the scripted provider and the real build run" and "that provider alone". I looked for the command that runs one of them, in the row, in the head, in `README.md` and in `docs/`.

**What I saw.**

1. No test is named. The row, the registry's head and the holder (`scripts/fault-cases.test.ts`, `fixtureFaults`: the path is under `crates/portable-conformance/fixtures`, the file parses and has a name) name no test function. `rg -c 'fixtures_dir\(\)' crates -g '*.rs'` counts 43 places in 16 files that read the directory. The three tests that run every case file, found by reading them:
   - the scripted provider: `cargo test --locked -p portable-conformance --test scripted every_case_file_passes_on_the_scripted_provider_and_none_goes_unserved` (status 0, 1 passed, 0.6 s);
   - the gateway library over the fixture daemon: `cargo test --locked -p daemon --test portable_gateway every_case_file_runs_through_the_library` (status 0, 1 passed, 14.4 s);
   - a real build: `cargo test --locked -p daemon --test portable_build every_case_file_passes_on_a_real_build_but_the_cases_it_does_not_serve` (status 0, 1 passed, 28.5 s).
   Which of the last two the word `build` of `scripted+build` means, the head does not say.
2. A passing run names no case. Each of the three prints one line, `test every_case_file_… ... ok`. `grep -c -E 'denied|rebind|read-changed|changed-after|shared-case-3|find-stale'` over the three outputs: 0, 0, 0. A reader of the run cannot see that row 5's file was among the cases, nor whether it passed or was left not served.
3. The real build's answer for a row stands in a file that the passing run does not show. The third test writes `target/tmp/portable-build-report.json` and prints its path in a line (`the suite ran in … s; its report: …`) that `cargo test` captures on a pass (0 such lines in the output; `-- --show-output` shows it). The report keys a case by its `name`, a sentence, and not by its file, so a row is joined by `jq -r .name crates/portable-conformance/fixtures/<file>`. Read that way on this host: the five `scripted+build` files read `"pass"`, and `find-stale.json` and `find-stale-corrected.json` read `"not_served"`, as their `scripted` says (`passed: true`, 51 cases, 9 not served). The scripted provider's run and the library's run write no report.
4. One case file cannot be run by a command. `README.md` (section "The contract release's pinned build") gives the library call (`run_dir` over a directory) and says "A case file that runs alone and the same file in its directory are two case sets, and can have two results"; no example, binary or test takes a file's name.
5. The holder does not hold a fixture's `runs` word to what runs it. With the row of `find-stale.json` changed from `scripted` to `scripted+build` (the real build leaves that case not served), `bun test scripts/fault-cases.test.ts` passed, 44 of 44 (record `holder/E14`).

**Against O6.4.** Four of the six rows of `stale-updates` are fixture rows, and the other two are TypeScript rows that skip without a harness (finding `OUTSIDE-use-typescript-rows-skip-green`). So `stale-updates` is the one condition of the seven with no row that a person runs from the row's own words to a line that names what was exercised; the other six each have a Rust row whose plain `cargo test` names its test (the table, `OUTSIDE-use-row-table`).

**Where it stands.** `crates/eval-core/fault-cases.tsv` (head, the lines on `runs`); `scripts/fault-cases.test.ts` (`fixtureFaults`, `evidenceFaults`); `crates/portable-conformance/tests/scripted.rs:50`; `crates/daemon/tests/portable_gateway/conformance.rs:822`; `crates/daemon/tests/portable_build.rs:230`.

**What I would change.** (1) Name in the registry's head the tests that the words `scripted` and `build` stand for, one line each. (2) Let those runs print, on a pass as well, one line a case file with its result (`denied.json pass`, `find-stale.json not_served`), or write the report beside the target files for the scripted provider and the library as the real build's test does. (3) Hold in the holder that a file whose row says `scripted+build` is in no list of cases that the build leaves not served (the lists stand in `portable_build.rs:232` and `conformance.rs:845`). The seat's prototype of a row's command (`scripts/fault-case-run.ts` on the branch `eid-outside/eid-1/outside-h483-ergonomics`) runs a fixture row through these tests and reads the real build's report for the row's own case. The records: `~/research/outside/rows/fx-scripted.log`, `fx-library.log`, `fx-build.log`, `~/research/outside/portable-build-report.json`.
