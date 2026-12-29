OUTSIDE use: the table of wish by capability, part 2 of 2 (the evidence by source, the runs beside the day, the limits, the decisions)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h252 (use, usability). Part 1, `OUTSIDE-use-table-1`, says how the walk was made and holds the table and the counts. Here: what each of the four sources showed for each cell of the day, then the runs beside the day in a line each.

### The day, by source (Pi, then OpenCode, where they differ: "a / b")

The made-up words: typed rules `ostrava` (corrected to `plovdiv`), `zq17`, `kestrelbox`, `quillcheck` (start of the long session), `brindlemoor` (behind it); the tool's sentences `tamarisk` (revised to `wolfsbane`) and `orlaith`; the note `moonrake`; `SUM` is the mark of every summary. In the store's columns `S` is `context/store.db` with its log, `K` is `context/kernel/kernel.sqlite` with its log, `A` the kernel's artifact objects; a number is how often the word stood there; 43 or 44 files were read under `<data root>/eidnara`.

| cell | user file, and the harness's switch | conversation requests; Eidnara's tools in their lists | the next morning's first request | requests to the extractor / to the summarizer | the store's files behind the day |
|---|---|---|---|---|---|
| as shipped | setup's file | 26 / 27; `memory, note, reduce, search, todowrite` | block with 5 rules (`plovdiv`, `zq17`, `kestrelbox`, `quillcheck`, `brindlemoor`) | 26 / 31; 4 / 3 | rules in `S`, `K` and `A` (`plovdiv` S29 A2 K9 / S24 A2 K12); `ostrava` S1 A2 K9 / S1 A2 K6; `wolfsbane` A1 K4; `orlaith` A1 K4 / A1 K2; `moonrake` S2; `SUM` S43 / S34 |
| wish 1 | `memory.auto_capture: false`; `eidnara_memory` out at the harness | 23 / 24; `note, reduce, search, todowrite` | no block (nothing was ever stored) | 0; 4 / 3 | `ostrava` S1, `plovdiv` S1, `zq17` S1, `kestrelbox` S1, `quillcheck` S35 / S32, `brindlemoor` S4 / S5, `moonrake` S2, `SUM` S52 / S58; nothing in `K` or `A` |
| wish 2 | `memory.auto_capture: false` | 26 / 27; all five | no block | 0; 4 / 3 | as wish 1 in `S` (`quillcheck` S40 / S34, `SUM` S66 / S56), and the tool's sentences: `tamarisk` S2 A1 K3, `wolfsbane` A1 K1, `orlaith` A1 K2 |
| wish 3 | setup's file; `eidnara_memory` and `eidnara_search` out at the harness | 21 / 22; `note, reduce, todowrite` | block with 5 rules | 20 / 29; 4 / 3 | rules in `S`, `K`, `A` as shipped; no `tamarisk`, `wolfsbane`, `orlaith`; `moonrake` S2; `SUM` S37 / S38 |
| wish 4 | `memory.enabled: false` | 26 / 27; all five | no block | 0; 4 / 3 | `ostrava` S1, `plovdiv` S3 / S1, `zq17` S1, `kestrelbox` S1, `quillcheck` S42 / S33, `brindlemoor` S5, `moonrake` S2, `SUM` S66 / S56; nothing in `K` or `A` |
| wish 5 | `compaction.enabled: false` | 28; `memory, note, search, todowrite` | block with 5 rules | 28 / 30; 0 | rules in `S`, `K`, `A`; `ostrava` in `K` and `A` alone (A2 K3); `tamarisk` A1 K1; no `SUM` |

The tools' answers. `eidnara_memory` create, create, revise: `"outcome":"applied"`, `"served":"search_only"` as shipped and under wish 2 and 5; the scripted agent found no such tool under wish 1 and 3; `Error: Memory is disabled by configuration (memory.enabled = false in your own file …) …` under wish 4. `eidnara_note` write: `Saved session note #1.` in 12 of 12 cells. Search 1 (`staging host`): `Found 1 result` as shipped and under wish 2 and 5; `No results found` under wish 1; no tool under wish 3; the error under wish 4. Search 2 (the next morning's question): `Found 2 results … User stated: We always deploy from the branch named plovdiv.` as shipped and under wish 5; `No results found` under wish 1 and 2; no call under wish 3; the error under wish 4. The entries of the tools in a request: `eidnara_memory` 3,431 / 3,404 bytes, `eidnara_search` 1,864 / 1,856, `eidnara_note` 2,839 / 2,664, `eidnara_reduce` 1,585 / 1,614.

The fold. A summary stood in a request from long turn 5 (Pi) and 6 (OpenCode) in every cell but wish 5, where 8 long turns brought none and the requests grew to 591,414 / 622,091 bytes. `/eidnara-status` gave the daemon's own count, `Summaries of this session: 4 calls, …` in Pi and `3 calls, …` in OpenCode, and the proxy counted 4 and 3: the two agree in 10 of 10 folded cells.

What the status and the list said (the lines on memory; Pi's status has a count line that OpenCode's lacks in all 18 answers):

| cell | `/eidnara-status` | `/eidnara-memory-mark list` | `eidnara daemon status`, `eidnara doctor` |
|---|---|---|---|
| as shipped | `- Memories: 7, 2 by search alone` (Pi) / `**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.` | `7 memories of …, page 1 of 3.` / `block: User stated: …` | `Capture outcomes: … stored 70` / `73` |
| wish 1 | `- Memories: 0` (Pi) / `Automatic capture is off: it takes nothing from what you say in this session now.` | `… has no memory to list. … The daemon may read memory as off for this project. …` | `stored 0`; doctor: `Memory switches: … holds memory.auto_capture: false.` |
| wish 2 | `- Memories: 2 by search alone` (Pi) / the same sentence | `2 memories … not in block (written with the memory tool; a search finds it): The staging host is named wolfsbane.` | the same |
| wish 3 | `- Memories: 5` (Pi) / `Capture is on: …` | `5 memories … block: User stated: …` | `stored 70` / `73` |
| wish 4 | Pi: `- Memories: disabled` / `Memory is off (memory.enabled = false in your own file eidnara.jsonc), and nothing you say in this session is stored as a memory while it is off. Automatic capture is off: …`; OpenCode: `Automatic capture is off: …` alone | `Memory is disabled by configuration (…) (disabled)` | `stored 0`; Pi's doctor: `Memory switches: … holds memory.enabled: false.` |
| wish 5 | Pi: `**Compaction:** disabled (compaction.enabled is false). Pi's own compaction, if it is on, owns the context window.`; OpenCode: `**Compaction:** disabled at plugin startup (compaction.enabled is false) …` and `Daemon applied (session.status): OpenCode's native compaction folds`; `Capture is on: …` | `7 memories …` | `stored 84` / `80`; OpenCode's doctor: `WARN No compaction manager is active: Eidnara compaction is off and OpenCode auto-compaction is disabled` |

### The runs beside the day, a line each (records `out/<name>.json`)

- **The key taken out again, and the session of the off time gone on with** (`*-w2-b`, `*-w4-b`): 0 of the five rules typed while off were read; Pi said once `Eidnara takes what you say into memory again. … Capture passes over what you said while it was off. …`; the tool's sentences of wish 2 were still found.
- **Notes** (`*-ship-b`, `*-w1-b`, `*-w2-b`, `*-w4-b`): `eidnara_note` read with filter `all` in a new session answered `No session notes or conditional notes.` in 8 of 8; a note stays with its session and stays in `store.db`.
- **A second day on a root that holds a day's memory** (`*-x0`, `*-x1`, `*-x2`, `*-x4`): as shipped a typed correction replaced the rule, and in Pi a file that a message named and the agent read stood in the next block (`<NAMED_FILES>` / `README.md (the agent used it in 1 earlier session, …)`); with capture off no such line and no new rule; strict read-only (`x1`) and the correction that takes by no road (`x2`) are findings of their own; with memory off (`x4`) no block, 5 of 5 tool calls refused, and the 5 (Pi) and 2 (OpenCode) summarizer requests held none of the stored rules, as the README's row on `memory.auto_inject.enabled` says of `memory.enabled`.
- **Messages that wait, a reading under way, the project's file** (`*-q2`, `*-q4`, `*-q5`, `*-q6`, `*-m2`, `*-m4`, `*-p2`, `*-p4`): `OUTSIDE-use-what-waits-behind-a-switch`.
- **A summarizer that quotes nothing, and one that writes a `Constraint` line** (`*-t0`, `*-t2`, `*-t4`, `*-u2`): `OUTSIDE-use-fold-without-capture`.
- **The search hint with memory off** (`pi-x4`, `pi-x4-c`): 5 requests with `<eidnara-search-hint>` / `Your memory may contain …`; in `OUTSIDE-use-memory-off-tools-and-guidance-stay`.

### Limits

The day was run twice in each of its 12 cells, the second time on fresh roots: the two runs agree in 168 of 168 entries that the table rests on (the tools listed, the six tools' answers, whether a request went to the extractor, the number of requests to the summarizer, the long turn of the first summary, the rules in the next morning's block, which store held each word, the status's lines on memory, the number of turns). Of the runs beside the day, 20 were made twice on fresh roots (the rule behind a fold, the project's file, the messages that wait and are read, the correction on the second and third day): 74 of 74 entries alike (`rig/compare.ts`, `rig/compare2.ts`). The other runs were made once. One host, within about an hour and a half; every figure is a count and none a time. A scripted model: the records show what the product does with what a model answers, and not what a real model answers or how often it calls a tool unasked. Turns of 80 KB and four bytes a token, so the turn of the first summary is the script's. OpenCode without a terminal: its commands answered as the text of a request, and a notice that only a terminal shows was not seen. In 9 of the 12 cells the day's first request went out before the daemon was up (ten daemons were started at once), with the product's own notice; it carried no block and, in OpenCode, no section of Eidnara's. Words were counted in files as bytes; a compressed copy would not be found. The 48 hours, 7 days and 30 days that the README names were not waited for. No benefit was measured.

### Decisions that changed what the walk delivers

1. Built the tip, as the lead asked, and not the newest release's tag, which the README names.
2. Took seat h229's rig in place of a proxy written anew, and changed its scripted extractor and summarizer; the reason is time, and that its records are of the same form.
3. Where the README names no setting for a wish (wish 1 and 3), the person takes the harness's own tool switch; the cell is marked as a guess, and wish 1 was also walked with the README's key alone, which is wish 2's file.
4. The third of the three tool writes is an `eidnara_note` write, since a note is the write that no memory key reaches.
5. The day has 20 turns in Pi, 21 in OpenCode (its first summary comes one long turn later) and 22 where nothing folds (eight long turns at most).
6. A use seat changes no code: the branch holds the rig and the records alone.
