# Outside seat h373 (use, ergonomics; statement O5.1)

"May it write that?": the person's own say over the agent's `eidnara_memory` call, with each means that OpenCode
1.19.6 and Pi 1.10.0 give a person, on a build of the default branch at `8bd2fd9e83`. Host x86_64, 30 December 2026,
20:55 UTC onward. No pull request belongs to this branch.

## What stands here

| Path | Holds |
| --- | --- |
| `result-table.md` | one row a rule, with the questions, the writes and the count of memories, at the tip's plugins and at the prototype's; written by `rig/table.ts` from `records/*-final.jsonl` |
| `records/` | one JSON line a call, as the runs wrote them: `*-tip-final`, `*-prototype-final` and the earlier runs; `*.verdicts.txt` are the pass and fail lines of the final runs |
| `rig/say-opencode.test.ts` | real `opencode serve` under one rule a server; counts the questions at `GET /permission`, answers them, reads the tool part, counts with `eidnara-host workspace show` |
| `rig/say-pi.test.ts`, `rig/pi-with-args.mjs` | real Pi in RPC mode, started as the person's `pi`: Eidnara from `packages`, the person's extension from `~/.pi/agent/extensions/gate.ts`, Pi's switches from its settings or command line |
| `../../packages/opencode-plugin/src/tools/eidnara-memory/tools.ts` | prototype 1: a write of the memory tool asks OpenCode for the user's permission, with the action as its pattern |
| `../../packages/pi-plugin/src/tools/eidnara-search.ts` | prototype 2: `eidnara_search` carries `readOnlyHint` |

## The findings, as filed with the lead

1. A person who tells OpenCode to ask before the memory tool is never asked: 4 forms of the rule, 20 writes, 0
   questions, 20 applied. In Pi the same wish, said in an extension, is held. (`OUTSIDE-use-ask-never-asks`)
2. With the tool switched off by the README's own switch, OpenCode's model is still told 13 times in the system text
   to save with it, and a call is answered in words about invalid arguments. (`OUTSIDE-use-told-to-save-with-a-tool-it-lacks`)
3. Pi's documented approval gate asks before a search and a `get` as before an archive: Eidnara's tools carry no
   hints, and `eidnara_memory` is one tool for reads and writes. (`OUTSIDE-use-pi-gate-asks-before-reads`)
4. Under the person's `"permission": "deny"` OpenCode with Eidnara still names `task` to the model, and the refusal
   shows the id of Eidnara's hidden agent. (`OUTSIDE-use-deny-all-leaves-task`)
5. The prototype and what it changes in the table. (`OUTSIDE-use-ask-prototype`)

## To run the tables

```bash
export PATH=/opt/node/line-24/bin:$PATH          # Node 24 first; Bun 1.3.14; OpenCode 1.19.6 on the PATH
bun install --frozen-lockfile
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked
cargo build -p daemon --bin eidnara-host --locked
bun run --cwd packages/shm-native build:native && bun run --cwd packages/shm-native build:js
bun run --cwd packages/opencode-plugin build && bun run --cwd packages/pi-plugin build
cd packages/e2e-tests
export EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=$PWD/../../target/debug/examples/direct_host_fixture
H373_RECORDS=/path/to/opencode.jsonl bun test $PWD/../../outside/h373/rig/say-opencode.test.ts   # about 4 minutes
H373_RECORDS=/path/to/pi.jsonl bun test $PWD/../../outside/h373/rig/say-pi.test.ts               # about 30 seconds
```

`H373_ONLY=<part of a rule's name>` runs the rules whose name holds it; `controls`, `delegated`, `command`,
`headless` and `denyall` name the other groups of the OpenCode file. `H373_SENTENCES=<file>` writes the lines of each
first request that name `eidnara_memory` outside the tool's own declaration.

At the tip's plugins 8 of OpenCode's 32 tests fail (the four `ask` rules, the two rules by action, the control's
second half and the subagent under `ask`) and 1 of Pi's 10 (the gate of Pi's documents, `reads: [1, 1]`). At this
branch's head OpenCode's 32 pass and Pi's one still fails with `reads: [0, 1]`: the question before `get` stays. For
the tip's plugins put `origin/main`'s copy of the two prototype files in place and build the two plugins again.

## Limits

The model was the repository's scripted mock provider: nothing here says what a real model does at a refusal. The
questions were counted at `opencode serve`'s `GET /permission` and at Pi's RPC lines; no terminal of either harness was
opened. A debug build of the daemon served. The final table is one run a build; each cell of the main tables ran at
least twice at the tip's plugins and twice at the prototype's over the bet, with the same counts. A typed correction
(automatic capture) under these rules was not run. Pi 1.10.0 and OpenCode 1.19.6 alone were run.
