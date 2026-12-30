OUTSIDE explore: the published suite reads a later build's answers more strictly than the contract lets a client read them, so one added answer member turns a whole case set red

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h302 (explore, system), host x86_64, 30 December 2026, 00:18 to about 01:10 UTC for this part. Builds: debug `eidnara-host` of each of the eight tags and of the default branch at `a611e993f0d3`, each built from its own tree with `cargo build --locked -p daemon --bin eidnara-host`; the suite of release A is A's own `portable-conformance` crate, run through A's own `BuildProvider` by one example of 40 lines (`grid.rs`, on my branch) against the launcher of build B with a development payload, as `crates/daemon/tests/support/two_builds.rs` starts another build.

**What I saw.** The suite's real-build provider holds every answer line of a gateway to what its own release's decoder keeps (`crates/portable-conformance/src/decoded.rs`, `decoded`: the line "must encode back to the line's own JSON value"; called at `build_provider.rs:676` at the tip). The contract's section Evolution says the opposite of a client: "A client ignores answer fields and capabilities it does not know", and "a later build adds within one version: an answer field that a client reads as possibly absent". So the suite of an earlier release fails as a whole on a later build that used that freedom. Under a version 1 binding no build sends a member that an earlier release's decoder does not keep, so the 81 runs of the version 1 sets show nothing (0 failed cases in 81 pairs). Version 2's answers gained `retention` in a capability at `eidnara-2026.12.28.4` and `provenance` in a Find's result at `eidnara-2026.12.29`, and every version 2 set of an earlier tag is red from there on.

The run, one of 63 (suite of `eidnara-2026.12.28.3`, `0e915779a4fc`, against the build of `eidnara-2026.12.28.4`, `a932e6fb7f44`):

```
grid <.28.4's eidnara-host> <fresh data root> <payload dir> <.28.3's crates/portable-conformance/fixtures-version-2>
cases=14 pass=0 fail=14 not_served=0
     14 the provider failed: the gateway's answer holds what its decoding does not keep, first at `capabilities[0].retention`
```

and the suite of `.28.4` against the build of `eidnara-2026.12.29` (`64398ec5bae7`): `cases=18 pass=5 fail=13`, each of the 13 "the provider failed: the gateway's answer holds what its decoding does not keep, first at `results[0].provenance`".

**The count.** Version 2 sets, suite older than build, suites from `.28` on (the first tag whose build binds version 2): 15 ordered pairs. Passed cases of all cases, as published and with one switch that reads the line by the contract crate's own `decode_answer` in the place of `decoded` (3 lines in `decoded.rs` of each of the four tags, the patches are on my branch):

| suite (cases) | build | as published | read as a client |
| --- | --- | --- | --- |
| `.28` (10) | `.28.2`, `.28.3` | 10, 10 | 10, 10 |
| `.28` (10) | `.28.4`, `.29`, tip | 0, 0, 0 | 10, 10, 10 |
| `.28.2` (14) | `.28.3` | 14 | 14 |
| `.28.2` (14) | `.28.4`, `.29`, tip | 0, 0, 0 | 14, 14, 14 |
| `.28.3` (14) | `.28.4`, `.29`, tip | 0, 0, 0 | 14, 14, 14 |
| `.28.4` (18) | `.29`, tip | 5, 5 | 18, 18 |
| `.29` (49) | tip | 33 and 16 not served | not run |

11 of the 15 pairs are red as published, 140 case results, every one with the sentence above; all 140 are green once the line is read as a client reads it. So version 2 as the six builds serve it is compatible under the contract's own client rules across all of these tags: the red is the suite's, not the builds'. (`eidnara-2026.12.27.2` holds a version 2 set too; its real-build provider "carries no `reach`" and its build binds version 1 alone, so that set is red on every build, its own included, and I left it out of the count.)

**The same at the tip, with a planted later build.** No build is later than the tip, so I made one: the tip's gateway with one member more in a bound answer of version 2 (`later_member_h302`, 12 lines in `crates/portable-gateway/src/serve.rs`, kept as a patch beside the harness and not on the branch's tree). The tip's 54 version 2 cases against it:

```
as published:        cases=54 pass=2 fail=51 not_served=1
                     51 the provider failed: the gateway's answer holds what its decoding does not keep, first at `later_member_h302`
read_as_a_client():  cases=54 pass=38 fail=0 not_served=16      (the tip's own build: 38, 0, 16)
version 1 set:       cases=49 pass=40 fail=0 not_served=9       (untouched: the plant is on version 2's answers)
```

**Where it stands and why it matters.** `crates/portable-conformance/src/decoded.rs` (the check), `build_provider.rs:676` (its one use for a gateway) and `through_program.rs:435` (the same check for a client's program). The strict reading is a rule the tree holds on purpose: `crates/daemon/tests/portable_build.rs` has the test `an_answer_with_a_dropped_member_or_no_answer_in_time_fails_the_call` ("A gateway's answer must encode back to its line, so a member the contract's decoding drops fails the call"). The crate's own text says that the check is the provider's ("the check a provider over a process makes on each answer line"), and for the build of the suite's own release it is the right gate: nothing the gateway sends goes unjudged. But the suite is also what the second repository runs (`tod-1` reads the cases, the reference client, the conformance tests and a pinned build here), and the README has a second team run `BuildProvider::from_release` against the pinned build and names `BuildProvider::from_build_file` and `BuildProvider::new` for a build of its own. The pinned build never changes, so that run is safe. A repository that pins the crate at one tag and moves the product's build forward meets nearly every case red at the first added member (51 of 54 and 36 of 37 with the two plants here), with a sentence that names the member and not the cause: nothing says that the build is ahead of the suite and that the suite is the side to update. The README says of version 2's cases "No release names these cases yet", and D99 in `docs/DECISIONS.md` binds the release that first serves version 2 to name them or to say why not; when a release names them, every later build that adds a member (which Evolution allows without a new version) repeats the table above for whoever holds that release's crate. For version 1 the same waits. With a second plant, one member more in a bound answer of any version, release 1's own suite (the crate at the tag `contract-release-1`, 37 cases) reads `cases=37 pass=1 fail=36 not_served=0` where it reads 31, 0 and 6 on all nine real builds, each failure "the provider failed: the gateway's answer holds what its decoding does not keep"; the tip's version 1 set reads 1, 48, 0 where it reads 40, 0, 9.

**What I would change, and the prototype.** Keep the strict reading as the gate of a release's own build, and give the provider the reading of a client for every other build, with a word on what the build is ahead by. The prototype is on my branch (commits `59cccdd94`, `09033c867`, `91fb1c62e`), 37 lines added and 2 removed in `crates/portable-conformance/src/build_provider.rs`: `BuildProvider::read_as_a_client()` reads each gateway line by `decode_answer` where the strict reading refuses it, and `BuildProvider::ahead()` gives, each once, what the strict reading said of those lines. The example `outside_h302_grid` takes the word `as-a-client` and prints that list as the sentence that says which side to update; on the planted build it is one line:

```
GRID-AHEAD the build is ahead of this suite's release, which is the side to update: the gateway's answer holds what its decoding does not keep, first at `later_member_h302`
```

and on the tip's own build the list is empty. One test rides with it, beside the tree's strict one and on the same stub gateway: `an_answer_with_a_dropped_member_reads_as_its_refusal_once_the_provider_reads_as_a_client`, which holds the refusal, its request id and the sentence; both pass, and so do `cargo test --locked -p portable-conformance`, `cargo clippy -D warnings` on the two changed targets and `cargo fmt --check`. What I did not build: the same list as a member of the suite's `Report`, which would carry it to a reader of the report alone.

**Limits.** Debug builds with a development payload, x86_64; two runs a pair for the 144 runs of the grid, which agree in every cell, and one run for the switch and for the plants. The provider's check was switched by an environment variable in the four older tags (an instrument, 3 lines each), and by a method at the tip. I did not run the suites through `ThroughClient` or `ThroughProgram`; `through_program.rs:435` holds a client's program to the same strict reading and I did not measure it. The pinned build of release 1 was not run (`BuildProvider::from_release`); the build of the tag `contract-release-1` from source was.

Records: `~/research/outside/h302/out/G/` (63 version 2 reports and 81 version 1 reports, the suite's own JSON), `out/GT/` (24 reports under the switch), `harness/` (the scripts), and the same on the branch `eid-outside/eid-1/outside-h302-system` under `outside/h302/`.
