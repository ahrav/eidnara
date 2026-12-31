# Outside seat h460 (use, usability), campaign eid-1: the rig and the records of the walk behind real models

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's requests
(`OUTSIDE-use-*.md`, copied under `requests/`) cite. It changes no code of the product, opens no pull request and is no
test of the repository.

The bet (the seat's own, for the source's statement O1.5, written 20:09 UTC on 31 December 2026): the README's own path
for the tool-only harness, walked with a real model in place of a script. One person, one made-up project a lane, five
standing rules typed in Pi, five small tasks whose right act one rule decides, on a release build of `origin/main` at
`ea0815e01d` installed by the README's Install block: in Pi 1.12.0 as the native host and in Claude Code 2.1.358 with
the tool mode registered by the README word for word. Models: Amazon Bedrock, `global.anthropic.claude-haiku-5-5` and
`global.anthropic.claude-sonnet-5-5`, through the worker's own account. Host x86_64, Node.js 24.24.0, Bun 1.3.14.
Walked from 20:09 to 20:59 UTC.

## What is here

- `rig/make-project.sh`: the project. `rig/person-env.sh`, `rig/claude-env.sh`, `rig/scripted-env.sh`: the person's
  shell in each house, and the shell of the one session a lane in which the rules are stated. `rig/lane-setup.sh`: one
  lane (the project, the five rules typed in Pi, the README's `claude mcp add`). `rig/tasks.sh`: the five tasks, the
  README's sentence of advice turned to the agent, and how each task's outcome is read from the checkout.
  `rig/cc-run.sh`: one headless run of Claude Code; `rig/pi-task.sh` with `rig/pi-run.ts` and `rig/lib.ts` (after seat
  h245's, which are after h229's): one Pi session over `pi --mode rpc`. `rig/lane-loop.sh`: a lane's 25 runs.
  `rig/peer.ts`: the scripted extractor behind the product's capture (see "What is scripted"). `rig/plain.ts`: a plain
  client of the tool mode, for each lane's keys. `rig/sum.ts`, `rig/deep.ts`: the tables. `rig/tty.ts` (h245's) and
  `rig/steps-setup.json`: the keys typed at `eidnara setup --harness pi`.
- `out/runs.tsv`: one row a run. `out/table.md`: by house, arm, model and task. `out/deep.tsv`, `out/deep.md`: for each
  Claude Code run the queries, the pointers handed back, the reads, and where the rule was lost.
  `out/keys-<lane>.json`: the five records of each lane as the tool mode reads them. `out/2356-tools.diff`: the change
  of ticket #2356's branch to `crates/portable-gateway/src/tools.rs`, as applied to the tip for arm d; `out/arm-e-tools.diff`: the same with one sentence of the handshake text rewritten by `rig/arm-e.ts`, for arm e.
  `out/build.log`, `out/build2.log`, `out/setup-pi.txt`, `out/cc-mcp-*.txt`, `out/lane-*.log`, `out/loop-*.log`.
- `records.tar.gz`: `out/cc/` (each Claude Code run's `stream-json`, its standard error and its score), `out/pi/` (each
  Pi session's events and score), `out/cc-pilot/` (92 earlier runs with a narrower list of allowed shell commands, kept
  apart), and the scripted extractor's log.
- `requests/`: the seat's requests to the lead as filed.

## Lanes

`ah`, `bh`, `ch`, `dh`, `eh`: Claude Code, arms a to e, Haiku 5.5. `as`, `bs`, `cs`, `ds`, `es`: the same on Sonnet 5.5. `ph`, `ps`:
Pi on the two models (`ps` runs 6 to 10 are the second set, with no Python on the `PATH`). `dev` and `p`: trials.

## What is scripted

One thing: the extractor behind the product's capture, in the one session a lane in which the person types the rules.
The worker's AWS profile gives its keys by `credential_process`, and the daemon takes none of that kind, as the README
says. So that session ran with keys of no account behind `rig/peer.ts`, which returns each typed rule in the person's
words, and started the daemon; every task then ran on a real model in a session that joined that daemon.

## What it is not

No benchmark and no change to the product. Arm d is a measurement of a ticket's change in flight, built in the seat's
scratch copy. The paths in the rig are those of the seat's scratch directory.
