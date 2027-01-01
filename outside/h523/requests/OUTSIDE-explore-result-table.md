OUTSIDE explore: result table, part 1 of 2 (the scripted provider, the road back, the prototype)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h523 (explore, fields), host x86_64 (`uname -m`), 08:17 to 12:17 UTC on 1 January 2027, for the source's statement O4.4. Default branch read at `c3d6bb2bfd`. Branch `eid-outside/eid-1/outside-h523-fields`: `382ed5601f` (the prototype), `8f93aef68b` and `c21aabec7d` (two tests that write records where `H523_OUT` names a directory). Every figure below is from a run on this host; the records are under `~/research/outside/` (`probe/`, `probe-dev/`, `probe-build/`, `joint-tip/`, `tables/`, the scripts beside them). No run asked a model: the scripted provider and real builds alone. Part 2 has the real builds under the suites, the repeats and what stays unestablished.

### 1. The one name over the crate's life (git alone, `history.sh`, 11 s)

First-parent line of the default branch from `f3413d97cf` (20 December 23:46 UTC, the first with `scripted.rs`) to `c3d6bb2bfd`: 586 commits.

| What | Count |
| --- | --- |
| values of `build` on the scripted provider (`concat!("scripted-provider-", env!("CARGO_PKG_VERSION"))`, `scripted.rs:870`) | 1, `scripted-provider-0.1.0`; the manifest's version is `0.1.0` in each of the 4 commits that touched it |
| distinct `scripted.rs` | 26 |
| distinct `crates/portable-conformance/src` | 59 |
| distinct `crates/portable-contract/src` | 42 |
| distinct states of the three places that make a verdict (the two and `crates/lease/src/ancestry.rs`) | 70 |
| changes of those sources between neighbouring commits | 69, of which 40 changed neither case directory, 11 `fixtures` alone, 17 `fixtures-version-2` alone, 1 both |
| changes of `scripted.rs` between neighbouring commits | 25, of which 5 changed neither case directory |
| distinct `case_set` digests of `fixtures` / of `fixtures-version-2` | 14 / 21 |

### 2. The scripted provider of each of the 70 states on three fixed directories (`probe.sh`, `tables/whole.tsv`)

For each state: its first commit's crates by `git archive`, a runner of 68 lines built against them, a guard that the binary is that commit's (70 of 70 built, 0 stale), then `run_dir` with the host revision `h523-host`. One row a distinct verdict; "states" counts source states.

| Directory | Mode | States | Verdict | Digest of the verdicts |
| --- | --- | --- | --- | --- |
| release 1's (37 files, `b7868bfb...`) | `new()` | 52 | passed, 37 pass | `aa96fa320289` |
| | `new()` | 18 | the loader refuses the directory (20 to 24 December) | |
| | `both_versions()` | 39 | passed, 37 pass | `aa96fa320289` |
| | `optional_operations().with_write()` | 27 | passed, 37 pass | `aa96fa320289` |
| the tip's `fixtures` (51 files, `22d2ce6d...`) | each mode | 13 | passed, 51 pass | `6b83c08fa4da` |
| | `new()` | 57 | refused | |
| the tip's `fixtures-version-2` (87 files, `ec8a1d51...`) | `optional_operations().with_write()` | 1 | passed, 87 pass | `ba6df2102539` |
| | the same | 6 | FAILED, 86 pass, 1 fail | `5728e166199b` |
| | the same | 20 | refused | |
| | `both_versions()` | 7 | passed, 41 pass, 46 not served | `188c081bc39a` |
| | `both_versions()` | 32 | refused | |
| | `new()` | 7 | passed, 2 pass, 85 not served | `1bcabc10c7a0` |
| | `new()` | 63 | refused | |

The failing six are the states of 31 December 18:22 UTC to 1 January 05:05 UTC (34 commits); five of them (30 commits) write all six members that say what ran, equal to those of the passing state (the first finding has both reports word for word). The three modes of one state give three verdicts under one `build`, which h368 found at one commit; here it holds for each of the 7 states that run the directory.

On the diagonal, each state's suite on its own directories: `fixtures` passed in 70 of 70 states; `fixtures-version-2` passed in 39 of 39 under `both_versions()` and in 27 of 27 under `optional_operations().with_write()`.

### 3. File by file (`tables/each.tsv`, `tables/each-differing.tsv`): files with two verdicts under the one name, among the states that load the file alone

| File | Mode | Verdicts |
| --- | --- | --- |
| `find-scan-bound.json` (release 1's set) | `new()` | fail at step 8 in 6 states (20 and 21 December), pass in 64 |
| `find-stale-scan-bound.json` (release 1's set) | `new()` | fail at step 6 in 6 states, pass in 64 |
| `host-records-change-between-finds.json` (version 2, the tip's) | `both_versions()` | fail at step 8 in 30 states, pass in 9 |
| | `optional_operations().with_write()` | fail at step 8 in 18, pass in 9 |
| `reference-behind-a-delete.json` (version 2, the tip's) | `optional_operations().with_write()` | fail at step 11 in 10, pass in 1 |
| 77 files of the tip's version 2 directory | `new()` | fail in the older states, `not_served` with a version in the newest 8 |
| 3 `host-records-*` files of the tip's `fixtures` | `new()` | not served in 17 to 29 states, pass in 41 |

### 4. From a report back to what gave it (`tables/history.tsv`)

| Road back | Commits of 586 that resolve to one state of the verdict-making sources |
| --- | --- |
| the `case_set` digest of `fixtures` | 8 (a digest leaves 11.1 states on average, 15 at most) |
| the `case_set` digest of `fixtures-version-2` | 84 of the 384 commits that have the directory |
| both digests | 93 (4.0 states on average, 11 at most) |
| no `case_set` (a report behind `run`, or of a commit before the member) | 0 |
| the prototype's `suite` | 586 (70 digests, 70 states) |

### 5. The prototype (`382ed5601f`)

| What | Figure |
| --- | --- |
| change | 5 files, 153 lines added, 3 removed: `Report::suite`, `suite_source()`, the test `tests/suite_source.rs`, one construction in `tests/through_client.rs`, the README's sentence |
| the digest at `c21aabec7d` | `fce55624ebc6de1a330002f343b231c14242d0042f8b8d58c32d765aebcc0f1b`, equal to the first word of `(export LC_ALL=C; sha256sum $(find lease/src/ancestry.rs portable-contract/src portable-conformance/src -name '*.rs' | sort)) | sha256sum` in `crates` |
| the test against a wrong list | with one file's entry taken out: `left: "aa8eeb3a..." right: "ec92f14c..."`, failed |
| the crate's tests with the member | 17 test programs, 360 passed, 0 failed (`cargo test --locked -p portable-conformance`, at `8f93aef68b`) |
| lints | `cargo fmt --all -- --check` clean; `cargo clippy --locked -p portable-conformance --all-targets --all-features -- -D warnings` clean; `cargo clippy --locked -p daemon --test portable_build -- -D warnings` clean; `scripts/forbid-comment-markers.sh` exit 0 |
| source text compiled in | 19 files, 1,103,135 bytes |
| debug library of the crate | 81,274,276 bytes at the tip, 83,877,438 with the member (+2,603,162, +3.2%) |
| build of the two crates, 5 runs each in turn | tip 6.27 to 6.36 s (median 6.35), prototype 6.35 to 6.43 s (median 6.40); the tip's own spread is 0.09 s |

### 6. Both runners at the prototype's head, one record a directory (`c21aabec7d`, `joint-tip/`, 94 s and 17 s)

`H523_OUT=... H523_HOST=h523-host cargo test --locked -p daemon --test portable_build h523_`: the scripted provider (`optional_operations().with_write()`) and the checkout's real build through `eidnara-host gateway`.

| Directory | `case_set` | Scripted provider | Real build | `suite` in both reports |
| --- | --- | --- | --- | --- |
| `fixtures` | 51, `22d2ce6d...` | 51 pass; `build` `scripted-provider-0.1.0`, `program` null, bound [1] | 42 pass, 9 not served (5 `find` on `derived`, 4 `find` on `cautioned`); `build` `52ca6a98...` (the lane's launcher), `program` `e370dfeb...`, bound [1] | `fce55624...` |
| `fixtures-version-2` | 87, `ec8a1d51...` | 87 pass; bound [1,2] | 82 pass, 5 not served (2 `select`, 2 `summarize`, 1 `edit` on `memory`); bound [1,2] | `fce55624...` |

Of the 17 case files that `docs/shared-acceptance-cases.md` names, both runners pass 15 and the scripted provider alone runs 2 (`shared-case-2-delayed-search.json`, not served for `find` on `derived`; `shared-case-3-fresh-run-behind-a-hide.json`, for `find` on `cautioned`), as the page's column "Served by" says of rows 2.4b and 3.3c. The run contradicts no cell of that column.

Held to each other answer by answer (`compared.tsv`): the tree's lane compares the 7 shared files that its runner carries. With every file of both directories offered to the same runner, it carries 53 of 138 (39 of `fixtures`, 14 of `fixtures-version-2`), and on all 53 the scripted provider and the real build answered every step alike; 85 files hold a step that the runner does not send.

So at this head: 138 case files; both runners ran 124; the scripted provider alone 14; answers compared on 53 with 0 differences. A result on the scripted provider that carries `suite` `fce55624...` and a `case_set` of this table leads through this record to the real build `e370dfeb...`: `jq -r 'select(.suite == $s and .case_set.digest == $c) | .real.program'` over the two records prints it.
