OUTSIDE explore: the scripted half of a joint result names no provider: one name for 70 suites, and two verdicts under six equal names

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h523 (explore, fields), host x86_64, for the source's statement O4.4. Default branch read at `c3d6bb2bfd` (1 January, 08:17 UTC). Branch `eid-outside/eid-1/outside-h523-fields` (`382ed5601f` the prototype, `8f93aef68b` the record's test). Records: `~/research/outside/` on this host (`probe/`, `tables/`, `probe.sh`, `analyze.sh`, `history.sh`). No run asked a model.

**What I saw.** A report says what ran in six members (`contract_version`, `bound_versions`, `build`, `program`, `host_revision`, `case_set`). On the scripted provider two of them are constants and none names the crate that answered and judged:

- `crates/portable-conformance/src/scripted.rs:870`: `fn build_identity(&self) -> String { concat!("scripted-provider-", env!("CARGO_PKG_VERSION")).into() }`, and `program` keeps the trait's default `None` (`provider.rs:79`).
- The manifest's version is `0.1.0` in each of the 4 first-parent commits that touched `crates/portable-conformance/Cargo.toml`.

**Count from git alone** (`history.sh`, 11 s). On the first-parent line of the default branch from `f3413d97cf` (20 December, 23:46 UTC, the first with `scripted.rs`) to `c3d6bb2bfd`, 586 commits:

| What | Distinct states under the one name `scripted-provider-0.1.0` |
| --- | --- |
| `crates/portable-conformance/src/scripted.rs` | 26 |
| `crates/portable-conformance/src` (loader, checker, scripted provider) | 59 |
| `crates/portable-contract/src` (its ranking, expiry and decoding make answers and verdicts) | 42 |
| the three places that make a verdict together (the two and `crates/lease/src/ancestry.rs`, which `lib.rs` compiles by `#[path]`) | 70 |

**Count by behavior** (`probe.sh`: for each of the 70 states, the crates of its first commit taken with `git archive`, a runner of 68 lines built against them, a guard that the binary is that commit's; 70 of 70 built). Each state's scripted provider ran three fixed directories with `run_dir` and the host revision `h523-host`. One row a distinct verdict; the first column counts states:

```
release 1's directory (37 files, tag contract-release-1, case_set b7868bfb...), ScriptedProvider::new()
52  passed  37 pass                      (every state from 24 December 18:34 UTC on)
18  the loader refuses the directory     (states of 20 to 24 December, ahead of the release)

the tip's fixtures (51 files, case_set 22d2ce6d...), ScriptedProvider::new()
13  passed  51 pass
57  the loader refuses the directory

the tip's fixtures-version-2 (87 files, case_set ec8a1d51...), ScriptedProvider::optional_operations().with_write()
 1  passed  87 pass                      (the state of #2673, 1 January 05:05 UTC, which the tip still has)
 6  FAILED  86 pass, 1 fail              (the states of 31 December 18:22 UTC to 1 January 05:05 UTC; 34 commits)
20  the loader refuses the directory     (43 states lack the mode)
```

**The pair that speaks against the statement.** The two reports below differ in no member that says what ran (`diff` of the two with `cases`, `passed`, `not_served`, `listed_but_not_served`, `passed_over` and `answered_in_place` taken out prints nothing), and one failed where the other passed:

```
suite of 293cd85071 (1 January 04:10 UTC):
{"contract_version":1,"bound_versions":[1,2],"build":"scripted-provider-0.1.0","program":null,"host_revision":"h523-host","case_set":{"count":87,"digest":"ec8a1d51d53a583d1a83e6df06b9834d71ae6be391a3eb26b13a83b26dd4c4c1"},"passed":false,"cases":87,"pass":86,"fail":1,"not_served":0}
{"name":"behind an operator's delete of a workspace's memory the pointer that was handed in for the workspace is found no more, its order stands and a hand-in above it is taken, and a pointer of another workspace stands","result":"fail","step":11,"reason":"the answer holds 1 results, not 0"}

suite of 1483604872 (1 January 05:05 UTC):
{"contract_version":1,"bound_versions":[1,2],"build":"scripted-provider-0.1.0","program":null,"host_revision":"h523-host","case_set":{"count":87,"digest":"ec8a1d51d53a583d1a83e6df06b9834d71ae6be391a3eb26b13a83b26dd4c4c1"},"passed":true,"cases":87,"pass":87,"fail":0,"not_served":0}
```

Five states (30 commits, 31 December 20:49 UTC to 1 January 05:05 UTC) write all six members and give the failing verdict; a sixth gives it with `case_set` and `program` not yet in its report. The scripted provider of those commits still finds a pointer behind an operator's delete of its workspace's memory, and the one of #2673 does not: they are two providers, and a host that was held to one was not held to the other. Run file by file, three files of the tip's version 2 directory have two verdicts under the one name among the states that load them: `reference-behind-a-delete.json` (fail at step 11 in 10 states, pass in 1), `host-records-change-between-finds.json` (fail at step 8 in 18, pass in 9; under `both_versions()` 30 and 9), and two files of release 1's own set fail in the six earliest states (`find-scan-bound.json` at step 8, `find-stale-scan-bound.json` at step 6; 20 and 21 December, ahead of the release).

**What holds (for the statement).** Every pair I ran on the diagonal, a state's suite on its own two directories, passed (70 of 70 on `fixtures`; 27 of 27 on `fixtures-version-2` in the mode that serves a `write`, 39 of 39 under `both_versions()`). Release 1's frozen 37 files gave one verdict on all 52 states that load them. So the pairs that part are those of a case directory that is newer than the suite, which the README's hand note covers ("note the checkout's commit beside a result that lists 2") and no member of the report does.

**From a report back to what gave it** (`tables/history.tsv`). With the report's own `case_set` digest as the only road back:

| Road back | Commits (of 586) that resolve to one state of the verdict-making sources |
| --- | --- |
| the digest of `fixtures` alone | 8; a digest leaves 11.1 states on average and 15 at most (the tip's digest stands since 30 December 21:10 UTC for 123 commits and 13 states; release 1's for 115 commits and 11) |
| the digest of `fixtures-version-2` alone | 84 of the 384 commits that have the directory |
| both digests, for a reader who kept both reports | 93 |
| a report behind `run`, which has no `case_set` | 0 |
| the prototype's `suite` member | 586 (70 digests for 70 states) |

**The idea, from metrology and from chip verification.** A calibration certificate names the working standard that was used and the primary standard it was held to, so a reading on the working standard can be traced; a regression result of a chip names the version of the reference model, since a result on the model counts only for the model that gave it. The scripted provider is this release's working standard, and the tree already holds it to the real build at every commit (`the_shared_cases_answer_alike_on_the_scripted_provider_and_a_real_build`, 7 files); what is missing is its name in the result.

**Prototype** (`382ed5601f`, 5 files, 153 lines added and 3 removed, with its test and the README's sentence). `Report::suite` is one SHA-256 over the 19 source files that make a verdict, as they were compiled (`include_bytes!`, no build script, no new dependency; 1,103,135 bytes of source text go into the crate, whose debug library is 83.9 MB). One line of shell prints the same digest in `crates` of any checkout:

```
(export LC_ALL=C; sha256sum $(find lease/src/ancestry.rs portable-contract/src portable-conformance/src -name '*.rs' | sort)) | sha256sum
```

The test `a_report_names_the_suite_by_the_digest_that_the_shell_line_prints` takes its expected value from that line (`find` and `sha256sum` over the directories), and fails when a file is left out of the list: with the entry of `held.rs` taken out it printed `left: "aa8eeb3a..." right: "ec92f14c..."`. The conformance crate's whole suite passes with the member (17 test programs, 360 tests, 0 failed), `cargo fmt --all -- --check` and `cargo clippy --locked -p portable-conformance --all-targets --all-features -- -D warnings` are clean. At `8f93aef68b` the digest is `fce55624ebc6de1a330002f343b231c14242d0042f8b8d58c32d765aebcc0f1b`.

**A joint record with the name on both sides** (`8f93aef68b`, `crates/daemon/tests/portable_build/outside_h523.rs`, run with `H523_OUT`): both directories of the tip on the scripted provider and on a real build of the checkout through `eidnara-host gateway`, one record a directory. The run and its figures stand in the result table (`OUTSIDE-explore-result-table.md`).

**What I would change, smallest first.**
1. One member: `Report::suite` as the prototype has it, so that a result on the scripted provider names the provider and every result names its judge. It changes no verdict and no existing member.
2. One sentence where the README says "note the checkout's commit beside a result that lists 2": the member is that note, made by the run.
3. Where a release is cut, the digest of its crates beside `build.program_sha256` in the manifest, so that a result can be matched to a release without a checkout.

**Limits.** The behavior count is of first-parent states alone, on the scripted provider, with one host revision and three directories; a real build under the same suites is the second finding. The digest names source text, so a formatting change is a new name; it does not name the compiler or the dependencies of `Cargo.lock`.
