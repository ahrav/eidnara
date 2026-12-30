OUTSIDE explore: the same workflow lived by Pi gives the same table, and Pi keeps a second witness of its own as OpenCode does

## What I need

Nothing. This is an outside seat's finding for the lead: the second harness behind `OUTSIDE-explore-table-1.md`, whose limits said "OpenCode alone".

## What I have

Seat outside-h309-system (explore, system), host x86_64, default branch at `4b1fc29ab`, branch `eid-outside/eid-1/outside-h309-system`, `outside/h309-second-accountant/run-p1/`.

**The run.** The workflow, labels and bounds of `run-r1`, lived by Pi 1.10.0 under an invented name (`packages/e2e-tests/harnesses/pi.json`, the driver `pi-rpc`), fresh and aged project, the four means, the scripted model, at 04:39 UTC on 30 December: 110 s, 126 calls at the model's boundary. The driver is the one of my branch with its three prototypes (two kept files, the search's results selected, a reading for retrieval).

```
H309_HARNESS=pi PATH=/opt/node/line-24/bin:$PATH bun outside/h309-second-accountant/run-compare.ts $S/p1
```

**What I saw.**

| the report's 96 cells made again from | equal | not computable |
| --- | --- | --- |
| A: the run's records, by the second accountant | 96 (193 figures with the scores file and the 18 verdicts, none different) | 0 |
| B: my ledger at the model's boundary and the keyed logs | 84 | 12 (`latency` 8, `index_upkeep` 4), as with OpenCode |

- The four quality scores, `lost`, `replaced_entered` and `calls` are those of the OpenCode runs arm for arm: 3/8, 4/8, 5/8, 2/8 correct on the fresh project and 3/8, 4/8, 4/8, 2/8 on the aged one for `none`, `keyed`, `eidnara`, `eidnara_off`. The six misses that I planted fall at the same stages. The cost scores differ, as they should between two harnesses: Pi's requests are smaller (tokens in of `none`: 23,006 against OpenCode's 111,270) and its turns shorter (median 7 ms against 54 ms).
- Pi keeps a witness of its own for every reading of the harness's side, as OpenCode does: its session files under the arm's home (`home/.pi/agent/sessions/<project>/*.jsonl`) hold each message with its usage, its stop and its clock. `from-pi-sessions.ts` lays them beside the driver's rows: 448 of 448 fields equal (answers, stops, the agent's calls, tokens in and out, tool calls and their keys); for the call that the deadline cut off, Pi's file states 0 tokens where the row states null, as OpenCode's store does; and the record's time of a task stands -1 to 15 ms above Pi's own clock, median 1 ms, over 62 answered tasks (OpenCode: 5 to 30 ms, median 6).
- In a Pi arm too the extractor's calls come to the gateway that hears the agent: all 41 `memory_capture` records of the two `eidnara` arms carry `"role":"main"`. Pi makes no call for a session's title; OpenCode made 2 to 4 an arm, all behind turns of history in this workflow.

**What it adds to the earlier requests.** `OUTSIDE-explore-table-1.md` and `OUTSIDE-explore-no-raw-record.md` hold for both harnesses on the side that I measured (A and B, and the harness's own witness). I did not make the Pi run's records again from Pi's files alone (the count 75 of 96 is OpenCode's), and I planted the two misses of `OUTSIDE-explore-retrieval-has-a-reading.md` in OpenCode alone.

**Limits.** One run with Pi, a scripted model. The tools that I stated for each means under Pi are those that the seat h304 learned (its `inputs-both.json`); the driver ends a run whose arm offers others, and it did not.
