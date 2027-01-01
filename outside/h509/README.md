# Outside seat h509 (use, ergonomics), campaign eid-1: the rig and the records of the walk of `memory_write`

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's requests
(`OUTSIDE-use-*.md`, copied under `requests/`) cite. It is no test of the repository and opens no pull request. The one
commit of product code on this branch is the seat's prototype (`2c86c52c84`, `crates/portable-gateway/src/tools.rs`),
which the request `OUTSIDE-use-record-protected-sends-the-person-to-a-cure-that-is-not-there` describes.

The bet (the seat's own, for the source's statement O1.5, written 05:38 UTC on 1 January 2027): the tool mode's third
tool, `memory_write`, as a real harness of another maker runs it (Claude Code 2.1.358, registered by the README's
section "The gateway's tool mode" word for word), beside the native host's own memory tool (Pi 1.12.0,
`eidnara_memory`), on a release build of `origin/main` at `f140f21824` installed by the README's Install block. Host
x86_64, Node.js 24.24.0, Bun 1.3.14. The eight locked inputs came from the release `eidnara-2026.12.29` on GitHub
(8 of 8 sums equal to the lock); `bun run inputs:fetch` was not run. Walked from 05:55 to 07:27 UTC, with the session
ended by the driver from 06:31 to 06:59 UTC.

## What is here

- `rig/`: the scripts.
  - The person's shell in each house: `person-env.sh` (scripted model), `claude-env.sh` (Claude Code behind the
    scripted model), `real-env.sh` (Claude Code on Amazon Bedrock through the worker's own profile; the profile's file
    is named and never read).
  - The scripted model and the sessions (after seat h245's, which are after h229's): `peer.ts`, `lib.ts`, `pi-run.ts`,
    `tty.ts`, `cc-open.ts`, `steps-setup.json`.
  - The scripted walk: `cc-run.sh` (one headless run of Claude Code by the README's line), `plain.sh` (a plain client
    of the tool mode), `fn.sh` (the walk's functions and the ids of its records).
  - A fresh project for each run behind a real model: `seed-all.sh`, `pi-seed.ts` (three rules typed in Pi, one note
    put through the tool mode), `pi-mark.ts` (a note marked stale in Pi).
  - The runs behind a real model: `real-run.sh`, `real-lane.sh`, `real-register.sh`, `real-register-proto.sh`,
    `real-register-bin.sh` (Claude Code, arms A, B, C, P and L); `native-run.sh`, `native-lane.sh`, `pi-real.ts` (Pi,
    arm N); `q-run.sh`, `q-lane.sh` (the lead's second and third question); `lossy.ts` (a server whose first answer
    to a `put` is lost); `lead-apply.ts` (the lead's form of the cure, applied to the tip's `tools.rs`).
  - The tables: `state.ts` (what stands in a project's memory, read through the tool mode), `sum.ts`, `q-sum.ts`.
  - `pack.sh`: what copied all this here.
- `out/`:
  - The scripted walk, one file a run: `cc-*.txt` (Claude Code), `pi-*.txt` (Pi), `proto-*.txt` (the prototype),
    `lead-*.txt` (the lead's form), `q2-scripted-equal-correct.txt`, `q3-scripted-1.txt`, `plain-*.err`,
    `setup-pi.txt`, `cc-mcp-add.txt`, `cc-mcp-get.txt`.
  - One row a run behind a real model, each as `.tsv` and `.jsonl`: `runs-real` (arms A and B), `runs-armc`,
    `runs-native`, `runs-proto`, `runs-lead`, `runs-q2`, `runs-q3`; `write-ids.tsv` (each `write_id` a model chose).
  - `proto-tools.diff` (the prototype, as committed), `lead-tools.diff` (the lead's form).
  - The lanes' logs: `real-*.log`, `native-*.log`, `q2-*.log`, `q3-*.log`, `seed-*.log`.
- `records.tar.gz`: each run's own stream with the store's state afterwards and its score (`out/real/`, `out/armc/`,
  `out/native/`, `out/proto/`, `out/lead/`, `out/q2/`, `out/q3/`), the wrapper's state files (`q3/`), the scripted
  runs' own output (`out/cc/`, `out/pi/`), Claude Code's logs of the server (`out/claude-mcp-logs/`), the seeding
  sessions (`out/seed/`), the scripted model's logs (`peer-a/logs/`) and the build logs (`logs/`).
- `requests/`: the seat's requests to the lead as filed, with the lead's answers.
- `checks/`: the logs of the local checks that the seat ran on the prototype commit (the crate's tests are in
  `records.tar.gz` under `logs/test-proto.log`).

## Arms and lanes

| arm | what | lanes (Haiku 5.5, Sonnet 5.5) | cells |
|---|---|---|---|
| A, B | Claude Code, the tip, the README alone; plain words (repetitions 1, 2) and Eidnara named (3 to 5) | `h`, `s` | `real-<lane>-t<task>-r<rep>` in `out/real/` |
| C | the same with one sentence in `CLAUDE.md`, plain words, tasks 1 to 3 | `ch`, `cs` | `out/armc/` |
| N | Pi, the tip, plain words | `nh`, `ns` | `native-<lane>-t<task>-r<rep>` in `out/native/` |
| P | Claude Code, the seat's prototype, tasks 3 and 5 | `ph`, `ps` | `out/proto/` |
| L | Claude Code, the lead's form, tasks 3 and 5 | `bh`, `bs` (projects 11 to 15, 21 to 25) | `out/lead/` |
| Q2 | Claude Code, the tip, the note marked stale in Pi | `bh`, `bs` (projects 1 to 5) | `q2-<lane>-<n>` in `out/q2/` |
| Q3 | Claude Code, the tip, the first `put`'s answer lost | `qh`, `qs` | `q3-<lane>-<n>` in `out/q3/` |

`t` and `dev` are trials. Each run has a project and a workspace of its own (`ws-<lane>-<n>`).

## What is scripted

In the scripted walk, the model in both houses (`peer.ts`: a typed line `CALL <tool> <json>` is answered with that
call, and the next answer prints what the model was handed). Behind the real models, one thing: the extractor behind
the product's capture, in the one Pi session a project in which the three rules were typed. The worker's AWS profile
gives its keys by `credential_process`, which the daemon does not take, as the README says; so the daemon ran with
keys of no account behind `peer.ts`, and every task ran on a real model in a session that joined that daemon. The
keys in `person-env.sh` are keys of no account.

## What it is not

No benchmark and no change to the product beside the one prototype commit. Arm L is a measurement of the form that
the lead named for ticket #2356, built in the seat's scratch copy from the lead's three points; the ticket's branch
was not built and no file of it was read. The paths in the rig are those of the seat's scratch directory.
