# Outside seat h509 (use, ergonomics), campaign eid-1: the rig and the records of the walk of `memory_write`

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's requests
(`OUTSIDE-use-*.md`, copied under `requests/`) cite. It is no test of the repository and opens no pull request. The one
commit of product code on this branch is the seat's prototype (`crates/portable-gateway/src/tools.rs`), which the
request `OUTSIDE-use-record-protected-sends-the-person-to-a-cure-that-is-not-there` describes.

The bet (the seat's own, for the source's statement O1.5, written 05:38 UTC on 1 January 2027): the tool mode's third
tool, `memory_write`, as a real harness of another maker runs it (Claude Code 2.1.358, registered by the README's
section "The gateway's tool mode" word for word), beside the native host's own memory tool (Pi 1.12.0,
`eidnara_memory`), on a release build of `origin/main` at `f140f21824` installed by the README's Install block. Host
x86_64, Node.js 24.24.0, Bun 1.3.14. The eight locked inputs came from the release `eidnara-2026.12.29` on GitHub
(8 of 8 sums equal to the lock); `bun run inputs:fetch` was not run.

A fuller account of what is here stands at the end of the seat, in this file's next version and in the request
`OUTSIDE-use-result`.

## What is here (first push, 07:05 UTC)

- `rig/`: the scripts. `person-env.sh`, `claude-env.sh`, `real-env.sh`: the person's shell in each house.
  `peer.ts`, `lib.ts`, `pi-run.ts`, `tty.ts`, `cc-open.ts` (after seat h245's): the scripted model and the sessions.
  `cc-run.sh`, `plain.sh`, `fn.sh`: one headless run of Claude Code, a plain client of the tool mode, the walk's
  functions. `seed-all.sh`, `pi-seed.ts`: a fresh project with three rules typed in Pi and one record put through
  the tool mode. `real-run.sh`, `real-lane.sh`, `real-register.sh`, `real-register-proto.sh`: the runs behind a real
  model in Claude Code. `native-run.sh`, `native-lane.sh`, `pi-real.ts`: the same tasks in Pi behind a real model.
  `state.ts`: what stands in a project's memory, read through the tool mode. `sum.ts`: the tables.
- `out/`: `cc-*.txt`, `pi-*.txt`, `proto-*.txt` (the scripted walk, one file a run), `runs-real.tsv`,
  `runs-proto.tsv`, `runs-armc.tsv`, `runs-native.tsv` (one row a run behind a real model), `proto-tools.diff`,
  `proto-b-tools.diff`, `lead-tools.diff`.
- `records.tar.gz`: each run's own stream (`out/real/`, `out/proto/`, `out/armc/`, `out/native/`), the scripted
  model's logs (`peer-a/logs/`), Claude Code's logs of the server (`out/claude-mcp-logs/`), and the build logs.
- `requests/`: the seat's requests to the lead as filed.

The paths in the rig are those of the seat's scratch directory. The keys in `person-env.sh` are keys of no account.
