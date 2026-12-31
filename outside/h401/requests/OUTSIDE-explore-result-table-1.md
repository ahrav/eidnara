OUTSIDE explore: result table, part 1 of 2: the three names of a joint test result in each kind of result that the tip writes

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h401 (explore, system; statement O4.4). Host x86_64 (`uname -m`), 96 cores. Default branch at `62b482c810`. One checkout, one `target/`. Every cell below is from a run on this host on 31 December between 03:35 and 04:25 UTC; the records stand under `~/research/outside/records/tip/` and on the branch `eid-outside/eid-1/outside-h401-system` under `outside/h401/records/tip/`. Digests are SHA-256, cut to 8 digits here; the records hold them whole.

### A. What each kind of result names (the tip)

| # | result, and the run that made it | host revision | Eidnara build | contract version |
| --- | --- | --- | --- | --- |
| 1 | conformance report, scripted provider, release directory (`run_dir`, my test `outside_h401_names.rs`; 51 cases pass) | `"host_revision":"h401-host"`, the string passed in | `"build":"scripted-provider-0.1.0"` | `"contract_version":1,"bound_versions":[1]` |
| 2 | the same on version 2's directory (83 cases pass) | as 1 | as 1 | `"contract_version":1,"bound_versions":[1,2]` |
| 3 | conformance report, pinned build of release 1 (`BuildProvider::from_release`; 39 pass, 12 not served) | as 1 | `"build":"560a3d1a…"`, the digest of the build file `release/contract-build-linux-x64-gnu.tar.xz.b32`; the program inside it is `18d4e5c6…` | `1`, `[1]` |
| 4 | conformance report, real build of the tip (the daemon crate's test `every_case_file_passes_on_a_real_build_but_the_cases_it_does_not_serve`, 03:37 UTC; 42 pass, 9 not served) | `"daemon-crate-conformance-test"`, a constant of the test | `"build":"a6d096d2…"`, the digest of a launcher script of six lines that the test writes; the program it starts is `7fe4488f…` | `1`, `[1]` |
| 5 | the same test at 04:13 UTC, the program rebuilt | as 4 | `"build":"c426c511…"`; the program is `661f53be…` | `1`, `[1]` |
| 6 | comparison, `records/manifest.json` and `report/report.md`, trial k2a (no flag beside the invented ones) | no member; `- host revision: not stated`; beside it `"harnesses":[{"name":"outside","version":"0.0.1"}]` | `"build":{"kind":"present","sha256":"f5c9d955…"}`, the release `direct_host_fixture`, which nothing in the run started | no member; `- contract version: not stated` |
| 7 | comparison, trials k2b, k2c, k2d | `"host_revision":"h401-host"`, as typed | k2b, k2c as 6; k2d `37020d6c…`, a file of three lines of mine | `1`, `7`, `1`, as typed |
| 8 | isolation records in the same four directories (7 files each: `case`, `daemon`, `probes`) | none | none; the cases ran on `661f53be…` (debug `eidnara-host`) and `6a0082f3…` (debug fixture) | none; every Bind bound 2 |
| 9 | the gate's object (by the code and the stored `gate.json` of the tree's test data: `kind`, `combinations`, `cases`, three counts; no run of record on this host) | none | none | none |
| 10 | `release/contract-release.json` | no member | `"build":{"sha256":"560a3d1a…"}` | `"contract_version":"1"`, a string |
| 11 | what the build says: `eidnara-host --version` of the tip | none | `eidnara-host 0.1.0 (eidnara-host/0.1.0)` and `sha256: <its program file>` | none |
| 12 | the same of the pinned build of release 1 | none | `eidnara-host 0.1.0 (eidnara-host/0.1.0)`, one line: the same words as the tip's first line, and no digest | none |
| 13 | `eidnara-host status` of the tip (no daemon) | none | `"versions":{"release":"0.1.0",…}` | none |

Counts over rows 1 to 9. Of the 9 rows, 5 name all three (rows 1 to 5), 1 names all three where the caller types two of them (row 7), 1 names one (row 6), 2 name none (rows 8 and 9). For one checkout the results named "the Eidnara build" 5 ways (`scripted-provider-0.1.0`; `560a3d1a`, an archive; `a6d096d2` and `c426c511`, two shell scripts; `f5c9d955`, a test fixture that did not run), and the build named itself 2 ways by `--version` (`7fe4488f` and `661f53be`, its two program files). No two of the 7 are equal, and no result's name is the digest of an Eidnara program.

A run with a real host (OpenCode 1.19.6 and this checkout's plugin bundle, arms with Eidnara; run o1a, in part 2) changes one cell: the stated fixture `f5c9d955` then ran, as the daemon of the arms with Eidnara, and the manifest adds `"harnesses":[{"name":"opencode","version":"1.19.6"}]` and the digest of the OpenCode program. Rows 7 to 9 stand as they are: the version is as typed (1, where 2 was bound), and the isolation cases ran on a debug `eidnara-host` and a debug fixture that no member names.

### B. One thing changed at a time: which name moves

| what changed | conformance report | comparison manifest and report | isolation records, gate's object |
| --- | --- | --- | --- |
| the daemon's program, same sources (`7fe4488f` under `CARGO_INCREMENTAL=0`, `661f53be` under cargo's default; each seen in two builds) | `build` moves, `a6d096d2` to `c426c511` (rows 4, 5). I computed `c426c511` by hand ahead of the run from the script's text: the name is a function of the program's digest and of the two absolute paths of the seeder and the binary | `build` does not move: `f5c9d955` in 9 runs, on both programs | nothing to move at the tip |
| the host revision string | whatever is passed: `h401-host`, `daemon-crate-conformance-test` | whatever is typed, or nothing | none |
| the version that the run binds | `bound_versions` moves, `[1]` to `[1,2]` (rows 1, 2); `contract_version` stays 1, as the README says of it | does not follow: 1, 7 or nothing where 2 was bound (rows 6, 7) | none |
| the file stated as the fixture (the release fixture, or three lines of shell) | not a member of this kind | `build` moves to the file's digest; the run ends 0 both times, with six cases standing (k2d) | none |

### C. The statement, case by case

O4.4: "each joint test result names the host revision, the Eidnara build and the contract version."

Met: rows 1 to 5, in the sense that three members stand. What they hold is ticket #2467's subject (the build under several digests) and #2369's (the version bound); I add one measured fact to it, that the real build's name moved between two builds of the same sources on one host and was predictable by hand.

Not met:
1. Row 6. The comparison as its usage gives it writes no host revision and no contract version, and the scoring and the report step pass the run. A run of record is not refused for it.
2. Row 7. Where the two are typed, the version is held to nothing: 1 and 7 pass where 2 was bound.
3. Rows 6 and 7. The member `build` names a file that the run need not start, and in k2d a file that is no build.
4. Rows 8 and 9. The isolation records and the gate's object, the one object that the gate judges, name none of the three; the three counts are of two programs that no member of the directory names.

### D. Sentences of the documents that a run contradicts

- `docs/evaluator.md:4703`: "`build` | The build that ran, a `BinaryDigest`". Runs k2a to k2d: the stated file did not run.
- `docs/evaluator.md:4706` and `crates/eval-core/src/compare.rs:59`: "the version of the portable contract under which the run's bindings were bound". Runs k2b, k2c, k2d.
- `docs/evaluator.md:5030-5032`: "No reader checks that the records are of the run's build: the caller runs the target on that build into a new directory." The sentence is true of the reader; the run shows the other half: the command itself runs the target, on programs that are not the manifest's build.

No sentence of `docs/portable-contract.md` or of the README's section on the conformance suite was contradicted by rows 1 to 5; the README's "three of its members name what ran" holds as worded.

### E. The places in the tree that say which build ran (a part built more than once)

1. `crates/eval-core/src/identity.rs:23` `BuildRecord` (`eval-build/v1`): code SHA, dirty flag, lockfile digest, rustc version, features, target triple, binary digest; filled by `crates/daemon/examples/eval_runner/campaign.rs:2005` for the evaluator's campaign runs.
2. `crates/eval-core/src/compare.rs:47` `ComparisonManifest`: `build`, `binaries`, `checkout`, `host_revision`, `contract_version`, `harnesses`; filled by `packages/e2e-tests/src/ab-eval/compare.ts:1045` and `scripts/eval-compare.ts:329`.
3. `crates/portable-conformance/src/suite.rs:61` `Report`: `contract_version`, `bound_versions`, `build`, `host_revision`; the build from `Provider::build_identity` (`build_provider.rs:243`, `:334`; `scripted.rs:855`).
4. `release/contract-release.json`: `contract_version`, `build.sha256`; held by `crates/portable-conformance/tests/release.rs`.
5. `crates/daemon/src/bin/eidnara-host.rs:3887` `program_sum`, the `sha256:` line of `--version`.
6. `crates/daemon/tests/support/gateway_process.rs:346` `seeding_launcher`, which writes the program's digest into the script whose digest row 4 states.

Each of the six holds a digest of some file. 3 and 4 agree on the pinned build's file, as the release check holds them, and 5 and 6 on a program's digest; no other two hash the same file. `packages/e2e-tests/src/ab-eval/results.ts`, `run-dir.ts` and `scripts/eval-ab-report.ts` (the older `eval:ab`) hold none of the words `sha256`, `digest`, `version`, `revision`, `commit` (`rg`: 0 lines); I did not run `eval:ab`.
