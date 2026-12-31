OUTSIDE explore: result table, part 1 of 2: the gate over every beginning of a history, the words under the data root, and the price of the prototype

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h402 (explore, system), 04:28 UTC on 31 December on, host x86_64 (`uname -m`), for the source's statement O3.3, its second and third parts. Default branch read at `97144c3e11`. Branch `eid-outside/eid-1/outside-h402-system`: `fd9befce0d` (tests that fail on the default branch), `90e8043ec1` (the prototype), `3b59f19b64`, `3ff8549cd0`, `343dd56b50` (the real harnesses), `60060bdda9` (two lines of the prototype tidied, no change of behavior). Part 2 has the real harnesses, the tree's runs and the cases against the statement.

### 1. What I tried, in order

| # | What I did | Where | What I saw |
|---|---|---|---|
| 1 | Every history of three requests (1,152 histories, 314 beginnings), a memory write asked at each step by a preview, against a reference of the documents | the daemon's in-process harness, default branch `97144c3e11`, debug build, Pi's rows | table 2, first block: 60 of 96 writes of a transient answer taken, 4 of 218 others refused |
| 2 | The two writes themselves (memory, note) in the step that answers a listed tool's result, three ways of showing the request, the data root searched | the same | table 3: 0 places where the request was shown whole, 5 in each other way |
| 3 | The prototype: the write names what its host has shown; the same 314 beginnings asked by three hosts in one run | the same harness, `90e8043ec1` | table 2: 0 of 96 taken; 18 or 79 of 218 others refused; a host that names nothing gets the default branch's answers |
| 4 | The reference written a second time, in TypeScript, apart from the test and without a daemon | `~/research/outside/reference.ts` | the same nine rows for three requests; the rows for four and five requests in table 5 |
| 5 | The words again with the prototype, and a control behind the answer | in-process, `90e8043ec1` | table 3: 0 places in each way; the control's writes taken and found |
| 6 | The three hosts again over histories of four requests (13,824 histories, 3,770 beginnings, 11,310 verdicts) | in-process, `90e8043ec1` with the count changed for the run | table 5, as far as the run has come when this is filed |
| 7 | The time of the plugin's one new read (the names behind a cut window) | a microbenchmark of its own, `~/research/outside/time-names.ts` | table 6 |

Part 2 goes on with rows 8 to 14.

### 2. The gate, by what the write names and what the daemon was shown of the request (three requests, 314 beginnings)

Each cell: refused / taken. "Answer" is a write of a step that is a transient answer by the documents' definition (96 beginnings); "other" is a write of any other step (218).

| What the write names | Shown: the array whole (105) | Shown: nothing, no pass reached the daemon (105) | Shown: a window that the array goes on behind (104) | All |
|---|---|---|---|---|
| nothing: the default branch at `97144c3e11`, answer | 32 / 0 | 4 / 28 | 0 / 32 | 36 / 60 |
| nothing: the default branch, other | 0 / 73 | 4 / 69 | 0 / 72 | 4 / 214 |
| nothing: the prototype's daemon, answer | 32 / 0 | 4 / 28 | 0 / 32 | 36 / 60 |
| nothing: the prototype's daemon, other | 0 / 73 | 4 / 69 | 0 / 72 | 4 / 214 |
| the shown end and each result behind it, answer | 32 / 0 | 32 / 0 | 32 / 0 | 96 / 0 |
| the shown end and each result behind it, other | 0 / 73 | 12 / 61 | 6 / 66 | 18 / 200 |
| as the plugins: one untold result behind a failed pass, answer | 32 / 0 | 32 / 0 | 32 / 0 | 96 / 0 |
| as the plugins, other | 0 / 73 | 73 / 0 | 6 / 66 | 79 / 139 |

Commands: `cargo nextest run --profile ci -p daemon --lib --locked outside_h402 --no-capture`, at `fd9befce0d` for the first two rows ("test result: FAILED ... finished in 98.37s") and at `90e8043ec1` for the other six ("test result: ok. 1 passed ... finished in 98.64s"). Records: `~/research/outside/runs/tip-gate-3-requests.nextest.log`, `runs/prototype-gate-3-requests-three-hosts.nextest.log`. One run each; the verdicts are answers of a daemon to fixed requests and no timing, and the prototype's run repeats the default branch's 314 verdicts for a write that names nothing.

### 3. The words of the two writes under the data root

The step that answers a listed tool's result writes "nine copper keys under the green stair" with the memory tool and with the note tool; then every file and cell under the data root is searched (`found_below`).

| Shown of the request | Default branch: memory, note, places | Prototype (the writes name what was shown): memory, note, places |
|---|---|---|
| the array whole | refused, refused, 0 | refused, refused, 0 |
| nothing | applied, saved, 5 | refused, refused, 0 |
| a window that ends ahead of the result | applied, saved, 5 | refused, refused, 0 |

The five places: `data/eidnara/context/store.db-wal`, `store.db:changefeed.full_row_snapshot`, `store.db:notes.content`, `kernel/kernel.sqlite-wal`, `kernel/kernel.sqlite:decisions.decision_payload`. With the prototype the test then gives the answer, shows it, and makes the same two writes in the next step: taken, and found in at least two places, so the scan sees the words. Records: `runs/tip-words.nextest.log`; the prototype's run is in the log of table 2.

### 4. The price of the prototype: writes refused though no answer is under way

| Cause | Behind a failed pass | Behind a cut window | A host that names each result | The plugins |
|---|---|---|---|---|
| a result waited at the shown end, and a step behind that end has answered it | 4 | 6 | refused (10) | refused (10) |
| a listed tool's result stands behind the shown end, and a step behind it has answered it | 8 | 0 | refused (8) | refused (8) |
| nothing behind the shown end can hide a result | 61 | 66 | taken | 61 refused (the plugin reads nothing behind a failed pass), 66 taken |
| all | 73 | 72 | 18 of 218 | 79 of 218 |

The default branch refuses 4 of the 218 (the first row's 4 behind a failed pass: a wait that went stale). The split is the TypeScript reference's (`runs/reference-3.txt`), whose totals equal the daemon's in table 2.

### 5. Longer histories

The reference alone, without a daemon (`bun reference.ts 4`, `bun reference.ts 5`):

| Requests | Histories, beginnings | Answers / others | Names nothing: answers taken, others refused | Names each result: answers taken, others refused | As the plugins: answers taken, others refused |
|---|---|---|---|---|---|
| 3 | 1,152; 314 | 96 / 218 | 60, 4 | 0, 18 | 0, 79 |
| 4 | 13,824; 3,770 | 1,230 / 2,540 | 744, 84 | 0, 342 | 0, 943 |
| 5 | 165,888; 45,242 | 15,000 / 30,242 | 8,944, 1,224 | 0, 4,716 | 0, 11,311 |

The daemon's own run over four requests was started at 05:49 UTC and was at about 24,000 of some 34,500 passes at 06:20; its table goes into a request of its own when it ends, or the note says that it did not.

### 6. The plugin's one new read, timed alone

`bun time-names.ts`, 200 rounds a size, two passes of the script: the names on the results in 1,000 rows of OpenCode with four parts each take a median 0.06 ms in the first pass and 0.04 ms in the second; in 10,000 rows 0.37 and 0.36 ms; Pi's rows about 0.4 times that. It leaves out the copy of the slots behind the window, which is the harness's own `liveWindow`. More than 1,024 results behind a window are named as one untold result. The daemon's side adds one digest of an id to a pass and one comparison to a write; I timed neither. Record: `runs/time-names.txt`.
