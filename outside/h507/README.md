# Outside seat h507 (use, usability; statement O5.1)

The explicit memory of a harness that can only call tools, as it stands since #2496 (the gateway serves `write`) and
#2680 (the tool mode's `memory_write`, the example `reference_writer`), walked by the README of the default branch's
tip alone: Install, "Before the first launch", the launches of "The gateway's tool mode" as printed, then a record, a
correction, a retirement and each of them sent again, and the same memory seen, corrected and retired from Pi and
OpenCode. Build of the default branch at `c3e239dc3e`, x86_64 Linux, 1 January 2027, 05:02 to 07:52 UTC (the session
stood still from 06:31 to 07:00 UTC). No pull request belongs to this branch. This directory is a seat's measurement
and belongs to no tree that a ticket lands.

## What stands here

| Path | Holds |
| --- | --- |
| `result-table.md` | every cell, rows 1 to 81: what was done, the answer word for word, the count behind it, and the README's sentence that the cell holds or contradicts |
| `records/*.txt` | the cells as the runs printed them, one file a part; `e2e-*.txt` are the runs of the tests in the real harnesses (`-again` the second run of each research test); `cc01-claude-code.txt` the walk in a real Claude Code 2.1.358, with the scripted model's side in `records/claude-peer/` (the system text left out, long texts cut at 400 characters) |
| `logs/` | the build and install of the README's Install block, step by step, the checks of the prototypes, the runs for the lead's question 1 (`17` to `20`), and the repository's local checks at the branch's head (`21`, `22`) |
| `rig/env.sh`, `rig/mcp.ts`, `rig/lines.ts` | the environment of every process of the seat, its client of the real tool mode (`eidnara-host gateway --tools`) in the place of a harness with tool access alone, and a host of the plain gateway |
| `rig/tool.ts` | the plugins' own `eidnara_memory` and `eidnara_search` tool bodies and the mark, list and show of `/eidnara-memory-mark` over the plugins' client, taken from seat h383's rig |
| `rig/claude-peer.ts` | a scripted model behind Anthropic's Messages API on this host alone, for Claude Code by `ANTHROPIC_BASE_URL`, after the second door of seat h245's `peer.ts`; no provider and no key of any account |
| `rig/h507-*.test.ts` | eight research tests, run from `packages/e2e-tests/tests/` and kept here: a captured sentence retired from both harnesses; a real OpenCode 1.19.6 with the tool mode as its MCP server, and with a permission rule for its write tool; a correction typed in Pi of a typed rule and of a tool-written note, read from the tool mode; one name in both houses, and a named session on the project's record; a real Pi agent on the tool's notes |
| `requests/` | the seat's requests as filed |

In the tree, above `c3e239dc3e`:

| Commit | Holds |
| --- | --- |
| `5cac1118b0` | `packages/e2e-tests/tests/tool-mode-correction-of-a-typed-rule-pi.test.ts`: a rule typed in a real Pi session, corrected and retired through the real tool mode; 3 pass, 1 fail at the tip in three runs |
| `a050643fc5` | the first prototype: at `record_protected` the tool mode's second block says which records are protected and where the change can be made (`crates/portable-gateway/src/tools.rs`, its gateway test, two sentences of the README); the test passes 4 of 4 in three runs. Its limit, found later: Claude Code 2.1.358 gives its model no second block |
| `eb78d45258` | the second prototype: a revise or a merge in Pi or OpenCode that would keep a category of another writer says whose the category is and which names to state (`packages/opencode-plugin/src/tools/eidnara-memory/execute.ts`, its test, one sentence of the README) |
| `4f364bff70`, `0e4cbc00bc` | a failing test: a `correct` of equal words takes a person's mark off; first as one looped test, then as one test a mark (both fail at the tip: `left: "inferred"`, `right: "outdated"` and `right: "disputed"`) |
| `fa1aae20e8` | the cure that the lead ruled, as a check: `change` in `crates/portable-gateway/src/write.rs` refuses `record_protected` where a `correct` sends the words that a marked record has; the two tests expect the refusal; `cargo test -p daemon --test portable_gateway --locked` whole: 458 passed, 0 failed |

## The findings, as filed with the lead

1. A tool-only harness that corrects or retires a captured rule is refused in one sentence that names no cause and no
   way on, where Pi's memory tool names both; in a real Claude Code 2.1.358 the model is not given that sentence (seat h245's finding of 29 December, seen here for `memory_write`)
   either. A captured sentence that is no statement of the user's own is archived by Pi's agent and refused to the
   tool-only harness's, also under one name in both houses. (`OUTSIDE-use-protected-record-says-no-cause`,
   `OUTSIDE-use-protected-record-prototype`, `OUTSIDE-use-one-name-both-houses`)
2. A record that `memory_write` wrote under a category of its own cannot be corrected by Pi's or OpenCode's memory tool
   until the agent guesses a category; the refusal names seven, the README six, and two of the seven are refused next.
   (`OUTSIDE-use-revise-of-a-tool-record-names-seven-categories`, `OUTSIDE-use-foreign-category-prototype`)
3. A `correct` that changes no word takes a person's stale or disputed mark off through the contract's `write`, where
   Pi's and OpenCode's memory tool write nothing and say `unchanged`. (`OUTSIDE-use-equal-words-correct-lifts-a-stale-mark`,
   `OUTSIDE-use-mark-disputed-and-the-cure`)
4. A correction that the person types in Pi of a note that the tool-only harness wrote leaves that harness's kept pair
   at `missing`, where a typed correction of a typed rule answers `changed`; no text of the tool mode says to find
   again. (`OUTSIDE-use-typed-correction-of-a-tool-note-reads-missing`)
5. The README says that under OpenCode a server whose launch lists `write` writes unasked and names no way to be asked;
   OpenCode's own `permission` rule under the tool's published name asks. (`OUTSIDE-use-opencode-can-ask-before-memory-write`)
6. A person whose only harness calls tools has no command that shows what its agent recorded, corrected or retired, short
   of the operator's archive, export and restore. (`OUTSIDE-use-tool-only-person-cannot-see-what-was-written`)

What held: every retried write took effect once, 188 of 188 that were admitted (by the tool mode, the plain gateway,
`reference_writer`, a real OpenCode, a real Claude Code, and the plugins' memory tool on the same records), also behind a
dropped answer, a stopped daemon, an archive, an erase, a deadline of 2 to 6 ms and from three servers at once; none
took effect twice.

## To run

```bash
export PATH=/opt/node/line-24/bin:$PATH          # Node 24 first; Bun 1.3.14
bun install --frozen-lockfile
cargo build --release -p daemon --bin eidnara-host --locked
bun run --cwd packages/shm-native build:native && bun run build
(cd packages/e2e-tests && bun test tests/tool-mode-correction-of-a-typed-rule-pi.test.ts)
cargo test -p daemon --test portable_gateway --locked -- a_correct_of_equal_words
```

The rig's scripts name the seat's scratch directory (`S=` in `rig/env.sh`) and an install directory made by the
README's Install block; set both to run them elsewhere. `. rig/env.sh`, then `cell <label> '<bind>' '<calls>'` makes one
server of the tool mode and prints its answers and the count behind; `tool pi - '<steps>'` makes the plugins' calls;
`ccrun <cell> <allowed tools> <prompt>` makes one headless run of Claude Code once `rig/claude-peer.ts` listens.

## Limits

No model made a call: each harness's model was a script or the seat's driver. The real Pi, OpenCode and Claude Code
sessions are named in their rows; the Pi and OpenCode sessions ran over the repository's fixture daemon with its
scripted provider, Claude Code over the installed daemon with the seat's scripted model. The other cells ran over the
installed daemon, with no summarizer model, so no capture, review or ranked search was in them. The payload's eight
locked inputs came from the release `eidnara-2026.12.29` and not from `bun run inputs:fetch`. Claude Code 2.1.358 came
from npm into the seat's own home. One run a cell unless the table says more. One command of the seat started
`python3 --version` once, against the lead's bound; nothing used it (`requests/OUTSIDE-use-python-started-once.md`).
