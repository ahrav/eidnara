# Seat h338 (outside, explore, system): six shelves, one of them stuck

This directory is the rig and the records of one outside seat's bet of 30 December 2026. It is no part of the product
and stands on the seat's own branch alone, `eid-outside/eid-1/outside-h338-system`, which opens no pull request.

The bet: one retrieval searches several authorized scopes at once. What does it answer when one of the shelves cannot
answer as the others do? The findings stand as requests to the campaign's lead (`OUTSIDE-explore-*.md`); the prototype
is the change to `crates/portable-gateway/src/find.rs` on this branch.

## The rig (`rig/`)

Everything drives a release build of `eidnara-host`, staged as `scripts/build-contract-release.ts` stages the pinned
build (the launcher alone), under data roots of the seat's own. The paths in the scripts are the seat's scratch
directory; change `SCR` in `lib.ts`, `host.sh` and the shell scripts to run them elsewhere.

- `stage.ts <checkout> <built eidnara-host> <directory>`: stages a build and prints the payload manifest's digest.
- `host.sh <data root's name> <arguments>`: the staged build of `H338_BUILD` (by default `build`) under a data root,
  with an environment of its own.
- `lib.ts`: start and stop of a daemon, seeding, a gateway in line mode (`Gateway`) and in tool mode (`Tools`).
- `shelves.ts`: six shelves of three records each on one data root, and the states of the stuck shelf.
- `matrix.ts <stuck shelf> <state>...`: one Find by the line mode (the stuck source first, in the middle, last) and
  by the tool mode, as two readers; appends to `out/matrix.jsonl`.
- `slow.ts <root> <build|keep> <rows> <tag> <deadline>...`: the alias `team` with many near matches, and the Find asked
  20 times at each deadline; appends to `out/slow.jsonl`.
- `table.ts`, `slowtable.ts <tag>...`: the two files as tables.
- `f1.sh`, `f1b.sh`: a person's own record served to another person once its scope has lost its entity term (plain
  shell), and the same run on a build that `H338_BUILD` names.
- `inflight.ts`: a Find in flight when the `end` of its slow alias is written.
- `del.sh`: what `workspace delete-memory` answered on this build.
- `chain1.sh`, `chain2.sh`: the measuring runs of the slowed shelf, one behind another, and the second run of the
  50,000 store.
- `block-many-own.patch`: a measurement in the daemon library's tests, kept out of the tree: the rows a session's block
  is given beside many newer rows of a person's own (`out/block-many-own.log`).

## The records (`out/`)

- `matrix.jsonl`: every answer of the table of state by road (results by their seeded names, reports, times).
- `slow.jsonl`: every cell of the slowed shelf: the default branch (`tip`, `tip-b`, `tip-50k`, `tip-50k-2`), the first rule
  (`proto`, `proto2`, `ruleA`, `ruleA-50k`: equal shares and a second turn) and the second (`ruleB`, `ruleB-50k`, `ruleB-50k-2`: a
  quarter of the time left held back), by position, deadline and whether the Find carried candidates.
- `*.log`, `f1.txt`: the runs' own output.

Times are wall time on one x86_64 host with 96 cores and nothing else running, from the write of a request line to its
answer line, through a pipe to the gateway's process.
