# The rules that join the stores of a data root

Outside seat h260 (explore, fields) of campaign eid-1, 29 December 2026, default branch at `6b2eedd55`.

These are the 57 rules that `rootcheck/rootcheck.ts` reads a stopped data root against. Each joins two structures
of the root: the kernel store, the Memory Store, the search projection, the evidence objects, the capture queue, the
session records, the lease files and the run files. A rule's title is its sentence; the code under its id in
`rootcheck.ts` is its exact definition.

Under each rule stand four lines that two read-only lookups of the source at this tip wrote, and that the seat
re-read at eleven of their citations (all eleven matched); the lines of K25, E01, Q05, S13 and S14, which the seat added
behind the lookups, are the seat's own:

- **Made true by**: the line of the product that makes the rule hold, and how (one transaction, two transactions in
  a fixed order, a later pass of a consumer).
- **Can be broken by**: the crash point or order of writes that leaves it broken, or that only damage or a restore
  of one store can.
- **Checked by the daemon**: `at start`, `at a use`, or `nowhere found`, with the line and what the product then does.
- **Document**: a line of `docs/` that states the rule.

A "Seat's note" says where a lookup found the rule's first form wrong and what the checker now tests. A rule is a
**break** (two structures disagree), **residue** (something is left that the rule's own text says who takes, if
anyone) or a **note** (a state worth a count that the product allows).

## Where the daemon checks them

Read from the "Checked by the daemon" lines below, with each "not sure" counted as nowhere:

| Checked | Count | Rules |
| --- | --- | --- |
| at start (refused, repaired or cleaned by the open) | 10 | K02, K03 (the page check alone), K11, K12, K20, K22, M03, S12, F01, F02 |
| at a use (a read, a retry or a background pass meets the row) | 27 | K04, K07, K08, K09, K10, K14, K15, K16, K17, K19, K21, K24, K25, E01, Q02, X01, X03, S01, S02, S03, S05, S06, S08, S09, S10, S13, S14 |
| nowhere found | 20 | K01, K05, K06, K13, K18, K23, M01, M02, Q01, Q03, Q04, Q05, X02, X04, U01, U02, D01, S04, S07, S11 |

The rules that a run of the product's own roads broke are Q02 (a kill between a capture's two stores, ended by the
next capture pass), U01, Q03 and Q05 (a session's delete cut by a kill, and what capture then stores), S01, S04 to
S07 and S13 (a copy put back without all three of `eidnara`, `search-families` and `search-lifecycle`), S14 (two
daemon lives in a row that end inside the restart's rebuild of the search), E01 (an
erase that its caller did not carry to `done`), and the residues K12 and K22 (which the next start cleans), K13, S08
and S11 (which nothing takes). `README.md` beside this file has the table.

## The rules

### K01 (break) kernel: the commit log runs from 1 to its tip with no gap

- Made true by: `crates/kernel/src/schema.rs:26` (`commit_seq INTEGER PRIMARY KEY AUTOINCREMENT`, triggers refuse UPDATE and DELETE); the one insert is `crates/kernel/src/envelope.rs:2084`, inside the commit's single transaction (commit at `envelope.rs:2244`), so a refused commit rolls its key back.
- Can be broken by: nothing short of damage to the file; a kill rolls the whole transaction back. A lost log drops a suffix, which leaves no gap.
- Checked by the daemon: nowhere found for density. The open reads `MAX(commit_seq)` only (`crates/kernel/src/commit_read.rs:138`, used at `open.rs:1662`); the commit reader tolerates a gap (`commit_read.rs:77-78`). Searched `open.rs`, `commit_read.rs`, `outbox.rs`.
- Document: none found. Source comment: `crates/kernel/src/commit_record.rs:6-8`.

### K02 (break) kernel: the record of acknowledged commits is whole and names no commit beyond the log's tip

- Made true by: two 16-byte slots, position and complement (`commit_record.rs:164-169`); a slot is raised only behind the commit (`envelope.rs:2244` then `envelope.rs:2246`; `commit_record.rs:119-143`), written with no sync, synced at close (`commit_record.rs:147-151`). A missing record is published whole and synced at open (`commit_record.rs:155-162`, called from `open.rs:519-522`).
- Can be broken by: loss or cut of `kernel.sqlite-wal` behind an acknowledged commit, or a restore of the store file alone (record above tip). No kill inside the product's own order does it: the record trails the store.
- Checked by the daemon: at start. `open.rs:437-440` and `open.rs:453-456` refuse (`Inconclusive`) a store below its record; `commit_record.rs:100-101` again under the fence; a record with bytes and no whole slot refuses (`commit_record.rs:174-193`). No repair: the operator restores or removes the record (`open.rs:1571-1573`).
- Document: none found in docs. Source: `commit_record.rs:1-27`.
- Seat's note: The checker flags an absent record beside a log with commits; the product makes the record at its next open.

### K03 (break) kernel: SQLite's own check of the file and of every declared foreign key passes

- Made true by: `foreign_keys=ON` on every writer (`open.rs:1839`); WAL with `synchronous=FULL` (`open.rs:1855-1865`).
- Can be broken by: damage to the file only.
- Checked by the daemon: at start, in part. `PRAGMA quick_check(1)` at `open.rs:1637-1643` (reached from `open.rs:451`) refuses the store as `Inconclusive`. `integrity_check` plus `pragma_foreign_key_check` run only for a backup or a restore (`open.rs:1609-1625`, callers `backup.rs:1276`, `backup.rs:1758`), not at an ordinary start.
- Document: none found for the kernel (`docs/evaluator.md:2565` states the foreign-key check for the evaluator's families).

### K04 (break) kernel: each registry object has exactly one row in its kind's table, with the same birth, end and successor

- Made true by: both rows written in the commit's transaction: decision `slice/write.rs:1037`, observation `slice/write.rs:1134`, evidence `cas/ingest.rs:1535` and `cas/ingest.rs:1555`, domain `envelope.rs:2493`, scope `scope.rs:124`, anchor `anchor_write.rs:438`; end in both `object_write.rs:98` and `object_write.rs:107`; successor in both `object_write.rs:132` and `object_write.rs:136`.
- Can be broken by: nothing short of damage; one transaction (`object_write.rs:89` says the caller's rollback keeps the pair).
- Checked by the daemon: at a use. `claim_facts.rs:679-685` with `claim_facts.rs:723-726` answers `CorruptCanonicalRow` where a decision row and its registry row disagree; `slice/read.rs:199`, `slice/read.rs:217` the same for a decision without its registry row. Nothing at start.
- Document: none found. Source: `claim_facts.rs:688-689`.

### K05 (break) kernel: a replaced object has ended and its successor stands in the registry, of the same kind, born no later than that end

- Made true by: `slice/write.rs:453-457` ends the old row, `slice/write.rs:477-482` sets its successor, same commit; observations `slice/write.rs:561-572`; domains `envelope.rs:1210` and `envelope.rs:1237`. The trigger at `schema.rs:94` lets a row gain an end once and a successor once.
- Can be broken by: nothing short of damage for "replaced but still live" and "successor missing" (one transaction; `superseded_by` is a foreign key).
- Checked by the daemon: nowhere found as a whole-store test; `envelope.rs:804` and `envelope.rs:843` read successors and predecessors at a use.
- Document: none found.
- Seat's note: The checker's first form also flagged two objects replaced by one. The product folds a correction into a live survivor, so that test went; the note counts such folds.

### K06 (break) kernel: each object's birth and end stand in the change log at their commits

- Made true by: each write pushes a change for its object and the commit writes them all (`envelope.rs:2156`): births `slice/write.rs:187`, `slice/write.rs:368`, `cas/ingest.rs:1624`; ends `slice/write.rs:693`, `slice/write.rs:720`; corrections `slice/write.rs:484` (the event's object is the successor or survivor).
- Can be broken by: nothing short of damage; one transaction.
- Checked by the daemon: at a use, for the shape of a commit only: `commit_read.rs:150-181` refuses a commit whose events and outbox rows differ in count or ordinals. No test that an object's birth or end has an event.
- Document: none found.
- Seat's note: An end by an artifact's deletion is logged under the digest; the checker accepts that event.

### K07 (break) evidence: each live evidence row has its object file, of the recorded length

- Made true by: bytes staged and synced (`cas/ingest.rs:511`), published and both directories synced (`cas/ingest.rs:628-633`), compared (`cas/ingest.rs:647`), and only then the row committed with `byte_length` of those bytes (`cas/ingest.rs:685`, `cas/ingest.rs:1566`). The collector unlinks only with no live row, inside a fenced write transaction (`cas/gc.rs:593-602`, `cas/gc.rs:356-363`).
- Can be broken by: only a lost log behind a collection, or a restore of the store alone; `cas/gc.rs:360-362` names that case and records the tip first.
- Checked by the daemon: at a use. `cas/read.rs:102-118` answers `MissingObject` or `CorruptObject`; an ingest of the same digest compares the standing file (`cas/ingest.rs:1854-1879`). Nothing at start tests each row (the start walk counts bytes, `open.rs:423`, `open.rs:600`).
- Document: `docs/properties/compression-fidelity/recovery/fault-map.md:40` (a read requires live metadata and no tombstone); none found for the file's presence.

### K08 (break) evidence: each object file's bytes hash to the digest its path spells

- Made true by: the name is the digest of the staged bytes, published without replacement and read back (`cas/ingest.rs:496-511`, `cas/ingest.rs:1089`, `cas/ingest.rs:1854-1879`).
- Can be broken by: damage to the file only.
- Checked by the daemon: at a use. `cas/read.rs:113-116` hashes on every read and answers `CorruptObject`; `cas/ingest.rs:1871-1879` at a second ingest of the digest. Nothing at start.
- Document: none found.

### K09 (residue) evidence: each object file is named by an evidence row or a live reservation (the collector takes an unnamed file once it is an hour old)

- Made true by: the reservation row commits first (`cas/ingest.rs:552`), then the file is published, then one transaction writes the evidence row and deletes the reservation (`cas/ingest.rs:1555`, `cas/ingest.rs:1613-1620`). A failed ingest unlinks the new file inside the transaction that deletes its reservation (`cas/ingest.rs:1397-1451`).
- Can be broken by: only a restore of the store alone (the object tree is not part of it, `cas/gc.rs:168-173`) or a lost log behind the evidence commit; no kill inside the ingest order does it.
- Checked by the daemon: at a use, by the collector's pass: `cas/gc.rs:745` scans the tree and `cas/gc.rs:665-671` removes a file with no row and no reservation once it is one hour old (`cas/gc.rs:34`). The pass runs from `retention.rs:234`; not sure where the daemon schedules it.
- Document: none found. Source: `cas/gc.rs:5-6`.
- Seat's note: Residue until the collector's pass, which takes an unnamed file once it is an hour old.

### K10 (residue) evidence: an object file whose every evidence row ended more than 14 days before the store's newest commit is gone

- Made true by: a later pass of the collector only (`cas/gc.rs:219`, `cas/gc.rs:300`), never by the commit that ends the row.
- Can be broken by: no crash is needed. The file stays by design for 14 days behind the last end (`cas/gc.rs:33`, `cas/gc.rs:654-664`), to the highest `retain_until` of its rows (`cas/gc.rs:639-664`), behind a released pin for the same grace, under an active pin (`cas/gc.rs:604-618`), and while a registered consumer has not passed a citing source descriptor (`cas/gc.rs:708-731`).
- Checked by the daemon: at a use, the collector's pass (`retention.rs:234`); nothing at start beyond resuming `Reclaiming` rows (`cas/gc.rs:402`).
- Document: none found. Source: `cas/gc.rs:5-6` ("Referenced artifacts receive a 14-day grace period").
- Seat's note: The checker flags a file only behind the collector's 14 days, read against the store's own newest commit; inside them it counts the files and their bytes in its note.

### K11 (break) evidence: a purged digest has no object file (unless its unlink is recorded as pending) and no live evidence row

- Made true by: one commit ends the live rows, writes the tombstone and the pending unlink (`cas/deletion.rs:406-420`, `cas/deletion.rs:445-465`); the unlink follows (`cas/deletion.rs:552`) and the pending row goes in the unlink's own fenced transaction (`cas/gc.rs:362`, `cas/gc.rs:371-376`). Triggers refuse a reservation of a purged digest and a tombstone beside a live reservation (`schema.rs:82`, `schema.rs:86`); an evidence row needs its live reservation (`cas/ingest.rs:1613-1620`).
- Can be broken by: a kill between the purge's commit (`cas/deletion.rs:400`) and the unlink (`cas/deletion.rs:552`) leaves the file with its pending row, which the rule allows. A file beside a tombstone with no pending row needs a restore of the store alone.
- Checked by the daemon: at start. `cas/gc.rs:168-208` re-arms a pending unlink for a tombstoned digest whose bytes stand; `cas/gc.rs:402-441` unlinks every pending one (from `open.rs:605`, `open.rs:628`). At a use: `cas/read.rs:80-94` refuses a tombstoned digest.
- Document: `docs/properties/daemon/interpretation-layer/catalog.md:321` ("every pending unlink is written with a tombstone").

### K12 (residue) evidence: the staging directory `artifacts/tmp` is empty on a stopped root

- Made true by: the staged file is created at `cas/ingest.rs:496`, and removed by its publication, by `cas/ingest.rs:589`, or by the drop of the staged object (`cas/ingest.rs:61`, best effort per `cas/ingest.rs:5`).
- Can be broken by: a kill between the create (`cas/ingest.rs:496`) and the publication; also a failed unlink in the drop.
- Checked by the daemon: at start. `cas/mod.rs:552-570` unlinks every regular file and link of `tmp` (called at `open.rs:402`).
- Document: none found. Source: `cas/gc.rs:256`.

### K13 (residue) evidence: each live evidence row that never expires is named by a live row (a memory, its event, a descriptor, an admission, an edge, a hold or a citation)

- Made true by: nothing found. Canonical evidence is stored by its own commit (`cas/ingest.rs:685`; `crates/daemon/src/kernel_routes/ingest.rs:959-960`, `crates/daemon/src/memory_reviewer/coordinator.rs:2294-2295`) ahead of the commit that cites it, and a memory's retirement ends the decision alone (`slice/write.rs:706-718`).
- Can be broken by: a kill, or a refused second commit, between the evidence commit and the citing commit; also any retirement or correction of the citing row. No damage needed.
- Checked by the daemon: nowhere found. `schema.rs:136` says `canonical` rows never age out; the sweeps there cover `curator_capture` and `harness_capture` only. Searched `cas/gc.rs`, `retention.rs`, `slice/write.rs`.
- Document: none found.
- Seat's note: The checker counts an event of a live memory and an admission of a live subject as naming the evidence. What it then flags is what the product ends nowhere: the evidence rows of a memory's descriptors behind a correction or a retirement.

### K14 (break) memory: each evidence a live memory cites exists and has not ended (else the memory's evidence is gone)

- Made true by: the citing commit requires each cited row live (`slice/write.rs:298`, `slice/write.rs:1260-1282`) and records one event per cited id (`slice/write.rs:307-315`); `retire_evidence` refuses a row that a live decision or its event cites (`slice/write.rs:685-687`).
- Can be broken by: no crash is needed. An artifact deletion or purge ends every live row of the digest with no citation test (`cas/deletion.rs:406-420`). The absent-file half needs a lost log or a restore of the store alone, as K07.
- Checked by the daemon: at a use. `envelope.rs:903` (`evidence_cited_in`) and `evidence_liveness.rs` answer a cited row as retired; `cas/read.rs:67-78` refuses its bytes. Nothing at start.
- Document: `docs/properties/attestation-verifier/evidence/p6-artifact-deletion-invalidates-cited-evidence-without-the-citation-guard.md:9` (states that the deletion ends cited evidence while the citing decision stays live).
- Seat's note: A purge ends cited evidence by design (the property document cited). The checker names it all the same: the memory's citation then leads to no text.

### K15 (break) memory: a memory that ended at or before the claim consumer's checkpoint has no live descriptor

- Made true by: a later pass of the consumer `claim-sources` over the commit log (`crates/daemon/src/claim_sources.rs:646`, publish `:1329`, retire `:1381`, checkpoint `:1571`); a predecessor's descriptors end in the commit that publishes the successor's or an earlier one (`claim_sources.rs:5`).
- Can be broken by: not a crash inside the consumer: publication replays by receipt and the checkpoint moves behind it (`claim_sources.rs:5`). A store restored alone keeps both sides.
- Checked by the daemon: at a use, by that consumer's next pass from its checkpoint; `claim_facts.rs:189` refuses a descriptor that disagrees with its decision.
- Document: `docs/search-projection.md:12`; `docs/properties/canonical-positive-claim-projection/catalog.md:397`.
- Seat's note: After the lookup the rule was split. K15 keeps the half the consumer enforces; K25 carries the other half as a note, since a consumer that has just registered walks the standing memories in slices.

### K25 (note) memory: each live memory with a scope and a summary, born at or before the claim consumer's checkpoint and never erased, has a live descriptor

- Made true by: the consumer `claim-sources` publishes a memory's descriptors in a later commit of its own (`crates/daemon/src/claim_sources.rs:1329`), from the commit log behind its checkpoint and, behind a registration, from a walk of the standing memories in slices (`claim_sources.rs:646`).
- Can be broken by: no crash is needed: a memory committed between the consumer's release and its next registration is written by that walk, and the checkpoint can stand beyond it meanwhile. Seen in 7 of 445 killed roots (8 memories), each gone behind the next start.
- Checked by the daemon: at a use, by the consumer's next pass; nothing at start beyond that pass.
- Document: `docs/search-projection.md:12`; `docs/properties/canonical-positive-claim-projection/catalog.md:397`.

### K16 (break) memory: a descriptor of a memory names a memory that exists

- Made true by: the descriptor's identity is the decision's object id, taken from the registry row the consumer read (`claim_sources.rs:56`, `claim_sources.rs:192-206`); no product statement deletes a decision (grep for `DELETE FROM decisions` finds none outside tests; registry rows refuse DELETE, `schema.rs:94`).
- Can be broken by: nothing short of damage to the file.
- Checked by the daemon: at a use. `claim_facts.rs:464-503` and `claim_facts.rs:723` answer `CorruptCanonicalRow` for a descriptor whose decision row is absent or disagrees.
- Document: none found.

### K17 (residue) approval: each live approval approves at least one live memory (else an approval stands for revisions that are gone)

- Made true by: nothing found in the kernel. An approval ends only by `revoke_approval` (`crates/kernel/src/admission.rs:1544`, the end at `admission.rs:1576`), which demotes the rows that rest on it and ends none of them (`admission.rs:1634-1639`). A subject's retirement or correction ends the subject alone (`slice/write.rs:718`, `slice/write.rs:453`).
- Can be broken by: no crash is needed: a revocation, a retirement or a correction of one side, each a single commit. One approval can serve many subjects (`admission.rs:1634`).
- Checked by the daemon: at a use. Authority is read through the chain at each use (`validate_approval`, named at `admission.rs:1637`), so an ended approval grants nothing. Nothing at start.
- Document: none found.
- Seat's note: The kernel keeps no such pairing, so the rule is residue: an approval that approves nothing live. The note counts live memories whose approval has ended.

### K18 (break) use record: a record's count of served memories equals its rows

- Made true by: `crates/kernel/src/use_outcome.rs:345` writes the record with `decision_count` set to the list's length (`use_outcome.rs:357`) and `use_outcome.rs:373` writes one row per id in the same commit. The trigger at `schema.rs:198` accepts a row only while the record's commit is the newest and the rows are fewer than the count; both tables refuse UPDATE of these columns and DELETE (`schema.rs:194`, `schema.rs:198`).
- Can be broken by: nothing short of damage; one transaction.
- Checked by the daemon: at the write only (the trigger). No later test found; searched `use_outcome.rs`.
- Document: `docs/properties/use-outcome-record/catalog.md:915`.

### K19 (break) kernel: no consumer's checkpoint, and no projection inside the kernel, stands beyond the log's tip

- Made true by: `crates/kernel/src/outbox.rs:796-805` refuses a checkpoint that names no existing commit, in the fenced write that moves it (`outbox.rs:806`); a registration starts at or below the tip (`outbox.rs:102-110`); `alignment_projection_state.built_through_commit_seq` is a foreign key to `commit_log` (`schema.rs:50`, written at `envelope.rs:2362`).
- Can be broken by: nothing short of damage; the checkpoint and the log are one file and one log.
- Checked by the daemon: at a use. `cas/gc.rs:712-724` takes a checkpoint above the tip as no horizon and keeps descriptor evidence ("which only a damaged row holds"); `commit_read.rs:436-437` refuses a read target beyond the tip. Nothing at start.
- Document: none found.

### K20 (break) lease: the kernel's lease file holds an epoch, and the store's writer fence is not beyond it

- Made true by: the open takes the lease and bumps its epoch (`open.rs:392-397`, `crates/lease/src/lib.rs:810`), raises it above the durable fence (`open.rs:505-513`), then raises the fence to it (`open.rs:515`, `open.rs:1887-1904`): lease file first, fence second. The file is 20 digits (`lease/src/lib.rs:1048-1056`).
- Can be broken by: a power cut, not a kill: the epoch is written with no sync (`lease/src/lib.rs:1055`) and the fence commit is synced, so the disk can keep an older epoch, an empty file (`open.rs:393-394`) or NUL bytes.
- Checked by the daemon: at start, repaired. `open.rs:396` takes an empty file, `open.rs:511-513` raises a lease not above the fence; content that is not digits refuses the open (`lease/src/lib.rs:992-1019`, `open.rs:2119`).
- Document: none found in the pages I searched (`docs/properties/shared-primitives/catalog.md`, grep for fence and lease epoch); not read: `lease-store-density.md`.

### K21 (break) fence: the writer epochs of the commit log never fall, and none is beyond the writer fence

- Made true by: a commit stores the store's lease epoch (`envelope.rs:2090`) after testing that the fence equals it in the same transaction (`envelope.rs:2062`, `envelope.rs:3182-3197`); the open only raises the fence (`open.rs:1887-1904`).
- Can be broken by: a restore, with no crash: `crates/kernel/src/backup.rs:1771` sets the fence to this store's lease epoch whatever the restored log carries (`open.rs:1904-1908`). A backup of a root with higher epochs then leaves log rows beyond the fence and a later fall. A restore into the same root keeps the rule, since its lease only rises.
- Checked by the daemon: at a use, the fence alone: every write refuses with `FenceLost` where the fence differs (`envelope.rs:3193-3195`). No test of the log's epochs found.
- Document: none found.
- Seat's note: A restore through the kernel's own backup sets the fence to the restoring store's lease epoch. No road of the daemon that the seat drove does that.

### K22 (residue) evidence: no ingestion reservation is open on a stopped root

- Made true by: the reservation is deleted in the commit that writes the evidence row (`cas/ingest.rs:1616`); failed paths release it (`cas/ingest.rs:1366`, `cas/ingest.rs:1378`) or keep it owed in memory for the next writer use (`cas/ingest.rs:1328`).
- Can be broken by: a kill between the reservation's commit (`cas/ingest.rs:552`) and the reference commit (`cas/ingest.rs:685`); a kill between the collector's `Reclaiming` commit (`cas/gc.rs:680`, `cas/gc.rs:334`) and its removal (`cas/gc.rs:371`, `cas/gc.rs:385`); a process end with an owed reservation.
- Checked by the daemon: at start, repaired. `cas/gc.rs:109` deletes a live reservation beside a live row (`cas/gc.rs:116`), turns one with no row to `Reclaiming` (`cas/gc.rs:127`), deletes one with no bytes (`cas/gc.rs:163`), and `cas/gc.rs:402-441` unlinks and removes the `Reclaiming` ones (from `open.rs:605`). One kind stays through a start: a live reservation whose digest has ended rows only and a standing file (`cas/gc.rs:136-139`), left to the collector.
- Document: `docs/properties/hot-path-optimization/latency-audit/evidence/reported-artifact-usage-equals-on-disk-object-bytes-after-recovery.md:39`.

### K23 (break) memory: a memory's events are numbered from 1 with no gap

- Made true by: `slice/write.rs:1288-1296` takes `MAX(event_ordinal)+1` inside the commit's transaction, under the single writer; the insert is `slice/write.rs:332`; the key is `(decision_id,event_ordinal)` and triggers refuse DELETE and a change of identity (`schema.rs:172`).
- Can be broken by: nothing short of damage.
- Checked by the daemon: nowhere found (the key refuses a duplicate only). Searched `slice/write.rs`, `slice/read.rs`.
- Document: none found.

### K24 (break) kernel: each commit has the receipt of its own operation at that commit

- Made true by: the log row (`envelope.rs:2084`) and the receipt with the same producer, key and sequence (`envelope.rs:2215`) are written in one transaction (commit at `envelope.rs:2244`); receipts refuse DELETE and a change of identity (`schema.rs:42`); both tables hold `(producer,operation_key)` unique (`schema.rs:26`, `schema.rs:42`).
- Can be broken by: nothing short of damage.
- Checked by the daemon: at a use, one side only: a retry looks the receipt up first and replays it (`envelope.rs:2067`). No test that a log row has its receipt.
- Document: `docs/properties/contradiction-report/disposition-path/evidence/disposition-envelope-identity-replays-without-a-second-write.md:1` (the replay by receipt; line of the statement not read).

### E01 (break) erase: of a memory whose text was erased, no object file of its descriptors' evidence stands, and no payload of its search rows

- Made true by: the calls of the erase itself: behind its commit and on each repeat the daemon ends the descriptors and evidence published from the record's text, removes their artifacts and waits for the search projection, and answers `pending` until a call finds all of it done (`docs/host-wire-protocol.md`, section 7.16; `crates/daemon/src/kernel_routes/erase.rs:229-232`, the cause `search_projection` at `:271`).
- Can be broken by: no crash is needed: a caller that does not repeat the erase to `done`. Run by the seat: 12 of 16 erases cut by a kill left the words in an object file and in the search file behind the next start (finding `erase-owed-nowhere`).
- Checked by the daemon: at a use, by the next call of the same erase alone; the daemon "stores nothing of" the state it computes, so no start and no pass goes on with it.
- Document: `docs/host-wire-protocol.md` section 7.16 ("`done` says four things and no more").

### M01 (break) memory store: SQLite's own check of the file and of every declared foreign key passes

- Made true by: the one read-write connection of the store sets `foreign_keys=ON` before its first transaction (storage:2373) and pins WAL and the durability pragmas (storage:2368 `pin_durability_once`); the baseline declares the keys (crates/memory-store/baseline.sql:139, 462, 724, 758, 1247, 1255, 1268, 1270, 1282).
- Can be broken by: damage to the file, or a write by another program with foreign keys off. No kill of the daemon: each write is one SQLite transaction.
- Checked by the daemon: nowhere found as a whole-file check. `rg quick_check|foreign_key_check|integrity_check crates` hits the kernel (crates/kernel/src/open.rs:1610-1640), the search seed (crates/daemon/src/search_seed.rs:497, 512), crates/retrieval/src/coverage.rs:436-439 and eval tools, none for store.db. At start `MemoryStore::open` (ms:8735-8736) calls `open_sqlite_by_header`, which checks the header, the format identity and the schema (storage:3128 `inspect_existing`, storage:2355 `classify`) and says "The open checks no page that its own statements do not read" (storage:2202-2203). At a use the engine's corruption error is mapped to `StoreError::Damaged` (storage:830 `damage_or`).
- Document: docs/properties/memory-store/catalog.md:224 (`foreign_keys = ON` at open); no line found that states a whole-file check.

### M02 (residue) session: each row of a session's own tables has that session's record (`cache_state`)

- Made true by: no schema constraint; baseline.sql declares no foreign key to `cache_state` (keys listed under M01). The one place that keeps the two together is the delete: `MemoryStore::delete_session` (ms:9665-9748) deletes in ONE fenced transaction from every table that has a `session_id` column (ms:9697-9742), `cache_state` included.
- Can be broken by: no crash is needed. PREMISE WRONG for at least two tables: `pass_trace` is written by `trace_pass_received` (ms:10344-10385) for a session that may have no `cache_state` row yet (it only asks whether one exists, ms:10372-10377), and `transform_session_roots` is built to stand without one: its `session_activity_at` is NULL when no `cache_state` row exists (baseline.sql:828-835, 871-876) and its row is written in `commit_transform` (ms:12692). A pass that is received and never committed leaves both. Not sure for `pending_agent_drops` (ms:10969), `tags` (ms:11161), `user_hints` (ms:11576): each has a write path of its own that I did not read to the end.
- Checked by the daemon: at start, for `transform_session_roots` only: `prune_transform_session_roots` (ms:8889-8913) deletes roots idle more than 30 days (SQL at ms:547-548) and logs the count (ms:557). Nothing found for the other tables.
- Document: none found for the rule as the checker states it; docs/host-wire-protocol.md:394 says a bound session with no transform lineage is still a session.
- Seat's note: `pass_trace` and `transform_session_roots` are left out: a pass that was received and never committed writes them alone.

### M03 (break) lease: the Memory Store's lease file holds an epoch, and the store's fence is not beyond it

- Made true by: order at each open: the fence is read on a read-only inspection (storage:2251-2254, `floor_of`), the lease is taken with `acquire_above(key, epoch_floor)` (storage:2283-2285), which writes max(file, floor)+1 into `<dir of store.db>/<fnv>.lease` as twenty digits (crates/lease/src/lib.rs:1031-1038 `bump_epoch_above`, 1048-1056 `persist_epoch`), and only then the fence row is written with that epoch in the claim transaction (storage:2382, `claim_fence_strict` storage:3363-3386). Lease file first, fence row second.
- Can be broken by: (a) power loss, not a kill: `persist_epoch` ends with `flush()` and no fsync (lease lib.rs:1055; the crate says so at lease lib.rs:5-7), while the fence row is a synced SQLite commit, so the file can fall back behind the fence; (b) a restore or removal of the lease file alone. "Not twenty digits" has two more causes: a kill right after the file is made leaves it empty, and a short write leaves 1 to 19 bytes (comment at lease lib.rs:1040-1047). A kill between the lease write and the fence commit leaves lease > fence, which the rule allows.
- Checked by the daemon: at start, repaired: the next open raises the lease above the fence it reads (`acquire_above`, lease lib.rs:781-787) and an empty file is recovered with the floor (lease lib.rs:1023-1028 `read_epoch_or`); a malformed nonempty file is refused (lease lib.rs:992-1020), so the store does not open. `claim_fence_strict` refuses an epoch at or below the fence (storage:3378-3383).
- Document: docs/properties/shared-primitives/catalog.md:108 (the guarantee) and :110 (unsynced write loss, old-file restore and power loss "remain threats").

### Q01 (break) queue: each capture job marked stored has the kernel's receipt for it, at the job's commit or before it, and no job names a commit beyond the kernel's tip

- Made true by: two stores, fixed order: the kernel commit under producer `memory_capture` and key `<reader_key>:memory_capture:<job_id>` (dmc:7552-7568; crates/daemon/src/kernel_routes/project.rs:120-125, 140-145), then `complete_memory_capture(job.row(), receipt.commit_seq)` (dmc:3315-3318; the UPDATE at msq:1500).
- Can be broken by: PREMISE WRONG in one handled case: when the kernel already holds a receipt for the job under another plan (the queue row was pruned by `prune_terminal_captures`, msq:210-215, and the message was queued and planned again), the commit answers `Conflict`, `taken_in_before` returns the kernel's TIP (dmc:3405-3417) and the job is completed with that tip (dmc:3290-3293), so `commit_seq` is later than the receipt's commit. The checker reports that as a break. Otherwise only a restore of the kernel alone (job beyond the tip or with no receipt).
- Checked by the daemon: nowhere found. A stored row is read again only for status counts and replay of the identity (msq:107 `STATUS_SQL`; baseline.sql:65-66). Start runs `resume_memory_capture_after_open` (msq:760-768), which only clears pauses.
- Document: docs/properties/cited-capture-anchors/catalog.md:246-247 (the key, the replay, and the digest conflict "the source is completed and no new row is written").
- Seat's note: A job marked at a commit behind its receipt's is accepted (the tip of the moment at which a held receipt was met); the note counts them.

### Q02 (break) queue: each capture job the kernel holds a receipt for is marked stored (a waiting job with a receipt will be read and stored again, or waits for nothing)

- Made true by: the same order as Q01; the mark is a second transaction in another store (dmc:3315-3318).
- Can be broken by: a kill between the kernel commit inside `publish_captured_memories` (dmc:3279-3289) and `complete_memory_capture` (dmc:3315-3318); in-process the same gap is the outcome `Unpublished::Committed` (dmc:3320). State "given up" with a receipt: a job in that gap that a project delete then abandons (`abandon_captures_of_project`, msq:1816-1840).
- Checked by the daemon: at a use, repaired: the next publication of the waiting job reads the stored receipt first (dmc:7601-7608, or the commit replays it) and completes the job at the receipt's commit (dmc:3315-3318). Not at start.
- Document: docs/properties/cited-capture-anchors/catalog.md:246 (a replay returns the stored receipt with no new rows); baseline.sql:65 "Automatic capture keeps input until a kernel receipt is confirmed."

### Q03 (residue) queue: no waiting capture job belongs to a session that was deleted

- Made true by: step 2 of `session.delete`: `store.delete_session` (dlib:8490-8491) deletes in one transaction every row with that `session_id`, `memory_capture_jobs` among them (ms:9697-9742; its scans at ms:9698, msq:743-757). Behind it the in-memory gate takes the id (dlib:8498) and refuses new jobs of it (dmc:2331, dmc:2642; crates/daemon/src/memory_capture/deleted.rs:27-45).
- Can be broken by: (a) a kill, or the answer `store_write_failed`, between the kernel step that marks the use records (dlib:8473; the commit at crates/daemon/src/use_outcome_writer.rs:354-362) and the store delete (dlib:8490); (b) by design, no crash: the gate is memory only ("A daemon that starts again keeps none", deleted.rs:29-31), so after a restart or 4,096 later deletions a `memory.capture` of the old id queues a job while the use records still read deleted.
- Checked by the daemon: nowhere found at start. Repair is the caller's next `session.delete` (dlib:8409). The checker joins `u.project_digest=j.project`, but `j.project` is the reader key, `digest` or `digest:<principal term>` (crates/daemon/src/kernel_routes/project.rs:120-125; dmc:2280-2282): jobs of a route with a principal never match, so the rule misses them.
- Document: docs/host-wire-protocol.md:1309 (the 4,096 ids, forgotten at stop; "The id is added once the memory store's delete of the session has committed").
- Seat's note: The join takes the first 64 characters of the queue's `project`, which is the reader key (the digest, or the digest and a principal's term).

### Q04 (note) queue: each waiting capture job belongs to a session the Memory Store has a record of

- Made true by: nothing found. The queue's writes read no `cache_state` (`rg cache_state crates/memory-store/src/memory_capture.rs`: no hit; `rg has_cache_state crates/daemon/src/memory_capture*`: no hit). A job is keyed by project, harness, session and message (baseline.sql:69-88).
- Can be broken by: no crash needed: a `memory.capture` request of a bound session that has sent no accepted transform has no `cache_state` row (docs/host-wire-protocol.md:394 says such a session is valid). The premise is not a rule of the product; the checker's "info" kind fits.
- Checked by the daemon: nowhere found (searched msq and dmc for `cache_state`).
- Document: none found.

### Q05 (break) queue: no live memory was stored from a message of a session behind that session's delete (else a deleted session's words came back as a memory)

- Made true by: step 2 of `session.delete` deletes the session's waiting jobs with its other rows in one transaction (`crates/memory-store/src/lib.rs:9697-9742`, called at `crates/daemon/src/lib.rs:8490-8491`), and the gate of deleted sessions refuses a later capture of the id (`crates/daemon/src/lib.rs:8498`; `crates/daemon/src/memory_capture/deleted.rs:27-45`).
- Can be broken by: a kill between the kernel step (`crates/daemon/src/lib.rs:8473`) and the Memory Store step (`:8490`): the jobs stay, the gate is memory only ("A daemon that starts again keeps none", `deleted.rs:29-31`), and the capture worker of the next start reads and stores them. Run by the seat: 30 live memories from one such session (finding `half-delete-comes-back`).
- Checked by the daemon: nowhere found. The repair of the delete is the caller's next `session.delete` (`crates/daemon/src/lib.rs:8409`); nothing ends a memory that was stored meanwhile.
- Document: `docs/host-wire-protocol.md:1309` (the 4,096 ids, forgotten at a stop).

### X01 (break) session delete: a session whose use records are all deleted has no live captured message that was stored before the delete

- Made true by: order inside step 1, under the capture commit gate: `retire_captured_sources` first (dlib:8327; pages, each one kernel commit, crates/daemon/src/source_capture.rs:1567-1612, `retire_page` :1615), then `mark_use_outcomes_deleted` (dlib:8328; one commit, use_outcome_writer.rs:354-362; SQL at crates/kernel/src/use_outcome.rs:36). The mark is the last commit, so a kill before it leaves the use records live and the rule not applicable.
- Can be broken by: nothing short of a restore or damage for one project and harness. Not sure about two cases the checker's join allows: it matches by session id and project digest and ignores `harness`, while retirement and the mark are per (project, harness, session) (source_capture.rs:1595; use_outcome.rs:31-33); and both times are wall clock milliseconds (crates/kernel/src/lib.rs:273-278; dlib:16655-16660), so a clock that steps back can put a message republished after the delete (X04) at or before `deleted_at`.
- Checked by the daemon: at a use: a repeated `session.delete` runs the inventory again and retires what is live (dlib:8400, 8409). Nothing at start.
- Document: docs/properties/use-outcome-record/catalog.md:1335-1339; the handler's own text at dlib:8395-8398.
- Seat's note: The join includes the harness: a delete is per project, harness and session.

### X04 (note) session delete: a deleted session has no captured message stored after its delete (else the session went on, and its use records still read deleted)

- Made true by: while the daemon runs, the gate: the id is kept (dlib:8498) and a source capture handed off before the delete rechecks its ticket (dlib:8520 `count_deletion`).
- Can be broken by: by design, no crash: "A harness session that keeps running after the delete republishes its sources on its next pass" (dlib:8409); only `memory.capture` and what a pass holds for capture are refused while the gate keeps the id. The new messages are live and the old use records stay deleted until a new serve writes a live record.
- Checked by the daemon: nowhere found; a later `session.delete` marks and retires again.
- Document: docs/properties/use-outcome-record/catalog.md:1338 ("a serve published after it stays live until a later delete"); docs/host-wire-protocol.md:1309.

### X02 (residue) session: each session with a live captured message in the kernel has a session record in the Memory Store

- Made true by: only the delete's order (kernel first, store second, dlib:8473 then 8490) keeps it on the delete path. On the write path I found no single transaction: the descriptor is a kernel commit, the session record a Memory Store commit (`commit_transform`, ms:12278, writes `cache_state` and `transform_session_roots` at ms:12692).
- Can be broken by: not sure of the write order between the pass's store commit and the source publication; I did not read crates/daemon/src/source_capture.rs and harness_sources.rs for it. Known without a crash: `prune_transform_session_roots` deletes a root after 30 idle days (ms:8889-8913), and a session captured through `memory.capture` alone has neither row.
- Checked by the daemon: nowhere found.
- Document: none found.

### U01 (break) session delete: a session whose use records are all deleted has no session record in the Memory Store from before the delete

- Made true by: two stores in a fixed order: the kernel commit that sets `deleted_at` (dlib:8328; use_outcome_writer.rs:354), then `store.delete_session` (dlib:8490-8491), which deletes `cache_state` with the other session rows in one transaction (ms:9665-9748).
- Can be broken by: a kill, a panic or `store_write_failed` between the two (dlib:8473 and dlib:8490); the handler names this state: "`store_write_failed` when the memory-store delete fails after step 1 committed" (dlib:8406). Also a session that goes on after the delete writes `cache_state` again; the checker's `last_activity_at<=deleted_at` test excludes that only if the new write stamps a later time (not verified which clock `last_activity_at` takes).
- Checked by the daemon: not at start. Repair: the caller's next `session.delete` (dlib:8409); the plugin's note under `context/deletions` (D01) is what carries the retry across a restart.
- Document: docs/properties/use-outcome-record/catalog.md:1335-1337 and :1345-1348; dlib:8395-8409.

### U02 (note) use record: each session with a use record that is not deleted has a session record in the Memory Store

- Made true by: nothing found that ties the two; a use record is a kernel commit by the serve path (crates/daemon/src/use_outcome_writer.rs) and the session record is the transform's. Not read further.
- Can be broken by: no crash needed, as far as I read: record expiry and delete treat the two apart ("a record expiry retired before that step keeps its state", catalog.md:1337), and a use record of a session whose store rows were deleted and which was then served again is live with no `cache_state` until its next committed pass. Not sure.
- Checked by the daemon: nowhere found.
- Document: none found; docs/properties/use-outcome-record/catalog.md:1338 covers the serve after a delete.

### D01 (residue) session delete: no noted deletion of a session waits under `context/deletions`

- Made true by: the plugin, not the daemon: `deleteDaemonSession` writes `<sha256 of session id>.json` atomically BEFORE it sends the call (packages/opencode-plugin/src/shared/session-deletions.ts:112-127), and `send` removes the file once the daemon has answered (ts:96-101).
- Can be broken by: a plugin process that ends, or a daemon that is off or answers an error, between the note (ts:123) and the removal (ts:101). A note that waits is the intended record of a deletion that has not been confirmed, so "residue" fits. A note can also stand for a session the daemon has fully deleted (kill of the plugin after the answer, before `rmSync`).
- Checked by the daemon: nowhere found; `rg deletions crates/daemon/src` was not run, but the directory is named only in the plugin file I read. The plugin resends: `resendDeletions` and `sendNoted` (ts:136-174) send each note again, drop a damaged one (ts:90-91), give up on `session_unresolved` (ts:143-145) and on `source_retirement_failed` after 30 days (ts:151-153).
- Document: docs/host-wire-protocol.md:1309 covers the retry of `session.delete`; no line found for the notes directory.

### X03 (break) descriptor: a live descriptor's evidence row is live and holds the digest the descriptor names

- Made true by: the kernel refuses to end evidence that a live observation cites: `retire_evidence` answers `Conflict` (crates/kernel/src/slice/write.rs:624-632, 668-687). The session delete retires in one commit a page's descriptors first and then the evidence that no live row cites (crates/daemon/src/source_capture.rs:1562, 1614-1615).
- Can be broken by: damage or a hand edit only, as far as I read; both sides are one kernel commit. Not verified: the write that puts the same digest in the descriptor's detail and in `evidence_meta` (crates/daemon/src/harness_sources.rs, claim_sources.rs), and the erase route (crates/daemon/src/kernel_routes/).
- Checked by the daemon: at a use, by refusal, at the retirement of evidence (write.rs:683-685). No start check found.
- Document: source_capture.rs:1562 is the nearest text ("Evidence that a live row outside the session cites stays live and readable"); no docs/ line found.

### S01 (break) search: the selected family stands and holds a projection file

- Made true by: selection writes the family directory and copies the seed before the profile names it (events `MetadataWritten`, `Copied`, `Profile` in that order, crates/daemon/src/search_replacement/selection.rs:84-88; directory made at selection.rs:530, path `search-families/<digest>` at selection.rs:41, 714). The profile file is `search-profile.json` (crates/host-runtime/src/generation.rs:45, written by `select_owner`, generation.rs:1624).
- Can be broken by: removal of the family by hand or a restore of the lifecycle directory alone. Not sure of every kill point in `select`; I did not read selection.rs:500-720 line by line.
- Checked by the daemon: at start or at a lifecycle request, not sure which: `reconcile_owner` (generation.rs:1705) and crates/daemon/src/search_replacement/selection/recovery.rs exist for it; not read.
- Document: docs/search-projection.md:134-136 (what a family whose identity or incarnation differs earns).
- Seat's note: Run by the seat: the daemon notices this at its start and refuses the search (`no_family`); it repairs nothing, and no `search` command of the launcher brings the search back (finding `restore-leaves-search-dead`).

### S02 (break) search: SQLite's own check of the projection file and of every declared foreign key passes

- Made true by: the projection opens through the same storage crate with `foreign_keys=ON` (crates/daemon/src/search_projection.rs:153 `open_sqlite`; storage:2373); keys declared at crates/retrieval/baseline.sql:49, 68, 83, 125-126, 145-146, 169, 198.
- Can be broken by: damage to the file only.
- Checked by the daemon: at a use, when a seed or replacement is verified: `PRAGMA integrity_check` and `PRAGMA foreign_key_check` on the closed file (crates/daemon/src/search_seed.rs:450, 497, 512) and crates/retrieval/src/coverage.rs:433-439. At open the daemon reads the `foreign_keys` pragma as a fact (search_projection.rs:284, 304-306). No whole-file check at each start found.
- Document: baseline.sql:4-5 ("a projection whose identity or schema no longer matches is rebuilt from the canonical store, never patched"); docs/properties/search-projection/verification.md not read.

### S03 (break) search: the projection was built from this kernel store (the same incarnation)

- Made true by: `projection_identity.kernel_incarnation_id` is written once at install (crates/retrieval/src/lib.rs:373).
- Can be broken by: a restore or replacement of the kernel store alone (or of the family alone).
- Checked by the daemon: at a use: every read of the checkpoint refuses another incarnation with `IdentityMismatch` (crates/retrieval/src/batch.rs:326-333), catch-up refuses with `IncarnationMismatch` (crates/daemon/src/search_catchup.rs:312, 401) and the replacement paths too (crates/daemon/src/search_replacement.rs:499, 513, 733).
- Document: docs/search-projection.md:134 (`KernelRestored`) and :136 ("A family built over another kernel incarnation earns no rebuild").

### S04 (break) search: the projection's checkpoint is not beyond the kernel's tip, and its snapshot not beyond its checkpoint

- Made true by: the second half is a CHECK (baseline.sql:102). The first half: the checkpoint moves only in the transaction that applies a batch exported from the kernel through that commit (crates/retrieval/src/batch.rs:733-746).
- Can be broken by: a restore of the kernel alone to an older tip with the same incarnation id; no kill, since the kernel commit is durable before it is exported. Not sure whether a kernel commit that is acknowledged but lost at power loss can be exported first.
- Checked by the daemon: not sure. I found the incarnation checks (S03) and `older_prefix` (batch.rs:565), not a comparison of the checkpoint with the tip; search_catchup.rs not read to the end.
- Document: baseline.sql:97-98 ("The canonical consumer checkpoint never moves ahead of this").

### S05 (break) search: each live row of the search names a kernel object that still stood at the projection's checkpoint (else a row for a memory that no longer stands)

- Made true by: one transaction per batch: the rows created in the window, the tombstones of rows that stopped being live, the pending work and the checkpoint (crates/retrieval/src/batch.rs:1-6, `apply_batch_inner` 628-750; tombstone insert at crates/retrieval/src/lib.rs:892; checkpoint at batch.rs:733-746).
- Can be broken by: damage, or a restore of the kernel or of the family alone; not a kill, since the tombstone and the checkpoint commit together. This rests on the batch holding every invalidation of its window, which the caller must establish ("Admission checks local bounds and identities, not canonical history coverage", batch.rs:387-388); I did not read the exporter.
- Checked by the daemon: at a use: an eligibility verdict is asked of the kernel for the rows a search returns and "the kernel revalidates canonical state at use" (crates/retrieval/src/eligibility.rs:1). Coverage verification exists for a seed (crates/retrieval/src/coverage.rs, search_seed.rs:450). No start check found.
- Document: baseline.sql:64-66 (what a tombstone is); docs/properties/search-projection/projection-coverage not read.

### S06 (break) search: each kernel descriptor that stood at the projection's checkpoint has its live row in the search (else a memory the search cannot find)

- Made true by: the same batch transaction as S05 (batch.rs:628-750; rows at crates/retrieval/src/lib.rs:613-616).
- Can be broken by: as S05. Not sure the premise holds for every observation the checker counts: it takes each observation whose payload has a JSON `detail`, while the projection holds six classes only (baseline.sql:44) and a descriptor without an `occurrence_id` in its detail joins to nothing. I did not read the exporter's selection.
- Checked by the daemon: at a use of a seed: coverage against the kernel (`observe`, `verify_pages`, `verify_active_visiting`, imported at selection.rs:16-19). Not at each start.
- Document: batch.rs:1-6 is the clearest statement; docs/search-projection.md not searched for it.
- Seat's note: Only descriptors that carry an occurrence id are counted.

### S07 (break) search: each row's evidence exists in the kernel with the digest the row records

- Made true by: the row stores `source_evidence_id` and `source_artifact_digest` as exported, in the insert at crates/retrieval/src/lib.rs:616; the columns are NOT NULL (baseline.sql:52-54).
- Can be broken by: a restore of the kernel alone. The checker tests ended rows too; that holds only while the kernel keeps ended `evidence_meta` rows, which I did not verify.
- Checked by the daemon: not sure; eligibility at a use (eligibility.rs:1) is the nearest. No digest comparison found in the files I read.
- Document: none found.

### S08 (residue) search: each stored payload is used by a live row (else the search file keeps the text of what ended)

- Made true by: only for class `messages`: the cleanup deletes a tombstoned message row, its vectors, its tombstone and then a payload no row uses (crates/retrieval/src/message_cleanup.rs:1, 14-16, 129-136; driven by crates/daemon/src/message_cleanup.rs:8).
- Can be broken by: no crash needed. PREMISE WRONG as a rule for the whole file: an ended row of the five other classes keeps its payload, and so does an ended message row while an embedding job row names it (`ELIGIBLE`, message_cleanup.rs:14-16) or while its tombstone is above the acknowledged prefix or the checkpoint (message_cleanup.rs:19-29). "The occurrence row stays so the invalidation fact keeps its identity" (baseline.sql:64-66).
- Checked by the daemon: at a background pass for messages (daemon message_cleanup.rs); nothing for the other classes short of a rebuild of the family.
- Document: baseline.sql:64-66; crates/daemon/src/search_replacement/selection/residue.rs:1 names the question ("can hold a text that the Kernel no longer does").
- Seat's note: The note splits typed messages (a later pass takes them) from the other classes (kept until the family is rebuilt).

### S09 (break) search: the words index holds exactly the live rows

- Made true by: the lexical row is inserted in the batch transaction with its occurrence (crates/retrieval/src/lexical/index.rs:113; batch.rs:685-699) and deleted in the transaction that tombstones it (index.rs:131; batch.rs:671-680).
- Can be broken by: damage only; both sides are one transaction.
- Checked by the daemon: at a use of a seed: "one lexical row per live occurrence" (crates/daemon/src/search_seed.rs:450); `integrity_check` there also re-tokenizes the index (crates/retrieval/src/coverage.rs:433). Not at each start.
- Document: baseline.sql:90-94 ("One row per live occurrence ... Tombstoning an occurrence deletes its row").

### S10 (break) search: each live row of a class that takes a vector, whose kernel object stands at the tip, has a vector or a job that will make one

- Made true by: the batch queues one `pending` job per new live row in the same transaction (batch.rs:703-720), and the vector is inserted by crates/retrieval/src/vectors.rs:157.
- Can be broken by: no crash needed. PREMISE WRONG twice: classes `raw_tool_spans` and `repository_documents` are lexical only and queue no job (`dense_eligible`, batch.rs:110-116; `queues_work`, batch.rs:478-489), and a batch with no vector generation queues none for any class (`if let Some(generation)`, batch.rs:703). The checker also counts a `failed` job as one "that will make" a vector, and crates/retrieval/src/identity_sweep.rs:128-136 deletes vectors and finished jobs of a generation.
- Checked by the daemon: at a use of a seed: "every completed job with its vector" (search_seed.rs:450). Not at start, as far as found.
- Document: batch.rs:110 ("raw tool spans and repository documents stay lexical-only"); baseline.sql:136-142 (a pending row is the crash source of the job table).
- Seat's note: Left out: the two classes found by words alone, a projection with no vector generation, and a row whose kernel object has ended.

### S11 (residue) search: no family directory stands beside the selected one

- Made true by: retirement of the old family behind a selection: `retire` (crates/daemon/src/search_replacement/selection/retirement.rs:73), `remove_retiring_family` (retirement.rs:353), and `delete_sqlite_family` (crates/daemon/src/projection_lifecycle.rs:1079, 1177; storage:2607). The new family's `bootstrap.json` carries the `retiring` family (selection.rs:57-64), which is what a later run can finish from.
- Can be broken by: a kill between the profile's switch to the new family and the removal of the old one; two steps on the file system. Not sure of the exact lines: I did not read retirement.rs or recovery.rs.
- Checked by the daemon: not sure; `built_from` walks every family, staged seed and replacement in work (crates/daemon/src/search_replacement/selection/residue.rs:8-14), and selection/recovery.rs exists. Whether a start removes a left family I did not find.
- Document: docs/search-projection.md:134-136 (families and what they earn); no line found for the removal.

### S12 (break) lease: the selected family's lease file holds an epoch, and the projection's fence is not beyond it

- Made true by: the same code as M03: the projection opens with `storage::open_sqlite` (crates/daemon/src/search_projection.rs:153), so the lease file stands in the directory of `search.sqlite` and is raised above the fence before the fence row is written (storage:2285, storage:2382).
- Can be broken by: as M03: power loss (the lease write is not synced, crates/lease/src/lib.rs:1055), a restore or removal of the lease file alone, an empty or short file after a kill at its creation. A family copied from a seed starts with the seed's fence and a new lease file; the open's `acquire_above` covers that.
- Checked by the daemon: at start of the family's open, repaired or refused as in M03 (crates/lease/src/lib.rs:781-787, 1023-1038; storage:3363-3386).
- Document: docs/properties/shared-primitives/catalog.md:108, :110.

### S13 (break) search: the lifecycle's intent record names this kernel store, an attempt whose receipt the kernel holds, and a consumer that the kernel knows

- Made true by: the lifecycle writes its intent record first (`search-lifecycle/intent.json`, beside `eidnara` in the data root) and the kernel's commit of the attempt and of its consumer follows; a restart "resumes it as recorded" (`docs/search-projection.md:33`).
- Can be broken by: a kill or a stop between the record's write and the kernel's commit (2 of 445 killed roots before the next start and 3 behind it, each gone by the next kill's copy: the lifecycle goes on); and, for good, a copy of `eidnara` or of `eidnara/context` put back without `search-lifecycle`: the kernel that returns never held the attempt (findings `restore-leaves-search-dead`, `restore-context-variant`, `restore-control`).
- Checked by the daemon: at a use, by the lifecycle's slice loop, which reports `replacement contract mismatch` and stops; it repairs nothing where the kernel is older than the record.
- Document: `docs/search-projection.md:33` (the record "fixes the cause, attempt identity, consumer binding, allowance, and deadline").

### S14 (break) search: a rebuild that the lifecycle's record holds in work has an episode of its allowance left

- Made true by: a rebuild's slice that reaches the tip completes the attempt and the record moves under `current`; "each slice that stops before the family reaches the tip spends one episode, so a record whose slices keep stopping short is blocked once its allowance is spent" (`docs/search-projection.md:181-183`). The allowance is 3 and an undisturbed rebuild spends 2.
- Can be broken by: daemon lives that end inside a rebuild's slice. Every start behind a stop that left the family behind the tip begins a rebuild (cause `CatchUpHoldLost`); two SIGKILLs in a row, each at the moment the record showed its next episode (5.0 to 5.1 s behind a start), left the rebuild of a root of 250 memories one episode short, and the third life spent the last (finding `search-frozen-behind-short-lives`; one such kill is survived). In the kill runs the search checkpoint of all eight lineages stood still from kill 19 to 27 on, through the 28 to 37 kills and starts that followed.
- Checked by the daemon: at a use, by the slice loop, which reports `did not advance: every episode of the allowance is consumed` in the search's status and refuses admission (`no_family`) or keeps serving the selected family; `search rebuild` then answers `not_current`. A record with no staged seed is renewed when its deadline (4 hours) passes; one with a staged seed is left for the operator.
- Document: `docs/search-projection.md:176-185` and its section "Expiry and renewal".

### F01 (residue) run record: a stopped root's lifecycle record does not say that a daemon runs

- Made true by: an orderly stop writes `stopping` first (`begin_stopping`, crates/host-runtime/src/lifecycle.rs:329-335) and removes the record under the instance lock, fenced by launch and daemon identity (lifecycle.rs:337-345 comment). The record is written by `write_lifecycle_record` (lifecycle.rs:309); phases are `starting`, `running`, `stopping` (lifecycle.rs:219-243).
- Can be broken by: any kill of a running daemon: nothing removes the record, so `running` stays. This is the expected state after a crash, so "residue" fits.
- Checked by the daemon: at start and at each probe, by the lock and not by the record: a free lifetime lock classifies the host as stopped whatever the record says (`instance_lock_free`, lifecycle.rs:758-767; `LifecycleState::Stopped` at lifecycle.rs:843, 927), and `pid` decides nothing (lifecycle.rs:245-246). Not verified that the next start overwrites the record with `starting`.
- Document: docs/host-wire-protocol.md:135 (the three phases; cleanup "runs under the instance lock before lock release") and :4919.

### F02 (note) logs: no store of a stopped root holds an unapplied write-ahead log

- Made true by: not a rule of the product. SQLite checkpoints at the clean close of the last connection; the daemon truncates on purpose only in places: the Memory Store behind a session delete (`truncate_write_ahead_log`, ms:9750-9772, called at dlib:8538), the kernel writer (crates/kernel/src/open.rs:883) and the projection (crates/daemon/src/search_projection.rs:258-268).
- Can be broken by: any kill, and a clean stop whose close did not checkpoint. "SQLite does not sync the truncation, so a power cut can bring the frames back" (ms:9751-9752).
- Checked by the daemon: at start: a store with a `-wal` or `-journal` is copied and replayed in a private copy for inspection (storage:3141-3170), then the read-write open recovers it; the kernel has its own open. No refusal.
- Document: docs/host-wire-protocol.md:1309 (`ok` of `session.delete` waits for the truncation of the Memory Store's log).

