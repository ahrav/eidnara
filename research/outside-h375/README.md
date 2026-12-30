# Seat h375 (use, usability; O3.2): the pointer that a host keeps, in a host developer's hands

Research of an outside seat of the campaign eid-1. It stands on the seat's own branch alone and enters no tree that a
ticket lands. Builds under test: the default branch's tip `225fe36e0c` (the example `resumed_task`, a release build of
`eidnara-host` with the payload of `bun run payload:release`) and the pinned build of release 1, on an x86_64 host.

The target: the one published program that keeps a pointer and no text and asks again before use, the example
`crates/portable-conformance/examples/resumed_task.rs` with the contract's client rule on a saved pair and the README's
sentence on it (all landed with #2520), walked as a host's developer who takes from it the host's half of O3.2.

- `bin/env.sh` names the scratch directory, the home and the configuration directory that every product process of the
  seat got; `bin/rt.sh` holds `half` (one start of the example, with what it printed kept) and `seed` (one seeding
  statement). The paths are the seat's scratch directory and are written out as they were run.
- `bin/cases-pinned.sh` and `bin/cases-tip.sh` are the cases of the walk, one function a row of the result table
  (`c*`, `b*`, `w1` on the pinned build; `t*`, `w1` on the tip): what stood between the two starts of the task.
- `bin/gw-lines.sh` drives one gateway with one Bind and a case file (`@H@` in the handle's place);
  `bin/tools-lines.sh` does the same for the tool mode; `bin/host-task.sh` is a host of the seat's own in the shell
  whose records are the files under `records/`, for a pointer of the host's own (`host_records`);
  `bin/kill-cases.sh` ends the example at its half way and while its gateway comes up (`bin/slow-gateway.sh`).
- `bin/walk-at.sh` and `bin/bisect-walk.sh` run the repository's `packages/e2e-tests/scripts/typed-walk.ts` at commits
  of the default branch; `bin/typed-walk-h375.diff` is the three-line change by which a copy of that script prints the
  tool mode's answers whole and runs the two "ends early" cells alone.
- `cases/` holds the request lines as sent, `state/` the state files as the example left them (`h1.json` and `h2.json`
  are the seat's own), `out/` the answers and the gateway's logs of the runs that a finding quotes, `logs/` the
  printed record of every run.
- `requests/` holds the seat's requests to the lead as they stood at the seat's end, with the answers that had arrived: the bet, eight findings, the
  result table in two parts and the result.
- `bin/run2/` holds the same cases with their directories, state files and data roots named by the environment, for the
  second run on fresh data roots (`logs/run2-pinned.log`, `logs/run2-tip.log`).
