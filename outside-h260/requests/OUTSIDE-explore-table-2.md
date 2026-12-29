OUTSIDE explore: the result table of the data root's checker, second part (the counts, what stays and what is then told, the cost, the limits)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h260 (explore, fields), 29 December 2026, host x86_64 (`uname -m`), 96 cores, the data roots on an XFS volume. Build: the default branch at `6b2eedd55`, release `eidnara-host`, the payload of `bun run payload:release`, Bun 1.3.14, Node 24.24.0. Branch `eid-outside/eid-1/outside-h260-fields`, directory `outside-h260/`: `RULES.md` (the list), `rootcheck/rootcheck.ts` (the checker), `rootcheck/plant.ts`, `evidence/tables.txt` (every root), `evidence/*.jsonl*` (the checker's JSON lines).

Sections 1 to 3 (the list, the roots by road, the kills) stand in the request `OUTSIDE-explore-table-1`.

### 4. The counts the bet asked for

| | |
| --- | --- |
| Rules | 57 |
| Rules that a root of the product's roads ever broke | 23: 11 breaks (E01, U01, Q02, Q05, S01, S04, S05, S06, S07, S13, S14), 8 residue (D01, F01, K12, K13, K22, Q03, S08, S11), 4 notes (F02, K25, Q04, X04) |
| Rules that read 0 on every root | 34 (28 breaks, 5 residue, 1 note) |
| Broken states that the next start repairs | F01, K12, K22, K25 |
| Broken states that stay behind the next start | Q02 (until the next capture pass, which ends it with no second memory), D01 (until OpenCode's next turn), E01 (until the erase is sent again), U01 and Q03 (until the delete is sent again), Q05 (for good), S13 behind a kill (until the lifecycle's next slices), S01, S04 to S07 and S13 behind a copy put back without all three directories (through every start and every `search` command I ran), S14 (through every start and `search rebuild`, until the record's deadline of 4 hours or an operator), K13, S08, S11 (until an erase or a rebuild), and the notes Q04, F02 |
| Planted breaks named by their rule | 57 of 57 (`evidence/plants.log`: 56 in one run; S14 in a run of its own on another base root, the first base being removed by then) |

What a person or an agent is told or given that is untrue, for each state that stays:

- **U01, Q03**: `memory.capture.status` counted 68 pending messages where 4 were a deleted session's (64 behind the second delete); `eidnara-host status` read healthy; nothing says that a delete stands half done. Finding `half-delete-comes-back`.
- **Q05**: thirty live memories, stored as the user's statements, from a session whose delete the kernel had recorded two minutes before; every later session of the project is given them. Same finding. The delete came over the wire from my client, which did not send it again; on OpenCode's own road the plugin's noted deletion closed the gap in 20 of 20 kills (finding `half-delete-opencode-road`).
- **S01**: `eidnara-host status` read healthy while the search was refused (`no_family`) and `search rebuild`, `disable` and `recover` each ended refused; 130 payloads (7,675 bytes) of memories that the restored kernel does not hold stay in a family that nothing selects. Finding `restore-leaves-search-dead`.
- **S04 to S07**: the same with a copy of `eidnara/context`: the daemon names the family `Corruption`, its rebuild spends its episodes without advancing, `search rebuild` answers `not_current`, and the status reads healthy. Finding `restore-context-variant`. The control, all three directories together, comes back admitted in 5 s: finding `restore-control`.
- **S14**: `eidnara-host status` read healthy while `search status` said the rebuild blocked ("every episode of the allowance is consumed"), `retrieval.query` answered `lane_unavailable` and `search rebuild` answered `not_current`. In the kill runs the search read `admitted` before 165 of 230 asked loads of the standing stretch; in that state made again (run `sj`) `retrieval.query` answered with a ranking that held none of the 30 live memories stored behind the block (21 of 30 on the control) and none of the retired ones. Finding `search-frozen-behind-short-lives`.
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

This host, the same build against itself (the checker of 56 rules, before S14, one file read, was added). Warm page cache, three times each (spread 1.0 percent at 50,000):

| Root | Kernel objects | Evidence rows | Object files | Wall | Peak memory |
| --- | --- | --- | --- | --- | --- |
| 1,000 memories (1,100 revisions) | 5,504 | 2,200 | 1,100 | 0.22 s, 0.22 s, 0.22 s | 60 MB |
| 50,000 memories (55,000 revisions, kernel file 1.49 GB) | 275,004 | 110,000 | 55,000 | 14.06 s, 14.16 s, 14.02 s | 119 to 126 MB |

At 50,000, warm: copy of the stores 0.13 s, derived tables 2.5 s, reading and hashing 55,000 object files 0.85 s, rules 10.6 s (SQLite's own check of the kernel file 3.0 s). Cold (every file of the root advised out of the page cache before the run, `fincore` reading 0 bytes of the kernel file resident): 50.48 s, 50.65 s and 50.46 s at 50,000 (117 to 119 MB), of which the copy is 4.9 s, the derived tables 2.5 s, the 55,000 object files 32.5 s and the rules 10.5 s; 0.96 s twice at 1,000. Over the 445 killed roots behind their start: median 0.13 s, 95th percentile 0.50 s, largest 0.61 s.

### 6. What a pass leaves unestablished

The rules were written from the schema and two lookups in one afternoon; the lookups found twelve premises of the first list wrong or too wide (ten rules changed, two carry a note). A rule that read 0 shows that these roads did not break it. No model answered in the 445 kill roots; the kills under a model are 25, of one rig and one day's shape. No run cut power, moved a clock or filled a disk; the restores are one run for each of four units of a copy. S14 was not read on the 890 kill roots and the 48 week-kill roots, which were removed before it was written. The 50,000-memory root holds no sessions and no search. The kill load corrects and retires about half of its memories and deletes sessions far more often than a person does: the shares are the load's.
