OUTSIDE use: table of every door by condition, at the default branch

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h381 (use, ergonomics; O4.4). Host x86_64 (96 CPUs), rustc 1.98.1, cargo-nextest 0.9.143; default branch at `33bded449b`, debug builds; README's crates at the tag `contract-release-1` (`9e3cff10a6`) and the pinned build `560a3d1a…5b13`. One run a cell. The commands are `doors.sh`, `doors-build.sh` and `second/tests/*.rs` under `outside/h381/` on `eid-outside/eid-1/outside-h381-ergonomics` (`812a407ecb`, and `6538b48892` for the two records of this text's last paragraph); the output of each cell stands word for word under `outside/h381/records/` there and under `~/research/outside/h381/` on the seat's host. The table on the prototype is in `OUTSIDE-use-prototype`.

**The doors.** D1 `cargo test --locked -p portable-conformance --test release` (the pinned build on the default branch's 51 files, six shared-case files among them). D2 the README's block of a second repository, typed as written (the tag's 37 files, no shared-case file). D3 the README's block for a client that is a program. D4 `cargo test --locked -p portable-conformance` (the scripted provider; both directories). D5 `cargo test --locked -p daemon --test portable_build` on a build of the checkout: D5a the release's cases (`every_case_file_passes_on_a_real_build_but_the_cases_it_does_not_serve`), D5b the joint lane of the shared cases (`shared_cases::the_shared_cases_answer_alike_on_the_scripted_provider_and_a_real_build`, seven files of both versions on both providers), D5c version 2's directory (`every_case_of_version_2_that_a_real_build_serves_passes_on_it`). D6 `cargo test --locked -p daemon --test portable_gateway`: D6a the release's cases through the gateway library, D6b version 2's. D7 twelve tests of these lanes under `cargo nextest run --profile ci`, which is how `.github/workflows/ci.yml` runs them.

**The conditions.** Green. Red-case: `"count": 0` to `1` at step 7 of `fixtures/shared-case-3-replay-and-fresh-work.json`. Red-refused: `"outcome": "changed"` to `"content"` in that file and in `fixtures-version-2/shared-case-2-in-a-repository.json`, which the loader refuses. Red-build: for a build of the checkout, `request.revision != revision` to `request.revision > revision` in `crates/portable-gateway/src/read.rs:191`; for the pinned build, `sed -u 's/echo foxtrot/echo foxtrap/'` over a gateway's answers, in a launcher (D2) or in the program (D3).

**What the columns count.** "Terminal": of the three names (host revision, Eidnara build, contract version), how many stand in what the door prints. "Disk": what the run leaves that holds them. "Host revision": what stands in that place. For a red cell also what names the failing case.

| Door | Condition | Output | Terminal | Disk | Host revision | A failure is named by |
|---|---|---|---|---|---|---|
| D1 | green | 34 lines, 1,302 bytes: five `test … ok` | 0 | nothing | `release-check`, dropped | |
| D1 | red-case | 40 lines, 1,683 bytes; 1 test fails | 0 | nothing | dropped | sentence of 343 bytes, `step: Some(7)`, `the answer holds 0 results, not 1`; file 0 times |
| D1 | red-refused | 42 lines; 3 tests fail | no run | nothing | | the file's path and `step 6` |
| D1 | red-build | not run: the pinned build is one file | | | | |
| D2 | green | `test the_readme_block_as_written ... ok` | 0 | nothing | `the revision of your host`, dropped | |
| D2 | red-build | 210 lines, 8,374 bytes: all 37 cases, 1 `Fail` | 0 | nothing | dropped | sentence, `step: Some(4)`, `the content is not the memory's text`; file 0 times |
| D2 | red-case | not run: the case files stand in cargo's checkout of the tag | | | | |
| D3 | green | `… ok`; behind `-- --nocapture` 245 lines | 0 (3 behind `--nocapture`) | nothing | `the revision of your host` | |
| D3 | red-build | 449 lines, 19,764 bytes | 3 (lines 13 to 15) | nothing | `the revision of your host` | as D2, twice |
| D4 | green | 414 lines, 29,539 bytes, 14 test binaries | 0 | nothing | 16 constants (see the finding) | |
| D4 | red-case | 582 lines, 48,817 bytes; 15 tests in 8 binaries fail | 0 in the lanes of the directory | nothing | | sentence, step, reason; file 0 times |
| D4 | red-refused | 675 lines; 31 tests fail | no run | nothing | | the file's path and the step |
| D5a | green | `… ok` | 0 | `target/tmp/portable-build-report.json`, 13,429 bytes, 3 members | `daemon-crate-conformance-test` | |
| D5a | red-case | the report's path; 1 sentence | 0 | the same file, written over, 3 members | the same constant | sentence, `Fail { step: Some(7), reason: … }`; file 0 times |
| D5a | red-build | the report's path; 5 sentences | 0 | the same file, 3 members | the same constant | as above |
| D5b | green | `… ok` | 0 | nothing; the lane makes no report | none | |
| D5b | red-case | stays green: it holds neither provider to the file | 0 | nothing | none | |
| D5b | red-build | the two answers side by side | 1: each answer under its build's identity | nothing | none | sentence, `sequence 1 differs at step 9`, the step's JSON, both answers; file 0 times |
| D5c | green | `… ok` | 0 | nothing; the report is dropped | the constant, dropped | |
| D5c | red-case | stays green (the changed file is of version 1) | 0 | nothing | | |
| D5c | red-build | 28 lines, 39,507 bytes: `left:` 19,255 bytes and `right:` 18,927 bytes, 74 entries each, 4 differ | 0 | nothing | dropped | a search of two lines for the entries that differ |
| D5, whole | red-refused | 122 lines; 7 tests fail | no run | no file | | the file's path and the step |
| D6a | green | `… ok` | 0 | nothing | `gateway-library-conformance-test`, dropped | |
| D6a | red-case | 1 sentence | 0 | nothing | dropped | sentence, step, reason; file 0 times |
| D6a | red-build | 5 sentences | 0 | nothing | dropped | as above |
| D6b | green | `… ok` | 0 | nothing | `gateway-library`, dropped | |
| D6b | red-build | 40 lines, 40,181 bytes, as D5c | 0 | nothing | dropped | as D5c |
| D6, whole | red-refused | 394 lines; 2 tests fail | no run | nothing | | the file's path and the step |
| D7 | green | 24 lines, 2,105 bytes: 12 lines `PASS […]` | 0 | D5a's file on the runner; no step uploads it | | |
| D7 | red-case | 96 lines, 5,671 bytes; 3 of 12 fail | 0 | the file on the runner | | as D1, D5a, D6a |
| D7 | red-build | 259 lines, 89,225 bytes; 5 of 12 fail | 0, and D5b's labels | the file on the runner | | as D5a to D6b |

**Counts.** Cells in which a run was made: 10 green (D1, D2, D3, D4, D5a, D5b, D5c, D6a, D6b, D7), 5 red-case that failed (D1, D4, D5a, D6a, D7), 8 red-build (D2, D3, D5a, D5b, D5c, D6a, D6b, D7): 23.

- The three names on the terminal: 1 of 23 (D3 red-build, because its block prints the whole report and cargo shows a failed test's output). Green: 0 of 10.
- The three names in a file the run leaves: 3 of 23, all one lane (D5a), under a path that no document names and that a pass does not print.
- A host revision that is a revision: 0 of 23. In D2 and D3 it is what the person types, and the README's placeholder passes as it stands; in the tree's lanes it is a constant, and the checkout's commit stands in no output and no file.
- A failing case named by its file: 0 of 13 red cells that ran; 4 of 4 where the loader refused the file (D1, D4, D5, D6: 43 tests, each with the path and the step).
- The shared-case files in what the published road runs (D2, D3 at the tag): 0 of 11.

**What I expected in the bet, against this.** Fewer than half of the cells show all three: 1 of 23 on the terminal, 4 of 23 anywhere. The tree's lanes name a constant: yes, each. The README's red path prints the cases and none of the names: yes, and all 37 cases for one failure. At least one shared-case lane on the real build leaves no report: two of three (D5b, D5c). CI keeps none: the workflow has no step for it. One thing I did not expect: the joint lane of the shared cases (D5b) has the best words of any door at a failure by the build, and it is the lane that leaves nothing when it passes.

**Limits.** One run a cell, one host, debug builds. D7 is a local run under the CI's nextest profile and the workflow's text, not a run of GitHub's. Red-build is one fault of each kind; a fault that the cases do not catch is no row here (the seat h335's matrix asks that). D1 and D4 were not run under the fault in the gateway library, which neither links; the release lane and the conformance crate's `shared_cases` lane passed beside it in D7's run.

**Added at 00:10 UTC on 31 December: D7 on GitHub's own run.** Run 52855111113 of the workflow `ci`, a push to the default branch at `33bded449b`, conclusion success. `gh api repos/ahrav/eidnara/actions/runs/52855111113/artifacts` answers `{"names":[],"total_count":0}`. The three lanes of D5 ran in the job "eval campaign (S0, budgeted)" (its step `Tests` takes the test binaries named l to r), and that job's log of 2,677 lines holds one line for each, as `PASS [ 15.172s] ( 536/2087) daemon::portable_build every_case_file_passes_on_a_real_build_but_the_cases_it_does_not_serve`, and holds `its report:` 0 times, `portable-build-report` 0 times, `host_revision` 0 times and `contract_version` 0 times. So the D7 green row holds on GitHub's runner as on this host: the joint result of the commit that this table is of was written to the runner's disk and went with it. The record is `records/green/D7-github-run-52855111113.txt`; the row D1 at the tag, typed in a fresh clone of `contract-release-1`, is `records/green/D1-at-the-tag.txt` (four `test … ok`, 0 names).

**Added at 00:17 UTC on 31 December: version 2's lanes under a changed expectation, two rows beside the 23 cells.** In `fixtures-version-2/shared-case-2-in-a-repository.json` the first Find's `"count": 2, "includes": ["filter", "pump"]` turned to `"count": 1, "includes": ["filter"]`. It is the third change I tried in that file: the loader refused `"count": 3` at a later Find (`a Find's count passes the memories its pool holds: the Finds at steps 21`) and `"freshness": "stale"` (`a report says stale exactly where the copy its source answers from differs from the binding's visible records…`), each with the file's path, so in this directory the loader stands in front of most wrong expectations. D5c: 25 lines, 38,846 bytes, `left:` of 18,990 bytes and `right:` of 18,927 bytes, 74 entries each, 1 differs (`Fail { step: Some(5), reason: "the answer holds 2 results, not 1" }`); terminal 0, disk nothing. D6b: 25 lines, 38,922 bytes, the same form. D5b stays green. With these two rows the counts read: the three names on the terminal in 1 of 25 cells, in a file in 3 of 25. The two rows were run on the prototype's tree with the default branch's `crates/daemon/tests/portable_gateway/version_2.rs` put back for the run, since that file alone holds the lane's check; records `records/red-case-version-2/` (`planted.diff` is the change).
