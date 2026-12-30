OUTSIDE explore: a case file cannot hold a fresh run of version 2 equal to an earlier run of version 1, since `equal_to` compares the provenance that version 2 adds

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h358 (explore, system; O4.4). Default branch at `efdde66b3`, host x86_64, branch
`eid-outside/eid-1/outside-h358-system`.

**What I saw.** Two harnesses of one workspace need not know the same version, and a host can be updated between a
run and the fresh run behind it: then the earlier binding is of version 1 and the later of version 2 on the same
build. I gave each gateway of each release case file its own version, in every mixed assignment (`mixes` in
`crates/portable-conformance/tests/outside_h358/mod.rs`): for a file whose Binds of version 1 stand on g gateways,
the 2^g - 2 cases in which some gateways offer `[2]` and the others keep `[1]`. Sixteen of the 49 files have two or
more gateways and give 156 such cases. With the suite as the default branch has it:

```
scripted-both.mixes: 156 cases, 150 pass, 6 fail, 0 not served, bound {1, 2}, passed false, 2.2 s
real.mixes:          156 cases, 148 pass, 5 fail, 3 not served, bound {1, 2}, passed false, 93.5 s
```

Three of the fails on each provider are the loader's refusal of a case that needs the cautioned source and whose
first Bind is of version 2 (the finding `OUTSIDE-explore-version-2-holds-no-stale-hide-caution`), and the real
build is not served three more for the same source. The others fail at a step, on both providers alike, with the
same line:

```
step 21  retired-behind-a-restart  [h358: g=2 h=1]   the answer differs from the answer of "without"
step 21  retired-behind-a-restart  [h358: g=1 h=2]   the answer differs from the answer of "without"
step 13  shared-case-3-fresh-run-behind-a-hide  [h358: run=1 fresh=2]   the answer differs from the answer of "without"
         (the scripted provider alone; the real build is not served this file)
```

The two answers that differ, as the recorder kept them on the real build in `retired-behind-a-restart` with `g=1
h=2` (the Find named `without` on the binding of version 1, then the Find of step 21 on the binding of version 2
behind a restart):

```
g  {"results":[{"key":"key#2","label":"inferred","revision":"revision#2","source":"memory"},
               {"key":"key#0","label":"inferred","revision":"revision#0","source":"memory"}],
    "sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
h  {"results":[{"key":"key#2","label":"inferred","provenance":{"scope":"workspace"},"revision":"revision#2","source":"memory"},
               {"key":"key#0","label":"inferred","provenance":{"scope":"workspace"},"revision":"revision#0","source":"memory"}],
    "sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
```

The records, their order, their revisions, their labels and the source's report are the same; the second holds the
`provenance` that a version 2 binding is sent and a version 1 binding is not (`FindResult::provenance`,
`crates/portable-contract/src/answer.rs:989`). No provider is at fault. The expectation is: `equal_to` holds the
whole answer body equal (`state.finds[earlier] != answer.body`, `crates/portable-conformance/src/suite.rs:1605`),
so between a binding of version 1 and one of version 2 it fails wherever a result of `memory` stands.

**Why it matters for O4.4.** Shared case 3 is a replay beside fresh work, and its files state "the fresh run finds
what the earlier run found" with `equal_to` across two gateways (`shared-case-3-fresh-run-behind-a-hide` step 13,
`retired-behind-a-restart` step 21). A file that makes the earlier run of version 1 and the fresh run of
version 2, the case of a host that was updated in between, cannot say so. Today no file joins two Finds across the
versions: every Bind of the release's directory states `[1]`, and of the eleven files of `fixtures-version-2` that
bind version 1 beside version 2, one joins two Reads of an unwritten key across them (`own-note`, step 18) and none
two Finds. The loader takes such a mixed file without a word, and the run fails it on a correct provider.

**A prototype of the smallest change.** In `suite.rs`, 33 lines on the seat's branch: the run remembers the version
of the binding that answered each named Find, and where an `equal_to` joins two Finds of bindings of two known,
different versions, it compares the two bodies without the results' `provenance`; within one version the
comparison is as before. With it:

```
scripted-both.mixes: 156 cases, 153 pass, 3 fail, 0 not served, bound {1, 2}
real.mixes:          156 cases, 150 pass, 3 fail, 3 not served, bound {1, 2}, 93.3 s
```

The three fails left on each are the loader's refusals named above. The conformance crate's and the contract
crate's own tests pass with the change and with the branch's other source changes (`cargo nextest run --profile ci
--locked -p portable-conformance -p portable-contract --all-features`: `593 tests run: 593 passed, 0 skipped`), and
the workspace's clippy run is clean. Another shape with the same effect: the loader refuses an `equal_to`
between two Finds whose bindings are of different versions, as it refuses other expectations that no answer can
meet, and a new word holds two answers equal in what both versions define.

On the real build that is told a caution and a hide (the seat h335's device), with the prototype's comparison:
`real-told.mixes: 156 cases, 152 pass, 4 fail, 0 not served, bound {1, 2}, 94.0 s`. There
`shared-case-3-fresh-run-behind-a-hide [h358: run=1 fresh=2]` passes: the earlier run of version 1 read the record,
the store hid it, and the fresh run of version 2 behind a restart finds what the earlier run found behind the hide.
The four fails are the three refusals and `hide [h358: g=1 h=2]` at step 6, the scan bound's count that table 2
names, on its binding of version 1.

**Limits.** The mixes are of versions 1 and 2 alone and of the release's directory alone. An `equal_to` of a Read
held across the versions wherever a mixed case has one: `retired-behind-a-restart` step 20, a `content` answer, whose
provenance reads alike under both versions for a record that the whole workspace reads, and the Reads of an unwritten
key in that file and in the two `shared-case-3-fresh-run-*` files. I did not look for a record of a
principal's own, which no file of the release's directory states. The records of the runs with the default branch's
suite stand in `outside/h358/runs-with-the-default-branch-suite/`.
