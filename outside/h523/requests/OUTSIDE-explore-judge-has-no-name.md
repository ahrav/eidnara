OUTSIDE explore: one real build, one case set, two verdicts: the judge of a joint result is named nowhere

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h523 (explore, fields), host x86_64, for the source's statement O4.4. This is the real build's side of my first finding (`OUTSIDE-explore-scripted-half-has-no-name.md`). Default branch read at `c3d6bb2bfd`; branch `eid-outside/eid-1/outside-h523-fields`. Records: `~/research/outside/probe-dev/`, `probe-build/`, `tables/dev.tsv`, `tables/build.tsv`, `probe-dev.sh`, `probe-build.sh`. No run asked a model.

**What I did.** One real build stood still and the suite changed under it. The build is the checkout's own `eidnara-host` at the tip (`target/debug/eidnara-host`, SHA-256 `e370dfeb627c44bdae0b8f880ccdccaf56d58a8b6f3d6f4f618445fc7e322072`, copied once into the scratch directory), behind the launcher that the daemon crate's own lane writes (`seeding_launcher` of `crates/daemon/tests/support/gateway_process.rs`, the same text, with the development payload of `Build::new`; the launcher's SHA-256 is `a93cc15ebf1211cf647d4d884d79b0dd174c3d4d1e35f7190f83b3711d4cface`). For each of 18 states of the verdict-making sources (the tag `contract-release-1`, the tag `eidnara-2026.12.29`, fifteen states of 29 December to 1 January, the tip) I took that commit's crates with `git archive`, built a runner of 42 lines against them (`BuildProvider::new` with that launcher, `run_dir`, host revision `h523-host`), checked that the binary was that commit's, and ran three fixed directories, each under a data root and a configuration directory of its own in the scratch directory. 18 of 18 built; every daemon read `stopped` behind its run.

**What I saw.** One row a distinct verdict; the first column counts suites.

```
the tip's build on the tip's fixtures-version-2 (87 files, case_set ec8a1d51...)
 5  passed  82 pass, 0 fail, 5 not served    suites of fc15120e6d (1 January 01:32 UTC) to the tip
 3  FAILED  74 pass, 8 fail, 5 not served    suites of 4f9459afa6, f62d7a779f, dce77f7b4d (31 December 18:22 UTC to 1 January 01:32 UTC)
10  the loader refuses the directory         older suites

the tip's build on release 1's own 37 files (tag contract-release-1, case_set b7868bfb...)
17  passed  31 pass, 0 fail, 6 not served    suites of the tag eidnara-2026.12.29 to the tip
 1  FAILED   1 pass, 36 fail, 0 not served   the suite of the tag contract-release-1

the tip's build on the tip's fixtures (51 files, case_set 22d2ce6d...)
13  passed  42 pass, 0 fail, 9 not served    every suite that loads the directory
 5  the loader refuses the directory
```

**The pair under six equal names.** `diff` of the two reports with `cases`, `passed`, `not_served`, `listed_but_not_served`, `passed_over` and `answered_in_place` taken out prints nothing:

```
suite of dce77f7b4d (#2659, 1 January 00:14 UTC):
{"contract_version":1,"bound_versions":[1,2],"build":"a93cc15ebf1211cf647d4d884d79b0dd174c3d4d1e35f7190f83b3711d4cface","program":null,"host_revision":"h523-host","case_set":{"count":87,"digest":"ec8a1d51d53a583d1a83e6df06b9834d71ae6be391a3eb26b13a83b26dd4c4c1"},"passed":false,"cases":87,"pass":74,"fail":8,"not_served":5}
suite of fc15120e6d (#2466, 1 January 01:32 UTC):
{"contract_version":1,"bound_versions":[1,2],"build":"a93cc15ebf1211cf647d4d884d79b0dd174c3d4d1e35f7190f83b3711d4cface","program":null,"host_revision":"h523-host","case_set":{"count":87,"digest":"ec8a1d51d53a583d1a83e6df06b9834d71ae6be391a3eb26b13a83b26dd4c4c1"},"passed":true,"cases":87,"pass":82,"fail":0,"not_served":5}
```

Each of the eight failures reads `the provider failed: portable_conformance::build_provider::BuildProvider stands in for no model` (steps 4 to 13 of eight `capture` files): the build lists `capture`, so the older suite runs the case, and its own provider cannot play the host's part in it. The fault is the judge's, the build is the same program, and the report says `passed: false` under the same names as the passing one. The three failing runs have one digest of verdicts (`5a0b8a6fe6c0`) and the five passing ones another (`c99a821879b6`), so load on this host made neither. (`program` is `null` in both because my runner named none; the lane's `name_program` would put `e370dfeb...` into both.)

**The pair on release 1's own files.** The suite of the only published contract release, on the tip's build and on the release's own 37 files: 36 of 37 fail, each with `the provider failed: the gateway's answer holds what its decoding does not keep`; the one that passes is `a host that offers only versions the provider does not serve gets no binding`. The suites from `eidnara-2026.12.29` on pass 31 and leave 6 not served, which is the release's own figure. The two reports are equal in `contract_version` (1), `build` and `host_revision`; the tag's report has no further member that says what ran. The README says of this "The conformance crate at the tag is for the pinned build: it refuses a Bind answer that holds a word it does not know, such as `capture`. For a later build take the crate of that build's commit." The run agrees with that sentence and puts a figure to it; what the run adds is that the result itself cannot show which crate was taken.

**What holds (for the statement).** Where the case directory and the build are no newer than the suite, I found no second verdict. The tip's `fixtures` gave one verdict under all 13 suites that load it. The published host package of `eidnara-2026.12.29` (taken with `gh release download`, `eidnara-host-linux-x64-gnu-0.1.0.tgz: OK` against the page's `SHA256SUMS`, started as the README's block starts the pinned build, its `eidnara-host` `4e85fc7e31a70feb5dcedda743a9b11b22f9b0e00392275be4ace92c7ddeb53d`) gave one verdict a directory under every suite that loads the directory: release 1's 37 files 31 pass and 6 not served, also under the suite of the tag `contract-release-1`; its own tag's `fixtures` 35 and 7; its own tag's `fixtures-version-2` 33 and 16. The count of suites for each is in the result table.

**The four cells together.**

| | a frozen case set | the draft's directory of the tip |
| --- | --- | --- |
| scripted provider | one verdict on all 52 states that load release 1's files | two verdicts among 7 states, six names equal (first finding) |
| real build | the release's package: one verdict; the tip's build: two (the tag's suite against all later ones) | two verdicts among 8 states, six names equal |

**The idea, from protocol conformance testing.** The OSI conformance methodology (ISO/IEC 9646, as I know it; no page was read on this host) has a test report name four things beside the client: the implementation under test, the protocol's version, the abstract test suite, and the means of testing, that is the test system that ran the suite and gave the verdicts. O4.4 names the first two and the host; `case_set` (on the default branch) names the third; the fourth has no name. A verdict is a function of all of them, and the runs above vary the fourth alone.

**With the prototype's member** (`Report::suite`, `382ed5601f`) the two reports of each pair differ in one named member. The digest that the member would hold at each commit, by the shell line of the first finding run over that commit's sources (`tables/history.tsv`): `contract-release-1` `0b3565bf4c6b6cbb...`, `eidnara-2026.12.29` `af0498521d200122...`, `dce77f7b4d` `b2ab3c3a4ba0408f...`, `fc15120e6d` `1f28aefb895da091...`, the tip `63bbd5da18f08d90...`.

**What I would change.** Nothing beyond the first finding's three steps; this finding is the second reason for the first step. One word of a document: where the README says of a report "three of its members name what ran", a reader takes the members for the whole of what ran; with the member, the sentence is true of the judge too.

**Limits.** One build a regime (the tip's development build; the release's package), one host revision, 18 suites on the tip's build, no client between the suite and the build. Of older builds under newer suites I ran two, the release's package and the pinned build of release 1 (part 2 of the table), and no build between 29 December and the tip; no run on a real build went through `ThroughClient` or `ThroughProgram`.
