OUTSIDE explore: the frame table, part 2 of 2: the archive draft (#2269) and the variant with ranked search

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

This is the second part of the bet's result table; part 1, `OUTSIDE-explore-frame-table`, gives the fixture, the reader, how to read a line, and the limits.

Build `draft` = head of `eid/eid-1/2269-archive-restore` at e0b02f8f9, release, x86_64; its base is 86f0f2dba, 203 commits behind the tip and before #2234. The same fixture and the same reader as in part 1; the idle spread of B's fifty questions on this build: Find v1 0.73 to 0.85 ms, v2 0.76 to 0.85 ms, Pi search 86.0 to 87.3 ms; three idle askings equal byte for byte.

### draft, order o1: create, write, 300 more records, show, archive, restore, a new principal, a copy into a third workspace, erase one record, session delete, delete, the first life's statements again

| step (against the snapshot before it) | Kernel rows changed: B / both / shared name / no name | Memory Store rows: B / both / shared / none | B's files: changed, added, removed, rewritten equal | Kernel pages changed: B alone / B with A / none, of pages | B's Kernel cells: moved, changed, gone, new | Memory Store pages: B alone / B with A | B's Memory Store cells | B's answers equal to idle | Find v1, v2 median ms | Pi search median ms |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| (a restart alone, before A exists) b1 | 0 / 0 / 0 / 10 | 0 / 0 / 0 / 2 | 0,0,0,0 | 16 / 0 / 7, of 770 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | not asked | - | - |
| o1-01-create | 42 / 0 / 0 / 110 | 0 / 0 / 0 / 2 | 0,0,0,0 | 59 / 178 / 46, of 770 | 0,0,43,0 | 0 / 0 | 0,0,0,0 | 10 of 10 | 0.760, 0.784 | 86.883 |
| o1-02-write | 0 / 0 / 0 / 91 | 6 / 0 / 6 / 863 | 0,0,0,0 | 13 / 302 / 59, of 833 | 0,0,0,0 | 17 / 26 | 11,2,0,0 | 8 of 10 | 0.718, 0.760 | 90.610 |
| o1-03-bulk | 0 / 0 / 0 / 1502 | 0 / 0 / 0 / 2 | 0,0,0,0 | 4 / 736 / 155, of 1214 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.763, 0.871 | 93.957 |
| o1-04-show | 0 / 0 / 0 / 10 | 0 / 0 / 0 / 2 | 0,0,0,0 | 0 / 11 / 8, of 3640 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.762, 0.952 | 96.656 |
| o1-05-archive | 0 / 0 / 0 / 10 | 0 / 0 / 0 / 2 | 0,0,0,0 | 1 / 26 / 15, of 3642 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.690, 0.891 | 95.413 |
| o1-06-restore | 0 / 0 / 0 / 10 | 0 / 0 / 0 / 2 | 0,0,0,0 | 1 / 27 / 12, of 3646 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.802, 0.954 | 93.224 |
| o1-07-reach | 0 / 0 / 0 / 13 | 0 / 0 / 0 / 2 | 0,0,0,0 | 1 / 40 / 23, of 3649 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.810, 0.921 | 94.149 |
| o1-08-copy | 0 / 0 / 0 / 370 | 0 / 0 / 0 / 2 | 0,0,0,0 | 4 / 821 / 101, of 3652 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.764, 0.987 | 92.618 |
| o1-09-erase | 0 / 0 / 0 / 12 | 0 / 0 / 0 / 2 | 0,0,0,0 | 0 / 57 / 14, of 4249 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.798, 0.985 | 91.322 |
| o1-10-sessiondelete | 0 / 0 / 0 / 12 | 7 / 0 / 8 / 164 | 0,0,0,0 | 0 / 51 / 20, of 4254 | 2,0,0,0 | 8 / 14 | 0,0,6,0 | 8 of 10 | 0.794, 0.875 | 92.672 |
| o1-11-delete | 0 / 0 / 0 / 32 | 0 / 0 / 0 / 2 | 0,0,0,0 | 0 / 303 / 68, of 4265 | 8,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.777, 0.829 | 90.662 |
| o1-12-create | 0 / 0 / 0 / 10 | 0 / 0 / 0 / 2 | 0,0,0,0 | 0 / 13 / 19, of 5046 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.795, 0.859 | 96.904 |

What the operator was answered (A alone; B is named nowhere):

```
$ eidnara-host workspace show --workspace any --directory <A's folder>      {"memories":315,"kept_for_one_person":1,"state":"open","root":"<A's folder>"}
$ eidnara-host workspace archive --workspace any --directory <A's folder> --operator op-h287      {"state":"archived","at":"2026-12-29T20:58:56Z"}
$ eidnara-host workspace restore --workspace any --directory <A's folder> --operator op-h287      {"state":"open"}
```

The draft's own three commands hold the frame at the row: `show`, `archive` and `restore` change 0 rows of B in either store, 0 files, 0 cells, and B's ten answer files stand as they stood before each of them; below the row an archive or a restore rewrites 1 page that holds B's names alone and 24 to 27 that hold both. What is not zero on this build comes from its base:

- create: 42 Kernel rows of B gone, the `outbox` prune as on the tip (7 there).
- write: 6 rows of B changed in the Memory Store and 6 under a shared name; session delete: 7 rows of B gone and 8 under a shared name, 6 of B's cells gone. A's sessions under B's ids rewrite B's session rows, and A's `session.delete` removes B's capture jobs: finding `OUTSIDE-explore-draft-base-session-rows`. On the tip both lines are 0.
- B's answers: 8 of 10 from write on, the same two files as on the tip (the session id `gone`), and on this build the status of B's `standup` and `late` too (their pass counts doubled by A's sessions of those ids).
- delete: 8 of B's `evidence_meta` cells moved, as on the tip; no file of B or under a shared name left.

### draft, order o2 (from the snapshot behind the 300 records, a root of its own): idle, archive, erase under the archive, delete under the archive, restore, the statements again, then the whole data root moved while stopped

| step (against the snapshot before it) | Kernel rows changed: B / both / shared name / no name | Memory Store rows: B / both / shared / none | B's files: changed, added, removed, rewritten equal | Kernel pages changed: B alone / B with A / none, of pages | B's Kernel cells: moved, changed, gone, new | Memory Store pages: B alone / B with A | B's Memory Store cells | B's answers equal to idle | Find v1, v2 median ms | Pi search median ms |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| o2-02-archive | 0 / 0 / 0 / 10 | 0 / 0 / 0 / 2 | 0,0,0,0 | 1 / 24 / 15, of 3642 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.779, 0.915 | 94.400 |
| o2-03-erase | 0 / 0 / 0 / 12 | 0 / 0 / 0 / 2 | 0,0,0,0 | 1 / 54 / 15, of 3645 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.714, 0.891 | 95.337 |
| o2-04-delete | 0 / 0 / 0 / 32 | 0 / 0 / 0 / 2 | 0,0,0,0 | 3 / 271 / 69, of 3650 | 8,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.778, 0.732 | 95.225 |
| o2-05-restore | 0 / 0 / 0 / 10 | 0 / 0 / 0 / 2 | 0,0,0,0 | 1 / 25 / 9, of 4415 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.778, 0.848 | 92.171 |
| o2-06-create | 0 / 0 / 0 / 10 | 0 / 0 / 0 / 2 | 0,0,0,0 | 1 / 16 / 9, of 4415 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.823, 0.830 | 91.412 |
| o2-07-moveroot | 0 / 0 / 0 / 399 | 0 / 0 / 0 / 2 | 0,0,0,0 | 1 / 22 / 74, of 4419 | 0,0,0,0 | 0 / 0 | 0,0,0,0 | 8 of 10 | 0.748, 0.760 | 91.954 |

An erase and a delete of an archived workspace, the restore of a deleted one, and the root's move: 0 rows and 0 files of B at every line (the delete moves the same 8 `evidence_meta` cells of B as in o1); B's answers stay as the copied snapshot had them.

### draft with ranked search (root r3: the payload with the embedding model, search admission installed), order o3: idle, archive, restart, restore, restart, erase, restart, delete, restart

The operator's `search rebuild` was refused in this fixture, so the steps named rebuild are a restart each. In this variant every line, the idle one first, carries the rebuild that a restart brings: the "S" figures are rows of the search file that changed (A / B / both / shared name / none).

| step | search rows changed: A / B / shared name / none | Kernel rows of B (all `capture_pin_refs`) | B's Kernel cells: moved, changed, gone, new | Memory Store rows of B | files under a shared name: changed, added, removed | B's answers equal to idle (the ranked Pi search apart) | results of B's fifty ranked searches that carry the dense lane |
| --- | --- | --- | --- | --- | --- | --- | --- |
| o3-01-idle.r | 621 / 626 / 69 / 6 | 360 | 0,120,0,120 | 0 | 1, 6, 5 | not asked | - |
| o3-02-archive | 0 / 0 / 0 / 0 | 0 | 0,0,0,0 | 0 | 0, 0, 0 | 9 of 9 | 28  |
| o3-02-archive.r | 758 / 766 / 70 / 6 | 480 | 0,120,120,120 | 0 | 1, 6, 5 | not asked | - |
| o3-03-rebuild | 758 / 766 / 70 / 6 | 480 | 0,120,120,120 | 0 | 1, 6, 5 | 9 of 9 | 21  |
| o3-03-rebuild.r | 758 / 766 / 70 / 6 | 480 | 0,120,120,120 | 0 | 1, 6, 5 | not asked | - |
| o3-04-restore | 0 / 0 / 0 / 0 | 0 | 0,0,0,0 | 0 | 0, 0, 0 | 9 of 9 | 27  |
| o3-04-restore.r | 758 / 766 / 70 / 6 | 480 | 0,120,120,120 | 0 | 1, 6, 5 | not asked | - |
| o3-05-rebuild | 758 / 766 / 70 / 6 | 480 | 0,120,120,120 | 0 | 1, 6, 5 | 9 of 9 | 19  |
| o3-05-rebuild.r | 758 / 766 / 70 / 6 | 480 | 0,120,120,120 | 0 | 1, 6, 5 | not asked | - |
| o3-06-erase | 758 / 766 / 70 / 6 | 480 | 0,120,120,120 | 0 | 1, 6, 5 | 9 of 9 | 37  |
| o3-06-erase.r | 746 / 766 / 70 / 6 | 480 | 0,120,120,120 | 0 | 1, 6, 5 | not asked | - |
| o3-07-rebuild | 746 / 766 / 70 / 6 | 480 | 0,120,120,120 | 0 | 1, 6, 5 | 9 of 9 | 17  |
| o3-07-rebuild.r | 746 / 766 / 70 / 6 | 480 | 0,120,120,120 | 0 | 1, 6, 5 | 9 of 9 (five askings) | 20 37 151 15 11 |
| o3-08-delete | 770 / 766 / 70 / 6 | 480 | 8,120,120,120 | 0 | 1, 6, 5 | 9 of 9 | 291 289 29 17 21 11  |
| o3-08-delete.r | 606 / 766 / 70 / 6 | 480 | 0,120,120,120 | 0 | 1, 6, 5 | 9 of 9 (two askings) | 21 154 |
| o3-09-rebuild | 550 / 766 / 70 / 6 | 480 | 0,120,120,120 | 0 | 1, 6, 5 | 9 of 9 | 17  |
| o3-09-rebuild.r | 550 / 766 / 70 / 6 | 480 | 0,120,120,120 | 0 | 1, 0, 5 | 9 of 9 | 37  |

In o3 a line whose step lasted more than a few seconds behind its start (every `.r` line with its 20 s idle, the erase, the delete) shows the restart's rebuild: all of B's 120 occurrences, 102 embedding jobs and 140 retirement dispositions in the search file deleted and written again, a new family directory (6 files added, 5 removed, 1 changed), 240 of B's `capture_pin_refs` rows in the Kernel store deleted and 240 written under new rowids; the archive and the restore, 2 s behind their start, show none of it and changed nothing of B. B's nine answer files outside the ranked search are equal to idle on every line. The ranked search itself is not stable between askings of one snapshot (last column: 11 to 151 results with the dense lane in five askings of one state, 11 to 291 in six of another), so no difference between two lines of it can be laid on A. Finding `OUTSIDE-explore-restart-rebuilds-index` has the run and what the operator's erase and delete waited for.

The table in one sentence for each of the lead's questions. A stored artifact that both held and that A's delete took from B: none (57 objects of equal bytes stayed; objects on disk equal live evidence at every snapshot checked). A row of B rewritten though its content is the same: on the tip none at the row in the plain variant, 13 and 8 cells moved below the row, and with ranked search 240 Kernel rows and all of B's search rows, deleted and written again at every restart. B's search results reordered or B's index rebuilt by an operation on A: not by an operation, by every restart. A bound or a counter that A used up for B: none found (`--scan-bound 64` answered B the same beside 300 and beside 9,986 records of A; note numbers and keys are a workspace's own); the session id is the one name that two workspaces share, with the effect of finding `OUTSIDE-explore-deleted-session-id`. B's waiting messages and its list of deleted sessions: the rows unchanged on the tip (the two waiting messages moved inside their page), 6 capture rows of B deleted by A on the draft's base. B slower than the idle spread: yes, finding `OUTSIDE-explore-neighbour-time`. An answer to A's operator that names something of B: none; one answer to A's session carried the number of B's deleted note, from the command ledger (`OUTSIDE-explore-ledger-answers-across-folders`).
