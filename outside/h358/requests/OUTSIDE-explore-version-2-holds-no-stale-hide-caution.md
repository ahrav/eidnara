OUTSIDE explore: under a version 2 binding no case file holds a delayed search, a hidden record or a caution, and two shared-case files are among the nine that have no form there

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h358 (explore, system; O4.4). Default branch at `efdde66b3`, host x86_64, branch
`eid-outside/eid-1/outside-h358-system`. The table stands in `OUTSIDE-explore-table-1` and `-table-2`.

**What I saw.** A host that knows both versions offers `[1, 2]`, and every build that serves both binds it at 2
(the real build of the tip did so in each of my runs; `docs/portable-contract.md:1360`). Under such a binding,
nine of the release's 49 case files cannot be stated, and the 72 files of `fixtures-version-2` state none of the
three rules that those nine hold. So for the binding that a host of version 2 gets, neither the scripted provider
nor a real build is held by any fixture to: a delayed search (`stale`, five files, `shared-case-2-delayed-search`
among them), a hidden record (three files, `shared-case-3-fresh-run-behind-a-hide` among them), a caution's label
(`label-cautioned`). The contract says of all three that they hold under version 2 ("What this document says with
no version, or of version 1, holds for version 2 too, unless a sentence on version 2 says otherwise", lines
15 to 17; of the 54 lines of the contract that name version 2, none takes freshness, a hiding mark or a label back).

**The runs.** `outside/h358/run-all.sh` on the seat's branch; each line is the run's own.

```
scripted-both.offer-1:       49 cases, 49 pass, 0 fail, 0 not served, bound {1}, passed true
scripted-both.offer-2:       49 cases, 40 pass, 9 fail, 0 not served, bound {2}, passed false
scripted-both.offer-1-2:     49 cases, 40 pass, 9 fail, 0 not served, bound {2}, passed false
real.offer-1:                49 cases, 40 pass, 0 fail, 9 not served, bound {1}, passed true
real.offer-2:                49 cases, 40 pass, 9 fail, 0 not served, bound {2}, passed false
real.offer-1-2:              49 cases, 40 pass, 9 fail, 0 not served, bound {2}, passed false
```

The nine fails are the same nine files on both providers, each refused by the loader's own check before a call is
sent (`Fail` with no step). Five read `step 3: a source the binding does not allow answers denied` (the step is 3,
3, 4, 5, 6): `find-stale`, `find-stale-corrected`, `find-stale-retired`, `find-stale-scan-bound`,
`shared-case-2-delayed-search`. Four read `the case needs "cautioned" of a build, and its first accepted Bind may
be of version 2, which lists `memory` and `host_records` alone`: `hide`, `host-records-beside-hidden`,
`label-cautioned`, `shared-case-3-fresh-run-behind-a-hide`.

What version 2's own directory states of the three rules, counted in files (`rg -c <word> <dir> | wc -l`):

```
                         fixtures (49)   fixtures-version-2 (72)
"behind"                 5               0
stale                    5               0
"hide"                   3               0
"caution"                1               0
outdated|disputed        1               0
"label" or "labels"      2               1    (the word `inferred` alone, `capture-of-an-alias-binding`)
```

**Where it stands.** Under version 2 "no build adds a further source by name, since every source name but
`memory` and `host_records` is the host's" (`docs/portable-contract.md:1365`). The release's files reach the three
rules through two source names of the scripted provider's own, `derived` and `cautioned`, which a version 2 Bind
answer does not list (`ScriptedProvider::both_versions`, `crates/portable-conformance/src/scripted.rs:199`; the
loader's rule at `src/case.rs:195`, "a case that needs another source binds version 1 first", and its two refusals
at `src/case.rs:1398` and `:2242`). The scripted provider puts a source behind only where it is named `derived`
(`src/scripted.rs:530` and `:841`): a `{"store": {"behind": {"source": "memory"}}}`, which the loader takes, fails
at its step with `the provider failed: "memory" is no source this provider serves from derived state`.
The gateway library's own tests of the cautions and of the hiding events, against a fixture daemon, bind version 1
as well (`crates/daemon/tests/portable_gateway/label.rs:131`, `bind_request("b-1", &[1], workspace, "p-1")`); I did
not read every other test of that directory for a version 2 binding beside a mark.

**What a prototype shows can be stated today, and what cannot.**

1. *A hidden record and a caution: a form exists.* A case whose first Bind is of version 1 is classed by that
   Bind, and its later Binds may be of version 2. With one Bind of version 1, closed at once, put ahead of each
   case's first Bind (`behind_a_first_bind_of_version_1` in `crates/portable-conformance/tests/outside_h358/mod.rs`)
   the four files pass under version 2 on the scripted provider:
   `scripted-both.offer-2.first: 49 cases, 44 pass, 5 fail, 0 not served, bound {1, 2}`. They stand as four case
   files in `outside/h358/cases/` (`<name>-under-version-2.json`), which the loader takes as they are:
   `scripted-both.cases-under-2: 4 cases, 4 pass, 0 fail, 0 not served, bound {1, 2}, passed true`.
2. *The real build under version 2, told a caution and a hide.* The lane's real build is sent neither statement
   (`real.cases-under-2: 4 cases, 0 pass, 0 fail, 4 not served, bound {1}`), which #2512 has in work for version 1.
   With the device of the seat h335 taken into this branch (a disposition through the product's commit route,
   `mark_stale`, `mark_disputed`, `contradict`; a Bind answer of version 1 that lists the cautioned source), the
   real build's version 2 binding holds three of the four:
   `real-told.cases-under-2: 4 cases, 3 pass, 1 fail, 0 not served, bound {1, 2}`, and the same three with the
   hide filed as `explicit_reject` and as `quarantine`, the product's two other hiding events. The fourth, `hide`, fails at
   step 8 with `the answer holds 2 results, not 1`, a Find ahead of the hide under a scan bound of 2; the unchanged
   file fails the same way at its step 6 under version 1 (`real-told.offer-1: 49 cases, 43 pass, 1 fail, 5 not
   served`), so it is no matter of the version: the gateway counts toward the bound the rows that hold a term and
   the scripted provider every row, as `Case::scan_bound` says. Laid side by side, the real build's answers
   under version 1 and under version 2, both behind a first Bind and both told, differ in the answer's `version`,
   a capability's `retention`, the device's own capability and a result's `provenance`, and in no label, no
   result's presence and no Read's outcome (465 calls against 460).
3. *A delayed search: no form without a change.* A version 2 binding names no source of the provider's own but
   `memory` and `host_records`, so the one form is `memory` itself behind its records. A mode of 21 lines in
   `src/scripted.rs` (`ScriptedProvider::with_memory_from_derived_state`: the source that lags is a field in
   the place of the constant in two conditions) serves it, and `shared-case-2-delayed-search` restated so
   (`outside/h358/cases-stale/`, its last Find left out, since `memory` has no second source to stand beside)
   passes under both versions: `scripted-lagging.cases-stale: 2 cases, 2 pass, 0 fail, 0 not served, bound {1, 2}`.
   Under version 2 its three Finds behind the correction answer `"freshness":"stale"` with the record at the
   revision it stood at, the Read of that pair answers `{"key":"key#0","outcome":"changed","revision":"revision#1"}`
   and the pair it names reads `The orchard pump runs at dusk`. Without the mode both fail at step 5 with the
   line quoted above. The real build fails the same files at step 5 with `the provider failed: the build serves
   no derived state`: no capability says that a provider's `memory` is served from derived state, so such a case
   reads as failed, not as not served, on a provider that answers from its records.
4. *A principal's own note, which version 2 alone has.* One more file, written by hand
   (`outside/h358/cases-own/`): under a version 2 binding a principal's own note is served to that principal with
   its caution's word, and behind a hide it is no result and its key reads as an unwritten one; another principal
   is told of neither. The scripted provider and the told real build pass it and answer its Finds and Reads alike
   (`scripted-both.cases-own` and `real-told.cases-own`: `1 cases, 1 pass`, 11 calls each), under each of the three
   hiding events. So where the newest read path of the build meets the marks of the store, the two providers agree,
   and no file of either directory says so.

**For O4.4, case by case.** Of the eleven shared-case files, the statement "a scripted provider and the real build
both run" reads as follows once the binding is of version 2, which is what a host that offers both versions gets:

- `shared-case-2-in-a-repository-shared-record`, `shared-case-2-outside-a-repository`,
  `shared-case-3-fresh-run-behind-a-retirement`, `shared-case-3-replay-and-fresh-work` (version 1's files): both
  providers pass them under version 2 as under version 1 (table 1, columns B2 and R2).
- `shared-case-2-delayed-search`: not met. Neither provider runs it under version 2, and no file can state it
  there until a provider's `memory` can be put behind. Under version 1 the scripted provider runs it alone.
- `shared-case-3-fresh-run-behind-a-hide`: not met as the files stand. Under version 2 it has a form (item 1), which
  the scripted provider passes and which the real build passes once it is told the hide (item 2, #2512's ground).
- The five files of `fixtures-version-2`: they bind version 2 already; `real.v2dir` and `scripted-both.v2dir` pass
  the same four, and neither is served `shared-case-2-second-harness-write`, for want of `write` on `memory`, which
  #2079 has in work (table 2).

**What I would change**, smallest first.

1. Put the four files of `outside/h358/cases/` into `fixtures-version-2` (or their steps into files written by hand
   there): they hold a version 2 binding to a hidden record and to a caution, pass on the scripted provider today, and
   are not served by the lane's real build until #2512 lands, like their version 1 originals.
2. Say in the page of #2296, beside "The row of the delayed search names the version that its file binds, version
   1 alone", that the row of the hidden record is of version 1 alone too, and that under version 2 neither has a
   file.
3. Decide in the contract whether a provider's `memory` may answer `stale` under version 2. If it may, the
   scripted provider needs the mode of item 3 (21 lines here) and the suite a way to class a provider that
   answers from its records as not served by such a case; then the delayed search has a file under version 2.
   If it may not, a sentence on version 2 should say so, since today the first paragraph gives a host `stale`
   under version 2 and nothing can show it.

**Limits.** One host, one commit, the lane's real build (debug, development payload, test seeder). The hide and the
caution reached the real build through h335's device, which is a prototype and not the product's seeding mode. The
four restated files are a mechanical restatement; their names open with what was done to them. I did not run them
through a client or a program, which carry version 1 alone until #2494. What a later change to the nine files or to
the check does to these counts is not established.
