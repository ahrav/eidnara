# The outside seat h366 (explore, system; statement O2.5)

This directory stands on the seat's own branch, `eid-outside/eid-1/outside-h366-system`, and on no branch that a ticket
lands. It holds the rig, the records of the runs and the tests' counts behind the seat's requests to the lead
(`OUTSIDE-explore-*`), 30 December 2026, host x86_64.

## The bet

The order of one answer across scopes: when one subject is ruled in two of the six scopes that a host names, which of
the two rules one version 2 Find over all of them puts first, and which one its `limit` cuts.

## The prototype on this branch, over `e39478d2b`

| Step | Commit | What it does |
| --- | --- | --- |
| 1 | `fe3f61e4b` | a Find ranks the earlier-listed source ahead of the newer commit |
| 2 | `40600b0e4` | a Find reads no source behind a full cut |
| 3 | `45c932a25` | the host's records stand where `host_records` stands among the sources |
| 4 | `cf32b7396` | with `EIDNARA_OUTSIDE_H366_OWN_FIRST` in the gateway's environment, a person's own rows stand first and each source is read in two parts by scope (`of_scope` on a matching page of `kernel.read`, `only` on the kernel's walk) |
| 5 | `b4b10d22e` | with `EIDNARA_OUTSIDE_H366_TURNS`, the records of the places take turns |

Steps 1 to 3 change the build's answers and turn 11 tests of the daemon's `portable_gateway` target, which
`tests/summary.txt` names. Steps 4 and 5 change nothing while their switches are unset.

## The rig (`rig/`)

Every script runs a staged release build under a data root of the seat's own, through `host.sh`, which empties the
environment. `H366_BUILD` names the staged build, `H366_OWN_FIRST` and `H366_TURNS` set the two switches.

```bash
export PATH=/opt/node/line-24/bin:$PATH
cargo build --release --locked -p daemon --bin eidnara-host
bun outside-h366/rig/stage.ts "$PWD" target/release/eidnara-host <scratch>/tip > <scratch>/digest-tip.txt
cd outside-h366/rig
H366_BUILD=tip bun pairs.ts r1 narrow          # the 30 ordered pairs of scopes
H366_BUILD=tip bun crowd.ts r3                 # a person's own rule beside later records
H366_BUILD=tip bun mirror.ts r8                # a broader scope's newest rule beside earlier records
H366_BUILD=tip bun hostrecords.ts r4           # the host's own records beside the six scopes
H366_BUILD=tip bun drawn.ts r7 tip 200         # drawn stores against a reference sort
H366_BUILD=tip bun seedstore.ts rt 10000 16    # the root of the timing: 50,000 records
H366_BUILD=tip bun timing.ts rt A              # the time of a Find over 1 to 5 sources
```

`lib.ts` and `host.sh` name the seat's scratch directory; a second user of the rig sets `SCR` in both. `aliasown.ts`,
`edges.ts`, `rawcell.ts`, `scopesof.ts` and `seedown.ts` are the smaller runs that the requests name.

## The records

- `runs/`: the output of each run, named by the script, the build and the switches.
- `tests/summary.txt`: the tests nearest to a Find's ranking, by step.
- `name-out/`: the six runs of the lead's case "the name out again" (three in Pi, three in OpenCode); its walks are
  `packages/e2e-tests/scripts/outside-h366-name-out-again.ts` and `outside-h366-name-out-again-opencode.ts`.
