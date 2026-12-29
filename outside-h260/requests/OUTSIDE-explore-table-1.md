OUTSIDE explore: the result table of the data root's checker (rules, roads, kills, what stays, cost)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h260 (explore, fields), 29 December 2026, host x86_64 (`uname -m`), 96 cores, the data roots on an XFS volume. Build: the default branch at `6b2eedd55`, release `eidnara-host`, the payload of `bun run payload:release`, Bun 1.3.14, Node 24.24.0. Branch `eid-outside/eid-1/outside-h260-fields`, directory `outside-h260/`: `RULES.md` (the list), `rootcheck/rootcheck.ts` (the checker), `rootcheck/plant.ts`, `evidence/tables.txt` (every root), `evidence/*.jsonl*` (the checker's JSON lines).

### 1. The list

57 rules of the form "for each X in this store there is exactly one Y in that one" (25 of the kernel store and its evidence objects, 1 of the erase, 3 of the Memory Store, 5 of the capture queue against the kernel, 7 of the session delete and the use records against both stores, 14 of the search projection and its lifecycle record against the kernel, 2 of the run files). 39 are breaks, 13 residue, 5 notes. The 57th, S14, came in the seat's last hour and was read on the 80 roots still held, not on the kill roots. Each stands in `RULES.md` with the line that makes it true, what can break it, and where the daemon checks it.

| Where the daemon checks the rule | Count | Rules |
| --- | --- | --- |
| at its start | 10 | K02, K03 (pages alone), K11, K12, K20, K22, M03, S12, F01, F02 |
| at a use (a read, a retry, a background pass) | 27 | K04, K07, K08, K09, K10, K14, K15, K16, K17, K19, K21, K24, K25, E01, Q02, X01, X03, S01, S02, S03, S05, S06, S08, S09, S10, S13, S14 |
| nowhere found | 20 | K01, K05, K06, K13, K18, K23, M01, M02, Q01, Q03, Q04, Q05, X02, X04, U01, U02, D01, S04, S07, S11 |

The classification is two read-only lookups' reading of the source at this tip, and mine for the four rules that I added behind my runs (K25, Q05, E01, S13, S14); I re-read eleven of the lookups' line citations and all eleven matched. "Not sure" counts as nowhere.

### 2. The roots, by road

Each root was made by the product's own roads, stopped, copied, and read by the checker. "Clean" means no break rule broken; residue and notes are named.

| Road | Root | What the checker read |
| --- | --- | --- |
| Fresh start and stop | `fresh` | clean, nothing left |
| 1,000 memories through the `eidnara_memory` executor, 100 corrected, 20 retired | `m1000` | clean; K13 240 |
| 50,000 memories, 5,000 corrected, 1,000 retired | `m50000` | clean; K13 12,000 |
| Seat h203's scripted week, two days (40 sessions in Pi and OpenCode, 64 typed rules, capture through a scripted model, 4 OpenCode sessions deleted) | `week` | clean, nothing left |
| A fold | the same root: 20 summarizer calls a day, 152 history segments | clean |
| The week killed 15 s into a day; then a start, 30 s, a stop | `week-killed-before`, `-after` | before: F01 and two unapplied logs; behind the start: clean |
| 24 more such kills, 2 to 30 s into a day, the model offering a memory for each user message (75 to 218 memories stored at the kill) | `mk1` to `mk24`, `-before` and `-after` | **Q02** in 2 of 24 before the start and behind it (a job waiting beside its kernel receipt); K12 in 2 before (94 files), 0 behind; D01 in 1 (a note of a delete that had completed) |
| 12 OpenCode sessions typed with source capture, 5 deleted by `session.delete` | `session-delete-pre`, `session-delete` | clean, nothing left (48 object files before, 28 behind) |
| 20 records erased (`erase_decision`) | `erase-decision` | clean; K13 218 |
| One workspace's memory deleted (`erase_project`) | `erase-project` | clean; K13 32 |
| Search admitted, 240 memories, 20 corrected, 20 retired; then `eidnara-host search rebuild` | `search-rebuild-pre`, `search-rebuild` | clean; before: S08 40; behind: S08 0, S11 2, K13 80 |
| The README's way back with a copy of `eidnara/context` (no search) | `restore-pre-start`, `restore` | clean; K13 144 |
| A copy of `eidnara` put back beside an admitted search (my run) | `rss-pre-start`, `rss-after` | **S01 and S13 broken** before the start and behind it; S11 1 |
| A copy of `eidnara` and `search-families` put back, `search-lifecycle` left (my run) | `rsw-pre-start`, `rsw-after` | **S13 broken** before the start and behind it, and no other rule |
| The control: `eidnara`, `search-families` and `search-lifecycle` put back together (my run) | `rsa-pre-start`, `rsa-after` | clean; the search admitted 5 s behind the start |
| A copy of `eidnara/context` put back beside an admitted search (my run) | `rsc-pre-start`, `rsc-after` | **S04, S05 (260), S06 (60, then 180), S07 (260) broken** before the start and behind it; S13 before it |
| Release `eidnara-2026.12.28.4` (`a932e6fb7f44`) writes 300 memories and 6 sessions, the tip starts it once | `update-pre`, `update` | clean; K13 144 |
| 16 erases of a record, each cut by a kill 0 to 120 ms behind its send and then sent again; one more cut and left (my run) | `ek-final`, `ek-half-after` | clean once each erase was carried to `done`; **E01 broken** (the object file and the search payload) for the one left, behind the next start |
| Two or three daemon lives in a row, each ended by a kill inside the restart's rebuild of the search (my runs `sn`, `sh`, `si`, `sj`; controls `sf`, `sg` with clean stops and `sm` with one kill) | `sn-final`, `sh-`, `si-`, `sj-blocked` and `-final` | **S14 broken** behind the next start, 40 new memories and `search rebuild`; the controls clean |
| 445 kills under load, each before the next start and behind it | section 3 | **U01** in 38 and 38; the search's checkpoint standing for good in all eight lineages |
| A delete cut by a kill, then capture with a model (my run) | `hc-half-deleted`, `hc-after-week` | **U01** 1, Q03 60; then **Q05** 59, U01 1 |
| 20 OpenCode sessions deleted through OpenCode, the daemon killed 0 to 101 ms behind each (my run) | `week-hd-final` | clean, nothing left |
| An OpenCode session's delete cut by a kill, then a day of Pi alone (my run) | `hp-half-deleted`, `hp-after-pi-day` | **U01** for it, Q03 3 before and behind the day: Pi's capture did not take its jobs, and no memory names it |
| Seat h227's 22 roots of 29 December (deletes, erases, rebuilds, kills, on the tip of that morning) | `copies/*` | clean; S08 in 4, S11 in 11, X04 in 3 |

### 3. The kills

445 SIGKILLs of the product's daemon in 9 lineages (driver `drivers/kill/lineage.ts`): 307 at a random moment 0 to 3 s into a burst of load, 87 aimed 0 to 30 ms behind a `session.delete`, 51 in the first second behind a start. The load: OpenCode typing with source capture and `memory.auto_capture` (no model answers, so capture jobs wait), explicit writes, corrections and retirements, `session.delete`, reads; the search admission installed on every root. Before the load of 388 of the kills the helper asked the search's admission: `admitted` 323, refused `no_family` 64, `coverage_stale` 1. Each root goes on from kill to kill. Roots behind their start held 46 to 1,785 memories.

| Rule (kind) | Roots broken before the next start, of 445 | Behind the start, 3 s and a clean stop, of 445 | Sum of breaks before / behind |
| --- | --- | --- | --- |
| F01 run record says a daemon runs (residue) | 445 | 1 | 445 / 1 |
| K12 files in `artifacts/tmp` (residue) | 69 | 0 | 180 / 0 |
| K22 open ingestion reservations (residue) | 32 | 0 | 115 / 0 |
| K25 a live memory without its descriptors (note) | 7 | 0 | 8 / 0 |
| S13 the search lifecycle's record ahead of the kernel (break) | 2 | 3 | 4 / 6 |
| U01 half-deleted session (break) | 38 | 38 | 38 / 38 |
| Q03 waiting capture job of a deleted session (residue) | 38 | 38 | 131 / 131 |
| K13 never-expiring evidence that no live row names (residue) | 443 | 444 | 402,822 / 415,593 |
| S08 payloads of ended search rows (residue) | 306 | 306 | 3,000 / 3,000 |
| S11 family directories beside the selected one (residue) | 442 | 442 | 6,211 / 6,211 |
| Q04 waiting job of a session with no record (note) | 281 | 281 | 1,083 / 1,083 |
| F02 a store with an unapplied log (note) | 445 | 407 | 1,233 / 413 |
| every other rule of the 56 read here (44) | 0 | 0 | 0 |

The one F01 behind a start is a copy taken from a daemon that had not ended (`evidence/k-NOTES.txt` names three such copies). The 38 roots of U01 are 22 sessions, each seen in 1 to 4 consecutive kills of its lineage. S13 spoke where a kill or the stop fell between the lifecycle's record of a replacement and the kernel's commit of it (`L3/k002`, `L7/k011`, `L2/k023`); each was gone at the next kill's copy.

What no rule of the 56 named, and S04's note carried: in each of the eight lineages with a search the projection's checkpoint moved for the last time between kill 19 and kill 27 and stood through the 28 to 37 kills that followed (257 of 438 kills), 2,234 to 3,032 commits behind the tip at the end. Two lives in a row that end inside the restart's rebuild leave it one episode short of its allowance of three, and the record then waits for its deadline or the operator. Finding `search-frozen-behind-short-lives`, with the rule S14 that names it.

No model answers in these 445 roots, so no kill there could cut a capture's commit. The 24 kills of the scripted week with a model did: in 2 of them the kill fell between the kernel's commit of a captured message and the queue's mark (Q02). The start with no model left both as they were. A short day with the model then marked each job at its receipt's commit (321 and 166) with its attempt count unchanged, the message's memory stood once before and behind (`mem_8991e8d4215d9dd02f29f85ff17ee58b`, born at commit 166), and the checker read both roots clean: the replay by receipt does what `RULES.md` says of Q02.

Sections 4 to 6 (the counts the bet asked for, the cost of a check, what a pass leaves unestablished) stand in the request `OUTSIDE-explore-table-2`.
