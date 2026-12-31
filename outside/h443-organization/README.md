# Research files of the outside seat h443 (outside-explore-fields), 31 December 2026

Host x86_64, 96 cores. Default branch at `0ca1ba89e843eaf375752d5d9e30bfd69906c79c`. Prototype on
`eid-outside/eid-1/outside-h443-fields` at `2c1152dd5b`. The text stands in `~/requests/OUTSIDE-explore-*.md`.

## byhand/

- `byhand.sh LABEL BIN ORG_A ORG_B`: the README's walk of the contract's build by two organizations on one data root
  and one real daemon (debug profile, development payload). `tip.log` (the tip, no organization), `proto-none.log`
  (the prototype, no organization), `proto-orgs.log` (the prototype, `acme` and `globex`), `proto-orgs-log.log` (the
  prototype at its head, `acme` and none, for the log's line).
- `byhand-operator.sh`, `operator.log`: `workspace show` and `delete-memory` under a launch for each of two
  organizations and for none; the search of the data root for the organizations' names.
- `byhand-operator2.sh`, `operator2.log`: `erase-record` by the other's key, `archive`, `export`, `restore`.
- `byhand-equal-text.sh`, `equal-text.log`: equal names and equal text, and the second's delete.

## cost/

- `cost.sh ARR K REP`, `run-cost.sh`, `agg.awk`: K organizations with a daemon and a data root each (`each`), or on
  one daemon with a launch each (`one`, `seq`). `cost-all.tsv` (three repetitions), `cost-bound.tsv` (16 and 20
  organizations on one daemon), `cost-first-partial.tsv` (a first run whose settled reading was taken too early; not
  cited), `trace-one-daemon.txt` (one idle daemon read every 2 s; columns: seconds, Pss kB, VmRSS kB, RssAnon kB,
  threads).
- `neighbor.sh`, `neighbor-control.sh`, `neighbor-other-word.sh` and their `.tsv`: an organization's Find times while
  a neighbour writes 2,000 and 10,000 notes on its daemon, on a daemon of its own, and with notes that do not hold the
  query word.
- `generation-trial.txt`: a generation placed ahead of a first start, and second starts.

## plants/

Five planted defects, each with its diff and the test logs: `P1*` the root leaves the organization out, `P2*` the
route's session leaves it out, `P3*` the digest without lengths, `P4*` the launch's reader passes the variable over,
`P5*` the log leaves the organization out. `run-plant.sh` plants in `identity.rs` and restores it.

## conformance-under-an-organization/

The one-line trial patch of `crates/daemon/tests/portable_build.rs` (not committed) and the log of the target
`portable_build` under it: 54 of 58 passed.

## logs/ and the files beside this one

- `tip-case6-table.log`: the tip's case 6 of the isolation target, run on the test binary built before any change.
- `proto-isolation-all.log`, `proto-organization-tests.log`, `proto-org-realbuild.log`, `proto-gateway-unit.log`:
  the isolation target, the module `organization`, the same on a real build's daemon, the gateway crate.
- `proto-wide-daemon-targets-head.log`, `proto-wide-crates-head.log`: the daemon crate's targets that drive the
  gateway and the three portable crates, at the prototype's head.
- `logs/`: every other log of the seat, by the name of its step.
