OUTSIDE explore: an idea with its measured comparison: the contract version as a parameter of the run, so that one case directory is run under each version a provider binds and each result names one

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h358 (explore, system; O4.4). Default branch at `efdde66b3`, host x86_64, 96 cores, branch
`eid-outside/eid-1/outside-h358-system` at `4000d3680`. Tables: `OUTSIDE-explore-table-1`, `-table-2`.

**What the built system suggests.** A case file states the version in each Bind, so the version is a property of
the file: 98 of the 103 Binds of the release's directory state `[1]`, and the same acceptance case is written a
second time for version 2 (`shared-case-2-in-a-repository-shared-record` in `fixtures`, `shared-case-2-in-a-repository`
in `fixtures-version-2`). Both providers of the tip bind both versions, and a host that offers `[1, 2]` is bound at
2 there and at 1 on the pinned build. The version can be a parameter of the run: one function restates the loaded
cases under an offer (`offering`, 21 lines, `crates/portable-conformance/tests/outside_h358/mod.rs`), a lane runs the
directory once for each version that its provider binds, and each report then names one bound version.

**The measured comparison**, tip against prototype, on this host; every count is of `outside/h358/run-all.sh`.

| | the tip's lanes | with the version as a parameter |
|---|---|---|
| release files run under a version 2 binding, scripted provider | 0 of 49 | 40 pass; 9 have no form (44 behind a first Bind of version 1) |
| release files run under a version 2 binding, real build | 0 of 49 | 40 pass; 9 have no form |
| answers of the two providers compared under version 2 on written cases of the release | none | 390 calls, 0 kinds of difference |
| a real build's version 2 answers against its version 1 answers, same cases | none | 390 against 399 calls: `version`, `retention`, `provenance` and nothing else |
| the pinned build under the offer of a host of both versions | not run | 381 answers of 381 as under `[1]` |
| the source of the newest product release (`eidnara-2026.12.29`) under version 2 | not run | 40 pass; 390 answers of 390 as the tip gives them |
| mixed versions on the gateways of one case | 11 files of `fixtures-version-2`, written by hand | 156 cases of 16 files, generated: 150 run alike on both providers |
| what one more offer costs a lane | | 0.3 s scripted; 11.2 s real build (12.1 s as the files stand); 9.3 s pinned build |
| the four tests that hold this by themselves | | 0.8 s (three, scripted) and 25.5 s (one, two real builds) |

What the tip has in this place: the lane of generated sequences draws `[2, 1]` for 2 Binds in 20 and `[1]` for 16
(`crates/daemon/tests/portable_gateway/sequences.rs:413`), over 24 sequences, and holds the two providers to each
other with no expectation; `fixtures-version-2` states version 2's own additions. Neither holds a version 2 binding
to what the release's files expect of version 1, which is the contract's first rule for version 2 ("What this
document says with no version, or of version 1, holds for version 2 too, unless a sentence on version 2 says
otherwise").

**What it found on its first run.** Nothing against a provider: under version 2 both providers pass the same 40
files and answer them alike. It found three things about the fixtures: nine files with no form under version 2 and
no fixture of their rules there (`OUTSIDE-explore-version-2-holds-no-stale-hide-caution`); an `equal_to` that
cannot hold across two versions (`OUTSIDE-explore-equal-to-across-two-versions`); and that the scripted provider
which lists `memory` alone answers 381 calls of 381 as the pinned build does, which no lane states.

**What it would catch.** A provider whose version 2 binding ranks, labels, cuts or reports a case of the release
otherwise than its version 1 binding: the real-build test compares every answer. A provider that binds the first
version offered and not the highest: planted in `BindsTheFirstOffered`, it fails 39 of the 49 restated cases under
`[1, 2]` (38 with `the binding's version 1 is not the expected one`) and passes the files as they stand, which
state one version each. Version 2's read path is the build's newest (a page of a version 2 Find "can pass over
entries of the whole store", `docs/portable-contract.md`, "What the default branch's build serves"), and the
release's 49 files are the widest written statement of what a Find and a Read answer.

**What a joint result names of it.** The report of a run whose every binding was of version 2 opens

```
"contract_version": 1,
"bound_versions": [2],
"build": "50726aa52fd4ddc3011185ef82c9e49e9c2ec8494f7405022c2ff57f078d9608",
"host_revision": "outside-h358",
```

(`outside/h358/runs/real.offer-2.report.json`). `contract_version` is "the version of the contract that the release
states, whatever versions the run bound" (`suite.rs:61`), as the README says; the version that the cases ran under
stands in `bound_versions`. Behind a first Bind of version 1 it reads `[1, 2]`, and the report does not say which
steps ran under which. A run that takes the offer as its parameter can name it: one report an offer, each with the
offer beside the versions bound.

**What the idea must not do.** Change a published case file (the restatement is in memory, and the four files it
wrote stand outside both directories). Count a restated case that the loader refuses as a failure of the provider
(the nine are `Fail` with no step today; #2495 has the neighbouring class in work). Stand in for version 2's own
files: a restated case holds version 1's rules under version 2, and none of what version 2 adds. Run through a
client or a program before those roads carry version 2 (`through_client.rs:749`: "the provider bound version
{version}, and the far end of a client speaks version 1 alone"; #2494).

**Limits.** One host, one commit, the lane's real build (debug, development payload, test seeder), one run a cell
with the repeats that table 1 names; the times are single runs. The recorder compares what the conformance crate's
decoding keeps of an answer and names a provider's chosen values by the order of their first sighting, so it would
miss a difference that changes no decoded member. A ticket of this would be a lane of the conformance crate and of
the daemon's real-build tests and no line of the product.

**An addition the measurement suggested: one digest that says "both ran, and alike".** The recorder's file of a
run (one line a call, the answer as the conformance crate decodes it, a provider's chosen values named by the order
of their first sighting) came out equal byte for byte wherever two providers answered alike, so one SHA-256 says
it (`outside/h358/answers.sha256`, `sha256sum` of each run's `answers.jsonl`):

```
a21d28ad7c252c2861c4b0938627c1a00a9f8b7bac66a3cbf90c0c036cc07e94  scripted-both.offer-2        (390 calls)
a21d28ad7c252c2861c4b0938627c1a00a9f8b7bac66a3cbf90c0c036cc07e94  real.offer-2                 the tip's real build
a21d28ad7c252c2861c4b0938627c1a00a9f8b7bac66a3cbf90c0c036cc07e94  real.offer-1-2, real.offer-2-1
a21d28ad7c252c2861c4b0938627c1a00a9f8b7bac66a3cbf90c0c036cc07e94  release-2026.12.29.offer-2   the newest product release's source
ddc8c9d899d1490c95c6537626dc8db21a0c545b8a29f7d55fd9d451c7beb793  pinned.offer-1, .offer-1-2, .offer-2-1   (381 calls)
ddc8c9d899d1490c95c6537626dc8db21a0c545b8a29f7d55fd9d451c7beb793  scripted-memory-1.offer-1    the scripted provider that lists `memory` alone
8632591d2d6cf960a296dab977782cbaa2d0a136f56ed134bf96a9696d447320  real.offer-1, release-2026.12.29.offer-1   (399 calls)
67b1cd900466d2b82ea064542778dd93a728003b53f51a0723cb23f32fc4ce66  real.v2dir, release-2026.12.29.v2dir       (577 calls)
```

O4.4 has each joint result name three things; none of them says that the scripted provider and the real build
answered the same. A fourth member, the digest of the answers so recorded, would: two joint results of one case set
and one offer that hold the same digest are the statement "both ran" in one line, and a result whose digest moved
between two builds points at an answer that changed. The prototype writes such a record beside each report
(`outside/h358/runs/*.joint.json`: the report's three names, the offer, the counts, and for `real.offer-2`
`"answers": {"calls": 390, "sha256": "a21d28ad…7e94"}`). The tip's lanes hold the two providers to each other in one
test process (`sequences::run`) and keep nothing of it; the suite's `Report` holds results and no answer. What the
digest must not be read as: the bytes of the wire (it is of the decoded answer), or equality where a case was not
served by one of the two (the scripted provider of both versions lists `derived` and `cautioned` under version 1, so
`scripted-both.offer-1` and `real.offer-1` differ, 478 calls against 399).
