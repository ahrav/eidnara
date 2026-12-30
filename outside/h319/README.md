# Outside seat h319 (use, ergonomics), campaign eid-1: the rig and the records of "the matrix, cell by cell, by hand"

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's
requests (`OUTSIDE-use-*.md`, copied under `requests/`) cite, so that a reader can check a cell or run a day again.
It changes no code of the product, opens no pull request and is no test of the repository.

The bet (the lead's, of 04:30 UTC on 30 December 2026, taken as dealt): the table of supported harnesses with its
four capability columns (tool access, memory writes, automatic capture, history editing), each cell made to happen,
made not to happen and looked for where the documents say it is absent, beside what the documents promise. Walked
on a build of the newest release's tag `eidnara-2026.12.29` (`64398ec5b`) and, for a comparison, of the tip
`b21f05bf5`, each installed by the README's Install block, with Pi 1.12.0 (one day on 1.8.0), OpenCode 1.19.6,
Claude Code 2.1.358, Node.js 24.24.0 and Bun 1.3.14 on an x86_64 host, behind a scripted model.

## What is here

- `rig/`: the rig of seats h229, h252 and h279 (`lib.ts`, `peer.ts`, `tty.ts`, `person-env.sh`, `steps-6.json`,
  `oc-3.json`; taken from the branch `eid-outside/eid-1/outside-h279-system`) with this seat's changes.
  - `cell.ts`: one scripted day in one cell (a data root, a configuration home and a repository of its own):
    `bun cell.ts <lane> <port> <pi|opencode> <variant> [cell]`, variant = `ship` (the file as setup leaves it with a
    model named), `nosum` (Enter alone at setup's summarizer question), `capoff` (`memory.auto_capture: false`),
    `compoff` (`compaction.enabled: false`), `memoff` (`memory.enabled: false`), `alloff` (`"enabled": false`).
    It is h279's `day16.ts` with the variant in the combination's place and three probes behind the day: the tool
    mode's listing and calls of four tools that it does not list, the contract's lines through `eidnara-host
    gateway` (`write`, `capture`, and two operations that the contract does not define), and the seeding mode
    without and with its marker file. `H319_VARIANT=2` runs the second install (the tip's).
  - `late.ts`: two rules typed while no summarizer model is named, then the model named (in OpenCode by
    `eidnara setup --harness opencode` at a pseudo terminal, `oc-name-model.json`), then two sessions more.
  - `hand.ts`: the agent's tool against rules that capture stored (`agent`, `agent2`), and a file that a message
    names (`files`).
  - `claude-row.ts`: a copy of `packages/e2e-tests/scripts/run-tool-only-harness.ts` of the release that also
    writes down each request of Claude Code and what stands on disk behind the run; `claude-plain.sh` runs the
    repository's script unchanged.
  - `lane.sh`, `lanex.sh`, `run-all.sh`, `run-tip.sh`: a lane with a scripted model of its own; the twelve cells
    of a run. `build.sh`, `build2.sh`, `harness-install.sh`: the README's Install block as it was run.
  - `facts.ts`, `brief.ts`, `latebrief.ts`, `handbrief.ts`: a record in short. `same.ts`: two runs laid against
    each other, 74 figures a cell. `counts.ts`: the counts over every day.
- `out/records.tar.gz`: the records `out/<cell>.json`. `<pi|oc>-<variant>-r1`, `-r2` are the two runs on the
  release, `-t1` the run on the tip, `pi18-ship-r1` Pi 1.8.0; `pi-late`, `oc-late2` and their `-b` and `-t`
  repeats the naming of a model (`oc-late` is the first trial, with the model named by the key alone);
  `pi-agent`, `oc-agent`, `pi-agent2`, `oc-agent2` the agent's tool; `*-files-*` the named file.
- `out/facts-<cell>.txt`: each day in short. `out/same-r1-r2.txt`: the release against itself (867 of 888 figures
  alike). `out/same-r1-t1.txt`: the release against the tip (826 of 888). `out/counts.txt`: the counts.
- `logs/`: what setup printed (`setup-*.txt`), the builds, the runs of Claude Code (`claude-plain-*.log` and
  `claude-row*.log` on the release, `claude-plain-tip*` on the tip, `claude-requests.jsonl`), the tool mode with no daemon (`toolmode-nodaemon.err`).
- `prototype/matrix-reasons.patch`: the words that the findings ask for, as a patch against the tip `b21f05bf5`
  (the three harness files and the README's three rows as `support-matrix.ts` prints them, `prototype/rows.txt`),
  made by `rig/prototype.ts`; `bun test packages/e2e-tests/scripts/support-matrix.test.ts` passes on it. It is
  no commit of this branch, which is cut from an older base that lacks those files.
- `requests/`: the seat's requests to the lead as filed.

Every request that the scripted model was sent (`peer-logs.tar.gz`), the kept `context` directory of each cell of
the first run and the sessions' records stand under `~/research/outside/h319/` on the seat's host.

## What it is not

No benchmark and no change to the product. The paths in the rig are those of the seat's scratch directory and have
to be changed to run it elsewhere. The rig starts daemons under data roots of its own and uses no login, no
provider and no key: the keys in `person-env.sh` and `lib.ts` are made-up words of no account. One or two runs a
cell; the model is a script, so the records show what the product does with what a model answers, and not what a
real model answers.
