OUTSIDE explore: the result table, part 1 of 2: the release's 49 case files under each offer of versions, on four providers

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h358 (explore, system; the source's statement O4.4). Host x86_64 (`uname -m`), 96 cores. Default branch at
`efdde66b3`; the seat's branch `eid-outside/eid-1/outside-h358-system` (the records are of its commit `4000d3680`) holds the
prototype, the scripts and the records. A correction to the bet: the release's directory holds 49 case files, not 51
(my first count took the two dot entries of a listing), and 98 of its 103 Binds state `[1]`, not 97; the bet's file
now says both.

**What ran.** Of the 103 Binds of the 49 files of `crates/portable-conformance/fixtures`, 98 state `"versions": [1]`;
the five others offer `[9]`, `[9, 4]` or `[9, 1, 4]`. The prototype restates the loaded cases in memory: `offering` puts
another offer in the place of version 1 in each Bind and states the version that the contract's rule gives ("a build
that serves both binds the highest version that both lists hold"); `behind_a_first_bind_of_version_1` puts one Bind
of version 1, closed at once, ahead of a case's first Bind. Each run is `portable_conformance::run` on the whole
set behind a recorder that keeps every answer. Commands, from the root of a checkout of the seat's branch:

```
cargo test --locked -p portable-conformance --test outside_h358 --no-run
cargo test --workspace --all-features --locked --test portable_build --no-run
cargo build --locked --workspace --all-features --example test_seeder
outside/h358/run-all.sh <out dir> <scratch dir>        # 7 min 57 s here; one line a run, as in outside/h358/run-all.log
outside/h358/table.sh <out dir> crates/portable-conformance/fixtures <run>...
```

**The providers.** A: `ScriptedProvider::new()`, version 1 alone. B: `ScriptedProvider::both_versions()`. P: the
pinned build of release 1 (`release/contract-build-linux-x64-gnu.tar.xz.b32`, build `560a3d1a…5b13`), its own
seeding mode, a configuration directory of the run's own. R: a real build of `efdde66b3` as the lane
`crates/daemon/tests/portable_build.rs` starts it (debug profile, development payload, the test seeder; the
report's `build` is the launcher's `50726aa5…9608`), with a configuration directory of the run's own.

**The columns.** The letter is the provider; `1`, `2`, `12` the offer `[1]` (the files as published, the control),
`[2]`, `[1, 2]`; `f` behind a first Bind of version 1. **The cells.** `P` pass. `n:d`, `n:c`, `n:h` not served, for
want of Find on `derived`, on `cautioned`, on `host_records`. `X` the loader's own check refuses the restated case
(`Fail` with no step), so no call of it is sent. `F<n>` fail at step n from 0.

```
file                                         A1   A12  B1   B2   B12  B2f   P1    P12   P2    R1    R2   R12  R2f
authority                                    P    P    P    P    P    P     P     P     F7    P     P    P    P
behind-the-end                               P    P    P    P    P    P     P     P     F2    P     P    P    P
bind-accepted                                P    P    P    P    P    P     P     P     F2    P     P    P    P
bind-second                                  P    P    P    P    P    P     P     P     F3    P     P    P    P
bind-unknown-version                         P    P    P    P    P    P     P     P     P     P     P    P    P
changed-after-two-corrections                P    P    P    P    P    P     P     P     F4    P     P    P    P
denied                                       P    P    P    P    P    P     P     P     F4    P     P    P    P
find-expiry                                  P    P    P    P    P    P     P     P     F6    P     P    P    P
find-limit                                   P    P    P    P    P    P     P     P     F7    P     P    P    P
find-matched-text                            P    P    P    P    P    P     P     P     F6    P     P    P    P
find-no-match                                P    P    P    P    P    P     P     P     F3    P     P    P    P
find-no-term                                 P    P    P    P    P    P     P     P     F2    P     P    P    P
find-prefix                                  P    P    P    P    P    P     P     P     F7    P     P    P    P
find-scan-bound-lifted                       P    P    P    P    P    P     P     P     F7    P     P    P    P
find-scan-bound-visible                      P    P    P    P    P    P     P     P     F9    P     P    P    P
find-scan-bound                              P    P    P    P    P    P     P     P     F7    P     P    P    P
find-stale-corrected                         P    P    P    X    X    X     n:d   n:d   X     n:d   X    X    X
find-stale-retired                           P    P    P    X    X    X     n:d   n:d   X     n:d   X    X    X
find-stale-scan-bound                        P    P    P    X    X    X     n:d   n:d   X     n:d   X    X    X
find-stale                                   P    P    P    X    X    X     n:d   n:d   X     n:d   X    X    X
find-term-ranks-ahead                        P    P    P    P    P    P     P     P     F4    P     P    P    P
hide                                         P    P    P    X    X    P     n:c   n:c   X     n:c   X    X    n:c
host-records-behind-a-restart                P    P    P    P    P    P     n:h   n:h   F1    P     P    P    P
host-records-beside-hidden                   P    P    P    X    X    P     n:h   n:h   X     n:c   X    X    n:c
host-records-beside-memory                   P    P    P    P    P    P     n:h   n:h   F3    P     P    P    P
host-records-withheld                        P    P    P    P    P    P     n:h   n:h   F2    P     P    P    P
identity-project                             P    P    P    P    P    P     P     P     F4    P     P    P    P
label-cautioned                              P    P    P    X    X    P     n:c   n:c   X     n:c   X    X    n:c
label-inferred                               P    P    P    P    P    P     P     P     F2    P     P    P    P
out-of-range                                 P    P    P    P    P    P     P     P     F2    P     P    P    P
pair-equal-directories                       P    P    P    P    P    P     P     P     F4    P     P    P    P
pair-no-directory                            P    P    P    P    P    P     P     P     F4    P     P    P    P
pair-one-mapped                              P    P    P    P    P    P     P     P     F4    P     P    P    P
read-changed                                 P    P    P    P    P    P     P     P     F2    P     P    P    P
read-missing                                 P    P    P    P    P    P     P     P     F3    P     P    P    P
read-out-of-bounds                           P    P    P    P    P    P     P     P     F4    P     P    P    P
read-restart                                 P    P    P    P    P    P     P     P     F2    P     P    P    P
rebind-to-another-workspace                  P    P    P    P    P    P     P     P     F4    P     P    P    P
retired-behind-a-restart                     P    P    P    P    P    P     P     P     F4    P     P    P    P
round-trip                                   P    P    P    P    P    P     P     P     F2    P     P    P    P
shared-case-2-delayed-search                 P    P    P    X    X    X     n:d   n:d   X     n:d   X    X    X
shared-case-2-in-a-repository-shared-record  P    P    P    P    P    P     P     P     F3    P     P    P    P
shared-case-2-outside-a-repository           P    P    P    P    P    P     P     P     F3    P     P    P    P
shared-case-3-fresh-run-behind-a-hide        P    P    P    X    X    P     n:c   n:c   X     n:c   X    X    n:c
shared-case-3-fresh-run-behind-a-retirement  P    P    P    P    P    P     P     P     F2    P     P    P    P
shared-case-3-replay-and-fresh-work          P    P    P    P    P    P     P     P     F2    P     P    P    P
unavailable                                  P    P    P    P    P    P     P     P     F2    P     P    P    P
workspaces-that-read-alike                   P    P    P    P    P    P     P     P     F4    P     P    P    P
writers                                      P    P    P    P    P    P     P     P     F3    P     P    P    P
```

**Counts, as the runs printed them** (`outside/h358/run-all.log` holds each line whole):

```
A1  scripted-1.offer-1:       49 cases, 49 pass, 0 fail, 0 not served, bound {1}, passed true
A12 scripted-1.offer-1-2:     49 cases, 49 pass, 0 fail, 0 not served, bound {1}, passed true
B1  scripted-both.offer-1:    49 cases, 49 pass, 0 fail, 0 not served, bound {1}, passed true
B2  scripted-both.offer-2:    49 cases, 40 pass, 9 fail, 0 not served, bound {2}, passed false
B12 scripted-both.offer-1-2:  49 cases, 40 pass, 9 fail, 0 not served, bound {2}, passed false
B2f scripted-both.offer-2.first: 49 cases, 44 pass, 5 fail, 0 not served, bound {1, 2}, passed false
P1  pinned.offer-1:           49 cases, 37 pass, 0 fail, 12 not served, bound {1}, passed true, 9.1 s
P12 pinned.offer-1-2:         49 cases, 37 pass, 0 fail, 12 not served, bound {1}, passed true, 9.3 s
P2  pinned.offer-2:           49 cases, 1 pass, 48 fail, 0 not served, bound {}, passed false, 2.4 s
R1  real.offer-1:             49 cases, 40 pass, 0 fail, 9 not served, bound {1}, passed true, 12.1 s
R2  real.offer-2:             49 cases, 40 pass, 9 fail, 0 not served, bound {2}, passed false, 11.2 s
R12 real.offer-1-2:           49 cases, 40 pass, 9 fail, 0 not served, bound {2}, passed false, 11.2 s
R2f real.offer-2.first:       49 cases, 40 pass, 5 fail, 4 not served, bound {1, 2}, passed false, 12.5 s
```

The offer `[2, 1]` gave each provider the counts of `[1, 2]`. Every `fail` of B and R is an `X`. The two reasons
of an `X`, word for word: five files, `step 3: a source the binding does not allow answers denied` (the step is 3,
3, 4, 5 or 6, and 5 to 8 behind a first Bind); four files, `the case needs "cautioned" of a build, and its first
accepted Bind may be of version 2, which lists `memory` and `host_records` alone`. On the pinned build under `[2]`
the other 39 fails read `expected Bound { version: Some(2), retention: {}, unsupported: [] }, it is
UnsupportedVersion`, each at the case's first Bind; `bind-unknown-version` passes, since it expects that refusal.

**The answers, laid side by side** (`outside/h358/diff.sh`; a provider's chosen values, handles, keys, workspace
identities and the revisions of its own records, are named by the order of their first sighting; the request id is
left out; `outside/h358/diffs.txt` holds the output):

```
real.offer-1 (399 calls) against real.offer-2 (390 calls): 5 kinds of difference
   76  bind.version: 1 -> 2
   76  bind.capabilities[].retention: absent -> "durable"
   76  bind.capabilities[].retention: absent -> "transient"
  297  find.results[].provenance: absent -> {...}
    9  bind: the second record holds no call at this place        (the nine files of an X)
scripted-both.offer-2 (390 calls) against real.offer-2 (390 calls): 0 kinds of difference
real.offer-2 (390 calls) against real.offer-1-2 (390 calls): 0 kinds of difference
real.offer-2 (390 calls) against real.offer-2-1 (390 calls): 0 kinds of difference
pinned.offer-1 (381 calls) against pinned.offer-1-2 (381 calls): 0 kinds of difference
pinned.offer-1 (381 calls) against pinned.offer-2-1 (381 calls): 0 kinds of difference
pinned.offer-1 (381 calls) against scripted-memory-1.offer-1 (381 calls): 0 kinds of difference
```

`scripted-memory-1` is `ScriptedProvider::memory_only()`, the provider that lists what the pinned build lists.

**The same build against itself.** `real.offer-2` four times, each on a daemon and a data root of its own: the
four files of recorded answers are equal byte for byte (`cmp`), 390 lines each, and the four lists of results are
equal. `scripted-both.offer-2` four times: equal byte for byte. The whole table twice, the second time behind a
rebuild of every crate of the workspace: the recorded answers of 77 runs of 77 are equal byte for byte, and each
case's result is the same. The comparison here is of answers and counts, not
of times; the times above are one run each and are no claim.

**What the table shows.**

- For O4.4: 40 of the 49 release files, four of the six shared-case files of version 1 among them, pass under a
  version 2 binding on the scripted provider and on the real build alike, and under `[2]` the two providers answer
  390 calls of 390 alike in every recorded member. A version 2 binding of the real build answers those files as
  its version 1 binding does but for three places, each of which a sentence on version 2 gives: the answer's
  `version`, a capability's `retention`, a result's `provenance`.
- For the contract's sentence "a build that serves both binds the highest version that both lists hold": a host
  that offers `[1, 2]` or `[2, 1]` is bound at 1 by the pinned build, with 381 answers of 381 as under `[1]`,
  and at 2 by the real build of the tip, with 390 answers of 390 as under `[2]`.
- Against O4.4, the finding `OUTSIDE-explore-version-2-holds-no-stale-hide-caution`: nine files have no form under a
  version 2 binding, `shared-case-2-delayed-search` and `shared-case-3-fresh-run-behind-a-hide` among them.

**Limits.** One host, one commit (`efdde66b3`), one run a cell beside the repeats named above. The real build is
the lane's: a debug build with a development payload and the test seeder in the place of the seeding mode; no
release build of the tip and no product release ran. The recorder compares what the conformance crate's decoding
keeps of an answer, not the bytes of the line. Part 2 holds the mixed assignments and version 2's own directory.
