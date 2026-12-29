# The evidence of the outside seat h271 (explore, fields)

This directory is no part of the product and lands nowhere. It keeps what the seat measured with, on its own branch
`eid-outside/eid-1/outside-h271-fields`, because a seat's host is ended with its files. The findings and the table of
roads stand in the campaign's requests (`OUTSIDE-explore-*.md`).

The bet: one project and one data root, two people who each name themselves (`principal`), the first person's ten
preferences, and every road by which one of them reaches the second person's session, read like a tainted datum: the
typed sentence is the source, a road is a flow, and what the second person's session is given is the sink.

## What is here

- `lib.ts`: the ten preferences, three sentences typed before the first person had a name, the forty notes her model
  writes (each preference as typed, a close and a loose restatement of each, ten facts of the project), the scripted
  extractor, and the reader of the kernel store's rows (`scope`, `author`, `applies_to`).
- `phases.ts`: the roads, shared by both drivers, and the gateway reader (`eidnara-host gateway`, versions 1 and 2).
- `pi.ts`, `opencode.ts`: the drivers. Each starts the tree's `direct_host_fixture`, three homes (the first person
  before her name, the first person, the second person) over a scripted provider each, and writes `records.jsonl`.
- `move.ts`: two roads of the gateway alone: the first person's memory moved to a second data root through the
  contract (read under version 2, written by the seeding mode with and without what the Read's `provenance` says),
  and one Find over the second person's own workspace and the project reached under an alias (`reach`).
- `table.ts`: the counts of a run, by surface and by what a stored row is. `shares.ts`: the share of an own
  statement's words that each note carries, by the prototype's rule. `shares-fixture.ts` and `shares-variants.ts`:
  the same rule on the repository's own sixty memories and twenty-four questions, under four settings.
  `shares-model.ts`: the rule on the notes that two models wrote (`runs/model-notes-*.txt`).
- `runs/`: the tables of the runs (`tables-tip.md`, `tables-prototype.md`, `tables-mark.md`), the shares, and the
  records of thirteen runs without the lists of what each capture prompt offered (those stayed under `~/research/outside/runs/`).

## The two prototypes on this branch

The first (commit `ab2763578`), in `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts`: on a route that
names a person, a note of the memory tool that restates one of that person's own statements is written as that
person's own (`principal_only`), and the answer says so. `EIDNARA_H271_NOTES` is the measuring switch of the
prototype alone: `off` writes every note as the workspace's, as the default branch does, and `all` keeps every note
of a named route for its person.

The second (commit `1a715e68b`), in the search's header, the list's line and the answer of `eidnara_memory` `get`:
a row written in another person's name says in whose.

## To repeat a run

In this tree, on x86_64 Linux with Bun 1.3.14, Node.js 24.24.0 first on `PATH` and OpenCode 1.19.6:

```bash
bun install --frozen-lockfile
bun run --cwd packages/shm-native build:native && bun run build
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked
cargo build -p daemon --bin eidnara-host --locked
cd packages/e2e-tests
TMPDIR=<a short scratch path> EIDNARA_H271_NOTES=off bun outside-h271/pi.ts <out-dir>
TMPDIR=<a short scratch path> bun outside-h271/opencode.ts <out-dir>
bun outside-h271/table.ts <out-dir>
```

A run takes about two minutes in Pi and three in OpenCode on a 96-core host. A second argument names the phases to
run (`early,typed,tool,derive,gateway`). Four roads run only where the argument names them: `reach` and `move` in Pi
(behind `early,typed,tool,derive`), `review` in Pi with `H271_REVIEW=1` (behind `early,typed`), `fold` in
OpenCode by itself, `notes` in either by itself, `samename` in Pi behind `typed`, and `ownrevise` in Pi behind
`early,typed,tool`.

Two settings of the environment change who types and how the typed sentences are read. `H271_NONAME=1`: the first
person types her ten sentences under no name, as the default configuration has it. `H271_EXTRACT=<file>`: the scripted
extractor answers each typed sentence as a model judged it; `runs/extractor-wf-scout.txt` and
`runs/extractor-wf-delegate.txt` hold what two models answered the product's own capture prompt for the thirteen
sentences.
