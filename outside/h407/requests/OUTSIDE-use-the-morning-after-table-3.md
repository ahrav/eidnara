OUTSIDE use: the morning after, table 3 of 3 (the second operator's own orders, the store's rows, the replay with the prototype, the counts, O2.6, and the documents against the runs)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h407 (use, ergonomics), host x86_64, build of the default branch at abd710e55c, as table 1 states it; the key of the recurring lines is in table 1.

### The second operator's own orders (`morning.log`, M40 to M59)

Yesterday's names cannot be read, so where the README says "run the same command again" the second operator types the line under a name of their own, `opr-zed`.

- M40 `host workspace erase-record --workspace w-erase --key mem_dabb12cd49c507597a2ea908d2d2f735 --operator opr-zed`: out `{"joined":[],"state":"done"}`, err E-ERASE, exit 0 (879 ms). The same bytes as the first operator's erase (A07).
- M41 `host workspace delete-memory --workspace w-gone --operator opr-zed`: out `{"joined":[],"state":"done"}`, err E-DEL, exit 0 (4,996 ms).
- M42 `host workspace archive --workspace w-stand --operator opr-zed`: out `{"state":"archived","at":"2026-12-31T05:04:18Z"}`, err E-ARCH, exit 0. The time is the first archive's; the line does not say that the archive stood. M43 `show`: `"operator":"opr-ann","at":"2026-12-31T05:04:18Z"`, as before.
- M44 `host workspace restore --workspace w-back --operator opr-zed`: out `{"state":"open"}`, err E-OPEN ("open again ... as before the archive", where no archive stood), exit 0. M45 `show`: OPEN-4.
- M46 `host workspace delete-memory --workspace w-nobody --operator opr-zed`: out `{"joined":[],"state":"done"}`, err E-DEL, exit 0 (20 ms).
- M47 `host workspace restore --workspace w-near --operator opr-zed` (the neighbour, which no archive stood on): out `{"state":"open"}`, err E-OPEN, exit 0. M48 `show`: OPEN-5; the neighbours' 32 dump lines as before.
- What the six left: one row each in `commit_log` (73 to 78, producer `eidnara-host`, actor `operator`, the causes `workspace_erase_record`, `workspace_delete_memory`, `workspace_archive`, `workspace_restore`, `workspace_delete_memory`, `workspace_restore`), the last under the neighbour's digest `a82cc52f`. No row of `eidnara-daemon/kernel-archive` and no change event: nothing was changed. `opr-zed` in the files of the data root: 0 (`truth.log`, T02). So an order that changes nothing is recorded with its act and its time and without its name, and none of the six said that it changed nothing. Seat h357 filed the words of such lines; new here is what they leave.
- M50 `host workspace archive --workspace w-back --operator opr-bob` (yesterday's line A02 as it stood, on the workspace that opr-cyd restored): out `{"state":"archived","at":"2026-12-31T05:09:54Z"}`, exit 0; M51 `show`: archived, `opr-bob`, 05:09:54. M52 `restore ... --operator opr-cyd` (A03 as it stood): `{"state":"open"}`; M53 `show`: OPEN-4. M54 `delete-memory --workspace w-again --operator opr-ida` (A09 as it stood): `done`, exit 0 (4,775 ms); M55 `show`: OPEN-0, the three new memories taken. M56 the erase of A07 as it stood (opr-gus): `done`, exit 0 (20 ms). So a line typed again under its old name acts again where there is something to act on, as the README says; these rows are the control for M40 to M47.
- M57-1, M57-2 `delete-memory --workspace w-gone --operator opr-zed` again: `done`, 18 ms and 15 ms. M58 the same with `opr-yan`: `done`, 881 ms. M59 `delete-memory --workspace w-nobody --operator opr-yan`: `done`, 22 ms.

### The store's rows by digest (`ledger-by-digest.txt`, `ledger-rows-a.txt`; first pass, behind M59)

Read with `sqlite3` from a copy of the Kernel store's three files. The first eight digits of each key's digest, the workspace that the seat knows it for, and its rows:

- `c7daa97f` w-stand: 4 `portable_seed` (05:03:20); `workspace_archive` 39 and 75; kernel-archive 40 actor opr-ann.
- `52ddeaa2` w-back: 4 seeds; `workspace_archive` 41; kernel-archive 42 opr-bob, 44 opr-cyd, 79 opr-bob (05:09:54), 80 opr-cyd (05:09:54); `workspace_restore` 43 and 76.
- `83c360d9` w-out: 4 seeds; `workspace_archive` 45; kernel-archive 46 opr-dee, 48 opr-fay; `workspace_restore` 47. No row of the export.
- `1c6cdd6f` w-erase: 4 seeds; `workspace_erase_record` 49 (one event, opr-gus) and 73.
- `4cae7582` w-gone: 4 seeds; `workspace_delete_memory` 53, 74 and 85; kernel-erase `deleted project's records` 54 (four events, opr-hal).
- `90a95d5e` w-again: 7 seeds (22 to 25, 63 to 65); `workspace_delete_memory` 58; kernel-erase 59 (four events, opr-ida) and 81 (three events, opr-ida, 05:09:54).
- `a82cc52f` w-near: 5 seeds (05:03:21); `workspace_restore` 78 (05:07:39, M47). Nothing between.
- `e0c06f97` the project proj: 4 seeds; `workspace_archive` 69; kernel-archive 70 opr-kim.
- `032dfca6` the project pnear: 3 seeds (05:03:21). Nothing else.
- `a1203958` w-stnad: `workspace_archive` 66; kernel-archive 67 opr-jon. No seed.
- `f3c4cf72` w-nobody: `workspace_delete_memory` 77 and 86. No seed.
- Beside them, keyed to no workspace: the daemon's `claim consumer registration` and `release`, `source publication`, `claim descriptor retirement`, and the `erased record retirement` commits (`claims:<n>@<m>`, `addresses:<n>@<m>`) behind each erase and delete.

### The replay with the prototype (`out2/replay.log`)

Data root `$S/b` as the default branch's build left it behind the second pass; its daemon stopped with the default branch's program (R00), the prototype's daemon started over the same root with its own payload directory and digest (R01), as the README's pinned-build section gives a root to a later build. The prototype is the first commit of the seat's branch; the request `OUTSIDE-use-prototype-show-prints-the-orders.md` has its lines and checks. Each line is `host workspace show --workspace <id>`, err E-READ with `$S/b`, exit 0:

- R1-w-stand: `{"memories":4,"kept_for_one_person":0,"state":"archived","operator":"opr-ann","at":"2026-12-31T05:16:50Z","orders":[{"act":"archive","operator":"opr-ann","at":"2026-12-31T05:16:50Z"}]}`
- R1-w-back: `{"memories":4,"kept_for_one_person":0,"state":"open","orders":[{"act":"archive","operator":"opr-bob","at":"2026-12-31T05:16:52Z"},{"act":"restore","operator":"opr-cyd","at":"2026-12-31T05:16:54Z"},{"act":"archive","operator":"opr-bob","at":"2026-12-31T05:17:38Z"},{"act":"restore","operator":"opr-cyd","at":"2026-12-31T05:17:38Z"}]}`
- R1-w-out: `{"memories":4,"kept_for_one_person":0,"state":"open","orders":[{"act":"archive","operator":"opr-dee","at":"2026-12-31T05:16:56Z"},{"act":"restore","operator":"opr-fay","at":"2026-12-31T05:17:00Z"}]}` (the export is not there: the store holds nothing of it)
- R1-w-erase: `{"memories":3,"kept_for_one_person":0,"state":"open","orders":[{"act":"erase","operator":"opr-gus","at":"2026-12-31T05:17:02Z","texts":1}]}`
- R1-w-gone: `{"memories":0,"kept_for_one_person":0,"state":"open","orders":[{"act":"delete","operator":"opr-hal","at":"2026-12-31T05:17:09Z","texts":4}]}`
- R1-w-again: `{"memories":0,"kept_for_one_person":0,"state":"open","orders":[{"act":"delete","operator":"opr-ida","at":"2026-12-31T05:17:14Z","texts":4},{"act":"delete","operator":"opr-ida","at":"2026-12-31T05:17:38Z","texts":3}]}`
- R1-w-near: OPEN-5, with no `orders` (the second operator's restore of it changed nothing). R1-w-nobody: OPEN-0, with no `orders`: a deleted workspace and an id never written read apart in the one look.
- R1-w-stnad: `{"memories":0,"kept_for_one_person":0,"state":"archived","operator":"opr-jon","at":"2026-12-31T05:17:21Z","orders":[{"act":"archive","operator":"opr-jon","at":"2026-12-31T05:17:21Z"}]}`
- R1-proj: the line of M1-proj with `"orders":[{"act":"archive","operator":"opr-kim","at":"2026-12-31T05:17:23Z"}]`. R1-pnear: `{"memories":3,"kept_for_one_person":0,"state":"open","root":"$S/p/pnear"}`.
- Behind the replay the neighbours' 32 dump lines have the SHA-256 that they had before it (`6aed7e2a30e4c44f`).

So of the eleven names of the second pass the prototype's `show` prints ten, and of the eleven orders ten with act and time; the eleventh is the export.

### The counts

- Lines typed and recorded: first pass 13 of the first operator (A01 to A14 less A10, whose three seeding statements stand beside them) and 52 of the second (M00 to M59 with M24b, M1-w-stnad and four M6); second pass 13 and 42 by the same scripts; the control 25 looks; the replay 14.
- Orders that changed something: 11 a pass. Names read back by `show` the next morning: 2 of 11 (3 with the misspelled id); for the erase and the two deletes the export's line gives a count of texts (table 2, M6). Names in the store: 10 of 11. Orders read back with act and time: 2 of 11. Orders that the store can tell with act, name and time: 10 of 11. With the prototype: 10 of 11 and 10 of 11.
- Lines that list the workspaces of a data root: 0 of 8; commands of the installed `eidnara` that name a workspace: 0 of 11.
- Lines of the daemon's log that name an order: 0 of 6 (0 of 660 bytes).
- Orders that changed nothing (M40 to M47): 6 of 6 answered with the words of an order that did; 6 rows in `commit_log`; the name 0 times.
- Looks at the neighbours: `show` equal 17 of 17 and 17 of 17; dump lines equal 17 of 17 in the first pass, and in the second pass equal but for the neighbours' own 8 `outbox` rows that the daemon takes by itself (the control shows the same with no order).

### For the source's statement O2.6

Met, in what the acts did: each of the eleven orders, and each of the second operator's, changed the rows of the workspace that its line named and of no other; the neighbours' `show` lines and rows stood (above), and the files of the data root hold no marked word of a deleted workspace (`zqgone` 0, `zqagain` 0, `zqerase2` 0 behind the acts; `truth.log`).

Not met, in what an operator can know of it afterwards. Each case is one in which the trace that an act left cannot be told from an act on another workspace or from no act:

1. A delete: `show` of the deleted workspace is byte for byte `show` of an id never written (M1-w-gone, M1-w-nobody). The export's count tells them apart (`"erased":4` against 0; M6-*, table 2), behind an archive and a restore, with no act, name or time.
2. An erase: `show` went from 4 to 3 with no word. The export's count reads `"erased":1`, in the same way and with the same gaps; 7 texts of two deletes read as one number.
3. An archive that a restore ended, and the restore: `show` reads `open` with no word of either (M1-w-back, M1-w-out), so that a workspace's people were served as with memory off for a time cannot be read.
4. The transfer (the export): no row on the data root and no name in the file, so neither side can say which workspace's memory left (the file's side is seat h370's finding).
5. The slip: an archive under a misspelled id stands where no line lists it; the operator sees the workspace that was meant as archived (by A01) and nothing of the other.
6. The neighbour: nothing that an operator can type shows that it was not touched; `show` has no time and no number that moves with a write, while the store's newest row under its digest is its own last write.
7. An order that changed nothing (also one that names the neighbour, M47) leaves a row under that workspace's digest and no name.

### The documents against the runs

- README, "Erasing one memory": "`--operator` names who ordered the erase, in 1 to 512 bytes; it is stored with the erase, nothing checks it and no erase removes it". Holds for the erase that replaced the text (opr-gus, 1). Contradicted for an erase ordered again under another name: M40 exits 0 with `done`, and `opr-zed` is stored 0 times. No sentence says where the stored name is read; no command reads it.
- README, "Deleting one project's memory": "`--operator` is stored with each memory that the delete takes". Holds (four events of opr-hal, four of opr-ida, and three more of opr-ida behind M54, by the rows of `change_event`; the count of bytes in the file can be higher while the daemon's own table `outbox` still holds a copy of an event, as 8 for opr-ida in the second pass at T01); a delete that takes nothing stores no name (M41, M46). No command reads it.
- README, the paragraph on `archive` and `restore`, and "Handing one workspace's memory to another data root": `--operator <id>` stands in the three lines, and no sentence says what the name is for. For `export` the name is kept nowhere (0 in the files, no row).
- README, the one example of an order ("Erasing one memory"): `--workspace any --directory /home/you/project --key mem_0123456789abcdef0123456789abcdef --operator me`. The name is kept for good, and the documents' only example gives one that tells the next operator nothing; no sentence says what a name should tell.
- `docs/portable-contract.md`, Deployment: "`eidnara-host workspace show` prints the operator's id and the time of the archive". Holds while the archive stands (M1-w-stand, M1-proj); for an archive that a restore ended it prints neither (M1-w-back, M1-w-out). The sentence does not say so.
- README, "A line that says `nothing was written` is a refusal of this run": `show` ends every successful read with `read; nothing was written` (E-READ, 10 of 10), which is no refusal. A reader of both sentences has to tell them apart by the word `read`.
- README, "The same command, with the same `--key`, `--operator` and `--principal`, does not erase a second time and answers anew": holds (M56, 20 ms). The second operator cannot follow it for want of yesterday's name, and the line under another name answers the same bytes (M40).
- Sentences that the runs bear out: "an id under which nothing is stored reads zero there and prints `done` here" (M1-w-nobody, M46); "An id under which nothing is stored is archived as well" (A11); "The same command with the same `--operator` goes on to take what is left. It also deletes what was stored since the last run" (M54, M55); the usage's "(writes nothing)" for `show` and "(changes nothing in the store)" for `export` (no row behind either).

### What a pass leaves unestablished

One host, one build; each line twice (two data roots), the second operator's hand-typed checks (M57 to M59, M24b, M1-w-stnad) once; workspaces of at most 5 memories, no correction and no principal, so `texts` was 1, 3 or 4 and no delete had a second batch; search not set up, source capture and memory review off; no harness and no session, so no captured memory and no project with a session root; the installed product's `eidnara` command was not installed. "The next morning" is a closed terminal and a daemon stopped and started; no clock was changed. The counts in the files are of bytes as they stand in files; a freed page was not read apart. The store was read from a copy of its three files while its daemon was stopped or idle.

Records: `~/research/outside/out/` and `out2/`, `out3/`; the same under `outside/h407/` on the seat's branch.
