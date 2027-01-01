# Outside seat h507 (use, usability; statement O5.1)

The explicit memory of a harness that can only call tools, as it stands since #2496 (the gateway serves `write`) and
#2680 (the tool mode's `memory_write`, the example `reference_writer`), walked by the README of the default branch's
tip alone: Install, "Before the first launch", the launches of "The gateway's tool mode" as printed, then a record, a
correction, a retirement and each of them sent again, and the same memory seen, corrected and retired from Pi and
OpenCode. Build of the default branch at `c3e239dc3e`, x86_64 Linux, 1 January 2027, 05:02 to 09:02 UTC. No pull request
belongs to this branch. This directory is a seat's measurement and belongs to no tree that a ticket lands.

## What stands here

| Path | Holds |
| --- | --- |
| `result-table.md` | every cell: what was done, the answer word for word, the count behind it, and the README's sentence that the cell holds or contradicts |
| `records/*.txt` | the cells as the runs printed them, one file a part; `e2e-*.txt` are the runs of the tests in the real harnesses |
| `logs/` | the build and install of the README's Install block, step by step, and the checks of the prototype |
| `rig/env.sh`, `rig/mcp.ts` | the environment of every process of the seat, and its client of the real tool mode (`eidnara-host gateway --tools`), in the place of a harness with tool access alone |
| `rig/tool.ts` | the plugins' own `eidnara_memory` and `eidnara_search` tool bodies and the mark, list and show of `/eidnara-memory-mark` over the plugins' client, taken from seat h383's rig |
| `rig/h507-*.test.ts` | four research tests, run from `packages/e2e-tests/tests/` and kept here: a captured sentence retired from both harnesses; a real OpenCode 1.19.6 with the tool mode as its MCP server; a correction typed in Pi of a typed rule and of a tool-written note, read from the tool mode |
| `rig/lines.ts` | a host of the plain gateway, for the contract's lines |
| `requests/` | the seat's requests as filed |

In the tree, four commits above `c3e239dc3e`:

| Commit | Holds |
| --- | --- |
| `5cac1118b0` | `packages/e2e-tests/tests/tool-mode-correction-of-a-typed-rule-pi.test.ts`: a rule typed in a real Pi session, corrected and retired through the real tool mode; 3 pass, 1 fail at the tip in three runs |
| `a050643fc5` | the first prototype: at `record_protected` the tool mode's second block says which records are protected and where the change can be made (`crates/portable-gateway/src/tools.rs`, its gateway test, two sentences of the README); the test passes 4 of 4 in three runs |
| `eb78d45258` | the second prototype: a revise or a merge in Pi or OpenCode that would keep a category of another writer says whose the category is and which names to state (`packages/opencode-plugin/src/tools/eidnara-memory/execute.ts`, its test, one sentence of the README) |
| `4f364bff70` | a failing test with no prototype: `a_correct_of_equal_words_leaves_a_persons_mark_standing` in `crates/daemon/tests/portable_gateway/write_effects.rs` (left `inferred`, right `outdated` at the tip) |

## The findings, as filed with the lead

1. A tool-only harness that corrects or retires a captured rule is refused in one sentence that names no cause and no
   way on, where Pi's memory tool names both; and a captured sentence that is no statement of the user's own is
   archived by Pi's agent and refused to the tool-only harness's. (`OUTSIDE-use-protected-record-says-no-cause`,
   `OUTSIDE-use-protected-record-prototype`)
2. A record that `memory_write` wrote under a category of its own cannot be corrected by Pi's or OpenCode's memory tool
   until the agent guesses a category; the refusal names seven, the README six, and two of the seven are refused next.
   (`OUTSIDE-use-revise-of-a-tool-record-names-seven-categories`, `OUTSIDE-use-foreign-category-prototype`)
3. A `correct` that changes no word takes a person's stale mark off through the tool mode, where Pi's and OpenCode's
   memory tool write nothing and say `unchanged`. (`OUTSIDE-use-equal-words-correct-lifts-a-stale-mark`)
4. A correction that the person types in Pi of a note that the tool-only harness wrote leaves that harness's kept pair
   at `missing`, where a typed correction of a typed rule answers `changed`; no text of the tool mode says to find
   again. (`OUTSIDE-use-typed-correction-of-a-tool-note-reads-missing`)

What held: every retried write took effect once (173 of 173 admitted, by the tool mode, by `reference_writer`, in a real
OpenCode, against the plugins' memory tool), also behind a dropped answer, a stopped daemon, an archive, a deadline of
2 to 6 ms and from three servers at once.

## To run

```bash
export PATH=/opt/node/line-24/bin:$PATH          # Node 24 first; Bun 1.3.14
bun install --frozen-lockfile
cargo build --release -p daemon --bin eidnara-host --locked
bun run --cwd packages/shm-native build:native && bun run build
(cd packages/e2e-tests && bun test tests/tool-mode-correction-of-a-typed-rule-pi.test.ts)
```

The rig's scripts name the seat's scratch directory (`S=` in `rig/env.sh`) and an install directory made by the
README's Install block; set both to run them elsewhere. `. rig/env.sh`, then `cell <label> '<bind>' '<calls>'` makes one
server of the tool mode and prints its answers and the count behind; `tool pi - '<steps>'` makes the plugins' calls.

## Limits

No model made a call, and no Claude Code was run: the README's lines for Claude Code were read and not walked. The real
Pi and OpenCode sessions ran over the repository's fixture daemon with its scripted provider; the other cells ran over
the installed daemon, with no summarizer model, so no capture, review or ranked search was in them. The payload's eight
locked inputs came from the release `eidnara-2026.12.29` and not from `bun run inputs:fetch`. One run a cell unless
the table says more.
