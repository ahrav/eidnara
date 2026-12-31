# Outside seat h383 (use, usability; statement O5.1)

The named person's explicit memory, walked by the README's sentences: a person who sets `"principal"` has the agent
write a note for herself and one for the project with `eidnara_memory`, has each found, corrected, merged and archived
in the other harness, reads both from a tool-only harness (the tool mode), marks each with `/eidnara-memory-mark`, and
sends each write a second time, while a second named person and a session with no name ask for the same. Build of the
default branch at `33bded449b`, host x86_64, 30 December 2026 23:04 UTC to 31 December 00:20 UTC. No pull request
belongs to this branch.

## What stands here

| Path | Holds |
| --- | --- |
| `result-table.md` | every cell: who, where, what was done, the answer word for word, the count before and behind, and the README's sentence that the cell holds or contradicts |
| `records/phase-*.txt` | the cells as the runs printed them, one file a phase (A to U; `-prototype` where the plugins' source held the seat's change) |
| `records/e2e-*.txt` | the seat's five tests in the real harnesses, run by run, at the tip and at the prototypes |
| `rig/env.sh`, `rig/tool.ts` | the driver, after seat h354's: the fixture daemon on a data root of the seat's own, and the plugins' own `eidnara_memory` and `eidnara_search` tool bodies and the mark, list and show of `/eidnara-memory-mark`, over the plugins' kernel client, one process a call |
| `rig/mcp.ts` | a client of the real tool mode (`eidnara-host gateway --tools`), one server a call list |
| `requests/` | the seat's requests as filed |

The tests, in `packages/e2e-tests/tests/`:

| Test | Harness | Tip | With the prototypes |
| --- | --- | --- | --- |
| `named-person-mark-on-tool-note-pi.test.ts` | Pi 1.10.0, RPC mode | fails 3 of 3 | passes 3 of 3 (first prototype) |
| `named-person-mark-on-tool-note-opencode.test.ts` | OpenCode 1.19.6, `opencode run --command` | fails 3 of 3 | passes 3 of 3 (first prototype) |
| `reads-say-whose-opencode.test.ts` | OpenCode 1.19.6 | fails 3 of 3 | passes 3 of 3 (second prototype) |
| `rejected-words-written-again-opencode.test.ts` | OpenCode 1.19.6 | fails 3 of 3 | not changed by either prototype |
| `named-person-two-harnesses.test.ts` | OpenCode 1.19.6 and Pi 1.10.0, one daemon, one directory | passes 3 of 3 | passes 3 of 3 |

The prototypes, each a commit on this branch:

| Commit | Change | Lines |
| --- | --- | --- |
| `2c6bbef26d` | `packages/opencode-plugin/src/shared/memory-mark-command.ts`: a named person's mark on a memory of the project's is asked about also where it changes no surface | 12 added, 3 taken out |
| `b53a541435` | five files of `packages/opencode-plugin/src`: in a session that names a person, a search's line and a `get` say whom a memory is kept for | 28 added, 10 taken out |

## The findings, as filed with the lead

1. The README says in one place that what the agent writes with `eidnara_memory` "reaches both" named people, and in
   another that it "is kept for you alone"; the run holds the second. (`OUTSIDE-use-readme-tool-notes-reach-both`)
2. A named person's `mark_stale` on a memory of the project's that the memory tool wrote is written at once, for
   everybody, with no question; the README and the list say "before you confirm".
   (`OUTSIDE-use-mark-on-projects-note-asks-nothing`, `-mark-question-prototype`, `-mark-asks-nothing-in-opencode`)
3. Whose a memory is stands in a write's answer and in the person's own list alone: the agent's search calls a person's
   own note "kept for search", a `get` says nothing of it, and a `revise` that asks `forProject` is applied without it.
   (`OUTSIDE-use-reads-do-not-say-whose`, `-reads-say-whose-prototype`, `-reads-do-not-say-whose-in-opencode`)
4. A person's `explicit_reject` of a note that the memory tool wrote holds that one memory and not its words: the
   agent's tool writes them again, and README line 106 reads as if they were kept out.
   (`OUTSIDE-use-reject-does-not-hold-the-words`, `-rejected-words-in-opencode`)

## To run

```bash
export PATH=/opt/node/line-24/bin:$PATH          # Node 24 first; Bun 1.3.14
bun install --frozen-lockfile
cargo build --release -p daemon --bin eidnara-host --locked
cargo build --release -p daemon --example direct_host_fixture --features direct-host-fixture --locked
bun run --cwd packages/shm-native build:native && bun run --cwd packages/shm-native build:js
bun run --cwd packages/opencode-plugin build && bun run --cwd packages/pi-plugin build
(cd packages/e2e-tests && bun test tests/named-person-two-harnesses.test.ts tests/reads-say-whose-opencode.test.ts)
```

The rig's scripts name the seat's scratch directory (`S=` in `rig/env.sh`) and the checkout's path; set both to run them
elsewhere. `. rig/env.sh; up <data root>` starts the daemon; `cell`, `ask`, `markcell`, `listcell`, `showcell`, `seed`
and `mcp` make one call each and print it.

## Limits

In the rig the agent's tool calls are made by the driver in the model's place, with the arguments that the tool's schema
gives a model; in the tests they are the scripted model's. The daemon is the repository's fixture daemon and not an
installed one: its capture, its reviews and a ranked search were not in the run. OpenCode's terminal and Pi's
interactive terminal were not driven: the person's commands went through `opencode run --command` and Pi's RPC mode.
