# Outside seat h383 (use, usability; statement O5.1)

The named person's explicit memory, walked by the README's sentences: a person who sets `"principal"` has the agent
write a note for herself and one for the project with `eidnara_memory`, has each found, corrected, merged and archived
in the other harness, reads both from a tool-only harness (the tool mode), marks each with `/eidnara-memory-mark`, and
sends each write a second time, while a second named person and a session with no name ask for the same. Build of the
default branch at `33bded449b`, host x86_64, 30 December 2026, from 23:04 UTC. No pull request belongs to this branch.

## What stands here

| Path | Holds |
| --- | --- |
| `result-table.md` | every cell: who, where, what was done, the answer word for word, the count before and behind |
| `records/phase-*.txt` | the cells as the runs printed them, one file a phase |
| `records/e2e-mark-on-tool-note-*.txt` | the seat's test in real Pi, at the tip and at the prototype |
| `rig/env.sh`, `rig/tool.ts` | the driver, after seat h354's: the fixture daemon on a data root of the seat's own, and the plugins' own `eidnara_memory` and `eidnara_search` tool bodies and the mark, list and show of `/eidnara-memory-mark`, over the plugins' kernel client, one process a call |
| `rig/mcp.ts` | a client of the real tool mode (`eidnara-host gateway --tools`), one server a call list |
| `requests/` | the seat's requests as filed |
| `../../packages/e2e-tests/tests/named-person-mark-on-tool-note-pi.test.ts` | real Pi in RPC mode: a named person's `mark_stale` on a note of the project's is expected to ask first, as the README says; it fails at the tip |

## To run

```bash
export PATH=/opt/node/line-24/bin:$PATH          # Node 24 first; Bun 1.3.14
bun install --frozen-lockfile
cargo build --release -p daemon --bin eidnara-host --locked
cargo build --release -p daemon --example direct_host_fixture --features direct-host-fixture --locked
bun run --cwd packages/shm-native build:native && bun run --cwd packages/shm-native build:js
bun run --cwd packages/opencode-plugin build && bun run --cwd packages/pi-plugin build
(cd packages/e2e-tests && bun test tests/named-person-mark-on-tool-note-pi.test.ts)
```

The rig's scripts name the seat's scratch directory (`S=` in `rig/env.sh`) and the checkout's path; set both to run them
elsewhere. `. rig/env.sh; up <data root>` starts the daemon; `cell`, `ask`, `markcell`, `listcell`, `showcell`, `seed`
and `mcp` make one call each and print it.

## Limits

The agent's tool calls are made by the driver in the model's place, with the arguments that the tool's schema gives a
model; the daemon is the repository's fixture daemon and not an installed one; no ranked search is set up on it.
OpenCode's own terminal was not driven: its cells are the plugin's tool body and command body under OpenCode's actor.
