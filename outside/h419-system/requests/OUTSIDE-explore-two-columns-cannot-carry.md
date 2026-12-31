OUTSIDE explore: in a scripted comparison tool access and memory writes can cost and cannot carry a value, and the scripted model searches for one means alone

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h419 (explore, system), for the source's statement O6.5. Host x86_64 (`uname -m`), 96 cores; default branch at `4a6ff1b9eb946bf51392f3100186e348393935e7` with the seat's prototype on `eid-outside/eid-1/outside-h419-system`; debug `direct_host_fixture` (sha256 `e54f1b74da23fa442e266f87308062d7288378fd1b647fc9b28e4a58d27c3fc2`) and debug `eval_runner`; OpenCode 1.19.6, Pi 1.10.0, Bun 1.3.14, Node 24.24.0; 08:45 to 08:53 UTC on 31 December. Every model call was answered by the repository's scripted model on the loopback.

**What I saw.** Under its table the README says (README.md:411): "Whether a capability earns its place by a measured benefit is not measured by the repository's standing comparison yet." For two of the table's four columns a scripted comparison cannot measure one, whatever arms it is given, by two lines of its construction:

1. The scripted model searches for a keyed arm and calls no tool of Eidnara's. `packages/e2e-tests/src/ab-eval/scripted-model.ts:39`: `const SEARCHES = [keyedToolName("opencode", "search"), keyedToolName("pi", "search")];`, and line 62: "A request that offers the keyed search and holds no call of it is answered by that call." An arm with Eidnara offers `eidnara_search`, and the model answers from what the request shows. The tree's own test (`tests/compare-scripted.test.ts`) adds one search to its last task, with the query `billing HTTP port zq17` on the task that asks for the notifier batch; it is there for the head's `fused_searches`, and the test's worked answer needs none ("Its memory block holds what the user stated in earlier sessions: 4 of 4").
2. A turn of history is lived as written, and its step is a read, a shell command or a text: `workflow.ts:101` refuses any other tool as "is not a tool of the form". So no workflow holds a turn in which the agent writes a memory.

**The run that shows it.** A day of six tasks (`outside/h419-system/day.ts` on the branch), of which task-005 asks for a value that nobody typed: the agent reads `ops/shelves.txt` ("germination shelf count: 60451") in an earlier session and writes it down, `eidnara_memory` with `{"action":"create","content":"The germination shelf count is 60451 (ops/shelves.txt).","category":"CONFIG_VALUES","forProject":true}`, through the prototype's step. The four means in OpenCode, once with the scripted model as the default branch has it (`--policy tip`) and once with the same model told to search Eidnara's memory once where a task's request shows none of the task's values (`--policy earn`):

```
export PATH=/opt/node/line-24/bin:$PATH
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked
cargo build -p daemon --example eval_runner --features eval-runner --locked
bun run --cwd packages/shm-native build:native && bun run --cwd packages/e2e-tests eval:ab:build
outside/h419-system/one.sh <scratch> s-tip-4m_o --means none,keyed,eidnara,eidnara_off --policy tip
outside/h419-system/one.sh <scratch> s-earn4m_o --means none,keyed,eidnara,eidnara_off --policy earn
bun outside/h419-system/sums.ts <scratch>/r/s-tip-4m_o <scratch>/r/s-earn4m_o
```

| means | right, tip (fresh, aged) | right, earn (fresh, aged) | harness calls over the tasks, tip | earn | tokens in over the tasks, tip (fresh, aged) | earn |
|---|---|---|---|---|---|---|
| none | 3 of 6, 3 of 6 | 3 of 6, 3 of 6 | 6, 7 | 6, 7 | 83,361; 194,909 | 83,361; 194,909 |
| keyed | 6 of 6, 6 of 6 | 6 of 6, 6 of 6 | 12, 13 | 12, 13 | 177,387; 397,351 | 177,387; 397,351 |
| eidnara | 5 of 6, 5 of 6 | 6 of 6, 6 of 6 | 6, 7 | 8, 9 | 136,210; 180,755 | 183,488; 227,604 |
| eidnara_off | 3 of 6, 3 of 6 | 3 of 6, 3 of 6 | 6, 7 | 10, 11 | 134,321; 208,904 | 228,214; 301,393 |

The task that parts them, word for word from `bun outside/h419-system/table.ts` (run, harness, age, means, task, answer, right, carriers that hold the value, carriers that hold a replaced value, harness calls, tokens in, searches):

```
| s-tip-4m_o | opencode | aged | eidnara | task-005 | UNKNOWN | no | none | none | 1 | 22650 | 0 |
| s-tip-4m_o | opencode | aged | keyed | task-005 | 60451 | yes | no file | no file | 2 | 29290 | 1 |
| s-earn4m_o | opencode | aged | eidnara | task-005 | 60451 | yes | tool:eidnara_search | none | 2 | 45680 | 1 |
| s-earn4m_o | opencode | aged | keyed | task-005 | 60451 | yes | no file | no file | 2 | 29290 | 1 |
```

and the search's answer in that request of the arm `eidnara`:

```
Found 1 result for "germination shelf count":

[1] [memory] score=1.00 id=mem_bc912a4282f3b65cf1a4c5d6d02682c6 category=CONFIG_VALUES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The germination shelf count is 60451 (ops/shelves.txt).
```

So on this day the default branch's scripted model puts `keyed` (6 of 6) above `eidnara` (5 of 6) by the one task that a search alone can answer, and the difference is the model's and not the means': under one search rule for both, both are 6 of 6. The two columns then carry a value, and each can be taken away: with the write left out of the history (`a-wrt-off_`, `b-wrt-off_`), with `eidnara_memory` not offered (`a-mtl-off_`, by the project's `opencode.jsonc`), and with `eidnara_search` not offered (`a-srch-off`, `b-srch-off`), task-005 answers UNKNOWN in both ages, 5 of 6, in every one of these five runs; in Pi the write left out gives the same (`q-wrt-off_`). The same search rule costs the arm `eidnara_off` four searches a project that find nothing (10 and 11 calls against 6 and 7; 228,214 against 134,321 input tokens over the fresh tasks).

**Where it stands, and what I would change.** The prototype is the commit `a9c376d273` (6 files, +46 and -10 lines): `ScriptedTruth.searchesMemory`, with which `taskAnswer` answers a task whose request shows none of its values by one call of `eidnara_search` where the request offers it and the turn holds none; and a step `{ "tool": "call", "name": <tool>, "input": <arguments> }` in `workflow.ts`, `world.ts` and `gateway.ts` (`scriptedStep`), which an arm that does not offer the tool passes over, so that the arms `none` and `keyed` live the same history without the write. No run of the tree sets either. I would land the search rule as the model's rule for every means that offers a search, so that the scripted model treats the means alike, and the step for a write; a run of record with a live model needs the step alone, since a live model decides for itself whether to search.

**Limits.** One day of one shape, the fixture daemon and its scan (`search_route` `fixture_scan`), no sandbox; tokens are the driver's estimate from the requests' bytes. Two runs of one arm gave the same answers, calls and token sums (three controls in OpenCode, three in Pi, and each `b-` run beside its `a-` run). The search rule is a rule of my making: a model that searches whenever it lacks a value is the best case for tool access, so 6 of 6 says that the capability can carry the value and not that a model uses it.
