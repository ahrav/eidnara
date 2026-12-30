OUTSIDE explore: the result table, part 2 of 2: mixed assignments of versions to gateways, version 2's own directory, and the three rules of version 1 alone under a version 2 binding

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h358 (explore, system; O4.4). Part 1 (`OUTSIDE-explore-table-1`) holds the providers, the cells and the
commands. Default branch at `efdde66b3`; the records are of one run of `outside/h358/run-all.sh` (its parts 1 to 7 in 7 min 57 s) at the
seat's branch `eid-outside/eid-1/outside-h358-system`, commit `4000d3680`; `outside/h358/run-all.log`
holds each run's line, `outside/h358/runs/` each report, `outside/h358/diffs.txt` the answers laid side by side.

**A. Mixed assignments.** For each release file whose Binds of `[1]` stand on g >= 2 gateways, the 2^g - 2 cases in
which some gateways offer `[2]` and the others keep `[1]`: 16 files, 156 cases. Columns: the count of cases, then
for the scripted provider of both versions (B) and the real build (R) the counts of P, n, X, F.

```
file                                        cases    B: P  n  X  F     R: P  n  X  F
bind-second                                     2       2  0  0  0        2  0  0  0
denied                                         14      14  0  0  0       14  0  0  0
hide                                            2       1  0  1  0        0  1  1  0
identity-project                               14      14  0  0  0       14  0  0  0
label-cautioned                                 2       1  0  1  0        0  1  1  0
pair-equal-directories                         14      14  0  0  0       14  0  0  0
pair-no-directory                              14      14  0  0  0       14  0  0  0
pair-one-mapped                                14      14  0  0  0       14  0  0  0
retired-behind-a-restart                        2       2  0  0  0        2  0  0  0
shared-case-2-in-a-repository-shared-record     2       2  0  0  0        2  0  0  0
shared-case-2-outside-a-repository              2       2  0  0  0        2  0  0  0
shared-case-3-fresh-run-behind-a-hide           2       1  0  1  0        0  1  1  0
shared-case-3-fresh-run-behind-a-retirement     2       2  0  0  0        2  0  0  0
shared-case-3-replay-and-fresh-work             6       6  0  0  0        6  0  0  0
unavailable                                    62      62  0  0  0       62  0  0  0
workspaces-that-read-alike                      2       2  0  0  0        2  0  0  0
total                                         156     153  0  3  0      150  3  3  0
```

```
scripted-both.mixes: 156 cases, 153 pass, 3 fail, 0 not served, bound {1, 2}, passed false, 2.2 s
real.mixes:          156 cases, 150 pass, 3 fail, 3 not served, bound {1, 2}, passed false, 93 s
scripted-both.mixes (3655 calls) against real.mixes (3623 calls): 6 kinds of difference
  287  bind.capabilities: 4 entries -> 2                       (a Bind of version 1: the scripted provider lists
  287  bind.capabilities[].candidates: absent -> true           `derived` and `cautioned` there, the build does not)
  287  bind.capabilities[].source: "derived" -> "host_records"
    3  bind / 10 find / 16 read: the second record holds no call at this place   (the three cases not served)
```

So in every mixed case that both providers run, no Find's and no Read's answer differs between them. This table
is with the prototype's comparison of an `equal_to` across two versions. With the suite as the default branch has
it, three cells differ: `retired-behind-a-restart` reads F 2 on both providers, and
`shared-case-3-fresh-run-behind-a-hide` reads P 0, X 1, F 1 on the scripted provider
(`scripted-both.mixes: 156 cases, 150 pass, 6 fail`; `real.mixes: 156 cases, 148 pass, 5 fail, 3 not served`;
the finding `OUTSIDE-explore-equal-to-across-two-versions`; records in
`outside/h358/runs-with-the-default-branch-suite/`).

**B. Version 2's own directory**, 72 files, as it stands and with `[1]` in the place of `[2]` in every Bind
(`outside/h358/table-version-2-directory.tsv` holds the 72 rows):

```
                           as it stands                     restated under version 1
scripted-both              40 P, 32 n                       15 P, 6 n, 51 X
scripted-write             72 P                             21 P, 51 X
real build                 40 P, 32 n                       15 P, 6 n, 51 X
```

The real build's cell equals the scripted provider's (`both_versions`) in 72 rows of 72, both ways. Laid side by
side, `scripted-both.v2dir` (577 calls) against `real.v2dir` (577 calls) and `scripted-both.v2dir-as-1` (208)
against `real.v2dir-as-1` (208) differ in the three kinds of the capability list of a version 1 Bind named above
(23 and 38 Binds) and in nothing else. Every `n` is for want of an operation on `memory` (`write`, `capture`,
`select`, `summarize`, `edit`). The 51 `X` are the loader's refusals of a `reach`, an `end`, a `write` or a
`capture` that expects another word than a version 1 binding can answer, of a record of a principal's own, and of a
retention class; they are what version 2 adds, read from the other side. The five shared-case files there:

```
file                                              scripted-both  scripted-write  real build
shared-case-2-in-a-repository-under-a-scan-bound  P              P               P
shared-case-2-in-a-repository                     P              P               P
shared-case-2-second-harness-write                n:memory       P               n:memory     (`write`, #2079)
shared-case-3-fresh-run-behind-an-end             P              P               P
shared-case-3-transient-input                     P              P               P
```

**C. The three rules that the release's files hold under version 1 alone**, each as far as a prototype could
state it under a version 2 binding (the finding `OUTSIDE-explore-version-2-holds-no-stale-hide-caution`):

```
real-told.offer-1:              49 cases, 43 pass, 1 fail, 5 not served, bound {1}        the files as they stand
real-told.offer-2.first:        49 cases, 43 pass, 6 fail, 0 not served, bound {1, 2}     5 X and `hide` at step 8
scripted-both.cases-under-2:    4 cases, 4 pass, 0 fail, 0 not served, bound {1, 2}
scripted-1.cases-under-2:       4 cases, 0 pass, 4 fail, 0 not served, bound {1}          a provider of version 1 alone
real.cases-under-2:             4 cases, 0 pass, 0 fail, 4 not served, bound {1}          the lane's real build
real-told.cases-under-2:        4 cases, 3 pass, 1 fail, 0 not served, bound {1, 2}       `hide` at step 8
  hide-by-explicit_reject:      4 cases, 3 pass, 1 fail, 0 not served, bound {1, 2}       the same
  hide-by-quarantine:           4 cases, 3 pass, 1 fail, 0 not served, bound {1, 2}       the same
real-told.mixes:                156 cases, 152 pass, 4 fail, 0 not served, bound {1, 2}   3 X and `hide` [g=1 h=2] at step 6
scripted-lagging.cases-stale:   2 cases, 2 pass, 0 fail, 0 not served, bound {1, 2}
scripted-both.cases-stale:      2 cases, 0 pass, 2 fail, 0 not served, bound {1, 2}       step 5, no such source
real.cases-stale:               2 cases, 0 pass, 2 fail, 0 not served, bound {1, 2}       step 5, no derived state
scripted-both.cases-own:        1 cases, 1 pass, 0 fail, 0 not served, bound {1, 2}       a principal's own note
real.cases-own:                 1 cases, 0 pass, 0 fail, 1 not served, bound {1}          the lane's real build
real-told.cases-own:            1 cases, 1 pass, 0 fail, 0 not served, bound {1, 2}       and under the two other events
```

`real-told` is the real build behind the seat h335's device, which files a caution and a hide through the
product's commit route: the hide as `contradict`, and in the two runs named for them as `explicit_reject` and as
`quarantine`. `cases-under-2` are the four files of a hide and a caution restated under version 2 behind
a first Bind of version 1 (`outside/h358/cases/`); `cases-stale` is `shared-case-2-delayed-search` with `memory`
itself behind, under each version (`outside/h358/cases-stale/`); `scripted-lagging` is the scripted provider with
the prototype's mode `with_memory_from_derived_state`. `hide` fails on the real build at the same Find under both
versions, ahead of its hide, with `the answer holds 2 results, not 1` (the scan bound's count).

`cases-own` is a probe of the seat's own (`outside/h358/cases-own/`): under a version 2 binding a principal's own
note is served to that principal with the word of its caution, and behind a hide it is no result for that
principal and its key reads as an unwritten one, and another principal is told of neither. The scripted provider
and the told real build pass it and differ in no Find's and no Read's answer (11 calls each); the real build's
answers are one file byte for byte under each of the three hiding events. The device files the disposition on a
route opened in the owner's name: on a route of no principal the case fails at its caution, step 9, with
`the provider failed: a disposition: Object {"state": Object {"kind": String("invalid"), "reason": String("not_found")}}`,
since such a route does not find a principal's own record.

**D. The source of the newest product release** (`git tag --sort=-creatordate | head -1`: `eidnara-2026.12.29`,
`64398ec5b`, 836 commits behind the tip; a debug build of it made here, with that commit's own test seeder and a
development payload; its `eidnara-host` is `sha256: 2d24f5c4…f5b3`, and the report's `build` is the launcher's
`e05037e7…8265`; `outside/h358/run-release.sh`):

```
release-2026.12.29.offer-1:    49 cases, 40 pass, 0 fail, 9 not served, bound {1}, passed true, 11.9 s
release-2026.12.29.offer-2:    49 cases, 40 pass, 9 fail, 0 not served, bound {2}, passed false, 11.0 s
release-2026.12.29.offer-1-2:  49 cases, 40 pass, 9 fail, 0 not served, bound {2}, passed false, 11.0 s
release-2026.12.29.v2dir:      72 cases, 40 pass, 0 fail, 32 not served, bound {1, 2}, passed true, 31.4 s
release-2026.12.29.offer-1 (399 calls) against real.offer-1 (399 calls): 0 kinds of difference
release-2026.12.29.offer-2 (390 calls) against real.offer-2 (390 calls): 0 kinds of difference
release-2026.12.29.offer-1-2 (390 calls) against real.offer-1-2 (390 calls): 0 kinds of difference
release-2026.12.29.v2dir (577 calls) against real.v2dir (577 calls): 0 kinds of difference
scripted-both.offer-2 (390 calls) against release-2026.12.29.offer-2 (390 calls): 0 kinds of difference
```

The cases are the tip's (`efdde66b3`), version 2's directory among them. So the release's source and the tip answer
every written case of both directories alike, under each offer, in each member that the recorder keeps, and the
836 commits between them moved none. This is the source of the tag built in the lane's manner, and not the shipped
archive: no release build and no production payload ran.

**Tests that hold the table's two "for" results by themselves** (they run with no environment, on the branch):
`the_release_cases_pass_under_version_2_but_the_nine_that_name_a_source_of_version_1`,
`a_host_that_offers_both_versions_is_bound_at_the_highest_that_the_provider_serves` and, with a planted fault,
`a_provider_that_binds_the_first_version_offered_fails_under_the_offer_that_names_the_lower_first` in
`crates/portable-conformance/tests/outside_h358.rs` (0.8 s together), and
`the_release_cases_answer_under_version_2_as_under_version_1_and_as_on_the_scripted_provider` in
`crates/daemon/tests/portable_build/outside_h358.rs` (25.5 s: two real builds and the scripted provider).

**Limits.** As in part 1: one host, one commit, the lane's real build, one run a cell; the regenerated answers of
`real.offer-2` and `pinned.offer-1` were byte-equal to those of the first run an hour earlier. The times are one run
each on a host that ran nothing else of mine, and are no comparison.
