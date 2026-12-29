OUTSIDE explore: the result table of the data root's checker (rules, roads, kills, what stays, cost)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h260 (explore, fields), 29 December 2026, host x86_64 (`uname -m`), 96 cores, the data roots on an XFS volume. Build: the default branch at `6b2eedd55`, release `eidnara-host`, the payload of `bun run payload:release`, Bun 1.3.14, Node 24.24.0. Branch `eid-outside/eid-1/outside-h260-fields`, directory `outside-h260/`: `RULES.md` (the list), `rootcheck/rootcheck.ts` (the checker), `rootcheck/plant.ts`, `evidence/tables.txt` (every root), `evidence/*.jsonl*` (the checker's JSON lines).

### 1. The list

56 rules of the form "for each X in this store there is exactly one Y in that one" (25 of the kernel store and its evidence objects, 1 of the erase, 3 of the Memory Store, 5 of the capture queue against the kernel, 7 of the session delete and the use records against both stores, 13 of the search projection and its lifecycle record against the kernel, 2 of the run files). 38 are breaks, 13 residue, 5 notes. Each stands in `RULES.md` with the line that makes it true, what can break it, and where the daemon checks it.

| Where the daemon checks the rule | Count | Rules |
| --- | --- | --- |
| at its start | 10 | K02, K03 (pages alone), K11, K12, K20, K22, M03, S12, F01, F02 |
| at a use (a read, a retry, a background pass) | 26 | K04, K07, K08, K09, K10, K14, K15, K16, K17, K19, K21, K24, K25, E01, Q02, X01, X03, S01, S02, S03, S05, S06, S08, S09, S10, S13 |
| nowhere found | 20 | K01, K05, K06, K13, K18, K23, M01, M02, Q01, Q03, Q04, Q05, X02, X04, U01, U02, D01, S04, S07, S11 |

The classification is two read-only lookups' reading of the source at this tip; I re-read eleven of their line citations and all eleven matched. "Not sure" counts as nowhere.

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
| 445 kills under load, each before the next start and behind it | section 3 | **U01** in 38 and 38 |
| A delete cut by a kill, then capture with a model (my run) | `hc-half-deleted`, `hc-after-week` | **U01** 1, Q03 60; then **Q05** 59, U01 1 |
| 20 OpenCode sessions deleted through OpenCode, the daemon killed 0 to 101 ms behind each (my run) | `week-hd-final` | clean, nothing left |
| An OpenCode session's delete cut by a kill, then a day of Pi alone (my run) | `hp-half-deleted`, `hp-after-pi-day` | **U01** for it, Q03 3 before and behind the day: Pi's capture did not take its jobs, and no memory names it |
| Seat h227's 22 roots of 29 December (deletes, erases, rebuilds, kills, on the tip of that morning) | `copies/*` | clean; S08 in 4, S11 in 11, X04 in 3 |

### 3. The kills

445 SIGKILLs of the product's daemon in 9 lineages (driver `drivers/kill/lineage.ts`): 307 at a random moment 0 to 3 s into a burst of load, 87 aimed 0 to 30 ms behind a `session.delete`, 51 in the first second behind a start. The load: OpenCode typing with source capture and `memory.auto_capture` (no model answers, so capture jobs wait), explicit writes, corrections and retirements, `session.delete`, reads; search admitted on every root. Each root goes on from kill to kill. Roots behind their start held 46 to 1,785 memories.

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
| every other rule (44) | 0 | 0 | 0 |

The one F01 behind a start is a copy taken from a daemon that had not ended (`evidence/k-NOTES.txt` names three such copies). The 38 roots of U01 are 22 sessions, each seen in 1 to 4 consecutive kills of its lineage. S13 spoke where a kill or the stop fell between the lifecycle's record of a replacement and the kernel's commit of it (`L3/k002`, `L7/k011`, `L2/k023`); each was gone at the next kill's copy.

No model answers in these 445 roots, so no kill there could cut a capture's commit. The 24 kills of the scripted week with a model did: in 2 of them the kill fell between the kernel's commit of a captured message and the queue's mark (Q02). The start with no model left both as they were. A short day with the model then marked each job at its receipt's commit (321 and 166) with its attempt count unchanged, the message's memory stood once before and behind (`mem_8991e8d4215d9dd02f29f85ff17ee58b`, born at commit 166), and the checker read both roots clean: the replay by receipt does what `RULES.md` says of Q02.

### 4. The counts the bet asked for

| | |
| --- | --- |
| Rules | 56 |
| Rules that a root of the product's roads ever broke | 22: 10 breaks (E01, U01, Q02, Q05, S01, S04, S05, S06, S07, S13), 8 residue (D01, F01, K12, K13, K22, Q03, S08, S11), 4 notes (F02, K25, Q04, X04) |
| Rules that read 0 on every root | 34 (28 breaks, 5 residue, 1 note) |
| Broken states that the next start repairs | F01, K12, K22, K25 |
| Broken states that stay behind the next start | Q02 (until the next capture pass, which ends it with no second memory), D01 (until OpenCode's next turn), E01 (until the erase is sent again), U01 and Q03 (until the delete is sent again), Q05 (for good), S13 behind a kill (until the lifecycle's next slices), S01, S04 to S07 and S13 behind a copy put back without all three directories (through every start and every `search` command I ran), K13, S08, S11 (until an erase or a rebuild), and the notes Q04, F02 |
| Planted breaks named by their rule | 56 of 56 (`evidence/plants.log`) |

What a person or an agent is told or given that is untrue, for each state that stays:

- **U01, Q03**: `memory.capture.status` counted 68 pending messages where 4 were a deleted session's (64 behind the second delete); `eidnara-host status` read healthy; nothing says that a delete stands half done. Finding `half-delete-comes-back`.
- **Q05**: thirty live memories, stored as the user's statements, from a session whose delete the kernel had recorded two minutes before; every later session of the project is given them. Same finding. The delete came over the wire from my client, which did not send it again; on OpenCode's own road the plugin's noted deletion closed the gap in 20 of 20 kills (finding `half-delete-opencode-road`).
- **S01**: `eidnara-host status` read healthy while the search was refused (`no_family`) and `search rebuild`, `disable` and `recover` each ended refused; 130 payloads (7,675 bytes) of memories that the restored kernel does not hold stay in a family that nothing selects. Finding `restore-leaves-search-dead`.
- **S04 to S07**: the same with a copy of `eidnara/context`: the daemon names the family `Corruption`, its rebuild spends its episodes without advancing, `search rebuild` answers `not_current`, and the status reads healthy. Finding `restore-context-variant`. The control, all three directories together, comes back admitted in 5 s: finding `restore-control`.
- **E01**: nothing untrue is told (the cut erase answered nothing or `pending`); the record shows in no list while its words stand in an object file and in the search file, and no file says that the erase is owed. Finding `erase-owed-nowhere`.
- **K13, S08, S11**: nothing untrue is told; text and files of ended things are kept with no owner. Finding `residue-no-pass-takes`.

The things the lead named, each with its count:

| Looked for | Rule | Seen |
| --- | --- | --- |
| evidence that no memory names and that nothing collects | K13 (and K09 for files with no row) | K13: 12,000 of 110,000 rows at 50,000 memories; K09: 0 files on every root |
| a memory whose evidence is gone | K14, K07 | 0 on every root |
| a search row for a memory that no longer stands, or the reverse, that stays behind a rebuild | S05, S06 | 0 on every root but the `context` restore (260 and 180, with no rebuild that advances); the text of ended rows (S08) goes at a rebuild |
| a queue entry for a session that was deleted | Q03 | 131 jobs in 38 of 445 killed roots; 60 in my half-delete run |
| two live heads of one chain | K05 | 0 on every root (5,000 corrections in `m50000`) |
| an approval of a revision that is gone | K17 | 0 on every root; the kill load's memories are the assistant's and carry no approval, so only seat h227's roots (1 to 26 approvals in 16 of them) and the root of my half-delete run (264) tested it |
| a count on a surface that the stores contradict | U01/Q03 | `pending` 68 against 64 |
| which rules would earn a place in `eidnara doctor` | | ten, finding `doctor-rules` |

### 5. The cost of a check

This host, warm page cache, the same build against itself three times each (spread 0.2 percent at 50,000):

| Root | Kernel objects | Evidence rows | Object files | Wall | Peak memory |
| --- | --- | --- | --- | --- | --- |
| 1,000 memories (1,100 revisions) | 5,504 | 2,200 | 1,100 | 0.21 s, 0.21 s, 0.21 s | 60 MB |
| 50,000 memories (55,000 revisions, kernel file 1.49 GB) | 275,004 | 110,000 | 55,000 | 13.74 s, 13.72 s, 13.74 s | 119 to 127 MB |

At 50,000: copy of the stores 0.13 s, derived tables 2.5 s, reading and hashing 55,000 object files 0.85 s, rules 10.2 s (SQLite's own check of the kernel file 3.0 s). The first run on a cold cache took 68 s (with an earlier, shorter rule list). Over the 445 killed roots behind their start: median 0.13 s, 95th percentile 0.50 s, largest 0.61 s.

### 6. What a pass leaves unestablished

The rules were written from the schema and two lookups in one afternoon; the lookups found twelve premises of the first list wrong or too wide (ten rules changed, two carry a note). A rule that read 0 shows that these roads did not break it. No model answered in the 445 kill roots; the kills under a model are 25, of one rig and one day's shape. No run cut power, moved a clock or filled a disk; the one run that put a part back alone is the `context` restore. The 50,000-memory root holds no sessions and no search. The kill load corrects and retires about half of its memories and deletes sessions far more often than a person does: the shares are the load's.
