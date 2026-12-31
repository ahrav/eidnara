# Outside seat h430 (use, usability), for the source's statement O2.7

The seat's bet: the owner's isolation set (two users, two overlapping teams, two organizations, a shared project, a
revoked membership, identical names across organizations) as the published conformance suite carries it to a second
host. Read from 10:59 UTC on 31 December 2026 on an x86_64 host, default branch at `d52946016b`.

Nothing here is product code and nothing here opens a pull request. The findings and the result table stand in
`requests/`, as they were filed.

## What stands here

- `second-host/`: a second repository in small, as the README's section "The contract release's pinned build" gives
  one. `src/main.rs` runs a directory of case files on a provider of the conformance crate and prints the report;
  `src/two_roots.rs` is the prototype: a provider that gives each of two organizations a data root and a daemon of its
  own behind one interface, with each key marked by its root.
- `client/relay.ts`: a second host's client program for `ThroughProgram`, 75 lines of TypeScript under Bun;
  `relay-first-form.ts` is its first form, which wrote one line too many; `relay-leaky.ts` is the control, a client
  that answers a Find from a cache which no binding owns; `eof.ts` shows what Bun's line reader gives at the end of
  its input.
- `cases/`: the case files that the seat wrote from the crate's page. `all` holds the five files of `c1`, `c2`, `c4`, `c5` and `c5b` together, and `pub-own-note` the published `own-note.json` as it stood at `d52946016b`; `own-note-one-more-find` and `own-note-one-find-at-the-end` are that file with one step added (the second is the prototype commit `340f656ba3`). `c1` two users, `c2` two overlapping teams, `c4`
  a shared project, `c5` a revoked membership, `c5b` a grant given again, `c46` a shared project with users named alike,
  `c3r`, `c4r`, `c6r`, `c6r1` the cases that need a data root each, `c6` and `refused` the files that the loader refuses,
  `c6b` identical names on one root, `own-note-one-find` the published `own-note.json` with one number changed.
- `run.sh`, `walk.sh`, `leaky-sweep.sh`, `install-build.sh`, `tip-runs.sh`: the commands. `census.jq`, `steps.jq` and
  `sets.awk` read case files and the isolation target's tables.
- `runs/`: every report and log that a request quotes, by its label. `tables/`: the isolation target's 87 probes by
  reader, the 41 host-side probes against the published case files, what each case file holds, and the result of each
  mapped file on each provider.

## To run it again

```bash
export PATH=/opt/node/line-24/bin:$PATH            # Node 24 ahead of the system's, Bun 1.3.14
export H430_SCRATCH=$(mktemp -d "$TMPDIR/h430.XXXXXX")   # a short path: a data root holds at most 84 bytes
cd outside/h430/second-host
CARGO_TARGET_DIR=../../../target cargo +1.98 build --offline --locked
cd ..
cargo +1.98 build --locked -p daemon --bin eidnara-host   # the debug build of the provider `dev`, from the checkout's root
./run.sh own-c1-dev dev "$PWD/cases/c1"                    # one case on the tip's debug build
./run.sh own-c6r-two-dev-marked two-dev-marked "$PWD/cases/c6r"   # identical names, a data root each
./run.sh own-c6r-dev-one-root dev "$PWD/cases/c6r"         # the control: the same file on one root fails
./run.sh own-c1-through-relay scripted-v2 "$PWD/cases/c1" /usr/bin/bun run "$PWD/client/relay.ts"
./install-build.sh && ./tip-runs.sh                         # the README's build of the tip, and the runs of record on it
./walk.sh                                                   # the README's walk, twice, for two organizations
```

The providers of `run.sh`: `scripted`, `scripted-v2`, `scripted-write`, `pinned` (release 1's pinned build), `dev` (the
checkout's debug `eidnara-host` with a development payload), `tip` (the build of `install-build.sh`), and the
prototype's `two-scripted`, `two-dev-marked`, `two-pinned-marked` and `two-tip-marked`; `two-dev` and `two-pinned` are
the prototype without the key marks, which the suite's run refuses.

## The tables

- `tables/isolation-rows-by-reader.tsv`: the 87 rows of the isolation target's tables with the reader of each, by the
  lists in the head of `crates/daemon/tests/portable_isolation.rs` (`sets.awk`).
- `tables/probe-to-case-file.tsv`: the 41 host-side probes against the published case files, with the verdict of two
  readings: `-first-reading.tsv` is the seat's, `-second-reading.tsv` a helper agent's, made without the first.
- `tables/census-of-case-files.tsv`: what each of the 134 published case files holds of principals, workspaces,
  projects, reaches and ends (`census.jq`).
- `tables/mapped-status.tsv`: the result of each case file that the mapping names, on each provider.

One commit of this branch is no record: `340f656ba3` adds one step to
`crates/portable-conformance/fixtures-version-2/own-note.json`, as the request
`OUTSIDE-use-published-two-users-case-passes-a-client-that-crosses-them` says.
