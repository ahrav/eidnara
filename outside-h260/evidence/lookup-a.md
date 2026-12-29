# Lookup A: kernel and evidence rules K01 to K24 (tip 6b2eedd55, paths relative to /data/tsw/checkout)

Premise found wrong or narrower than the product: K05 (forks), K06 (ends by artifact deletion), K10, K13, K14, K15, K17, K21 (restore); small notes on K02, K09, K20.
Docs searched: `docs/properties/**` and `docs/*.md` by grep for table names and terms; there is no kernel catalog, so most rules have no document line.

### K01 the commit log runs from 1 to its tip with no gap
- Made true by: `crates/kernel/src/schema.rs:26` (`commit_seq INTEGER PRIMARY KEY AUTOINCREMENT`, triggers refuse UPDATE and DELETE); the one insert is `crates/kernel/src/envelope.rs:2084`, inside the commit's single transaction (commit at `envelope.rs:2244`), so a refused commit rolls its key back.
- Can be broken by: nothing short of damage to the file; a kill rolls the whole transaction back. A lost log drops a suffix, which leaves no gap.
- Checked by the daemon: nowhere found for density. The open reads `MAX(commit_seq)` only (`crates/kernel/src/commit_read.rs:138`, used at `open.rs:1662`); the commit reader tolerates a gap (`commit_read.rs:77-78`). Searched `open.rs`, `commit_read.rs`, `outbox.rs`.
- Document: none found. Source comment: `crates/kernel/src/commit_record.rs:6-8`.

### K02 the record of acknowledged commits is whole and names no commit beyond the tip
- Made true by: two 16-byte slots, position and complement (`commit_record.rs:164-169`); a slot is raised only behind the commit (`envelope.rs:2244` then `envelope.rs:2246`; `commit_record.rs:119-143`), written with no sync, synced at close (`commit_record.rs:147-151`). A missing record is published whole and synced at open (`commit_record.rs:155-162`, called from `open.rs:519-522`).
- Can be broken by: loss or cut of `kernel.sqlite-wal` behind an acknowledged commit, or a restore of the store file alone (record above tip). No kill inside the product's own order does it: the record trails the store.
- Checked by the daemon: at start. `open.rs:437-440` and `open.rs:453-456` refuse (`Inconclusive`) a store below its record; `commit_record.rs:100-101` again under the fence; a record with bytes and no whole slot refuses (`commit_record.rs:174-193`). No repair: the operator restores or removes the record (`open.rs:1571-1573`).
- Document: none found in docs. Source: `commit_record.rs:1-27`.
- Premise notes: the product reads the first 32 bytes only and takes the highest whole slot (`commit_record.rs:177-191`); it treats a position as signed and refuses a negative one. An absent record is legal ("a store with no record opens as it stands", `open.rs:303`) and is made at the next open.

### K03 SQLite's own check of the file and of every declared foreign key passes
- Made true by: `foreign_keys=ON` on every writer (`open.rs:1839`); WAL with `synchronous=FULL` (`open.rs:1855-1865`).
- Can be broken by: damage to the file only.
- Checked by the daemon: at start, in part. `PRAGMA quick_check(1)` at `open.rs:1637-1643` (reached from `open.rs:451`) refuses the store as `Inconclusive`. `integrity_check` plus `pragma_foreign_key_check` run only for a backup or a restore (`open.rs:1609-1625`, callers `backup.rs:1276`, `backup.rs:1758`), not at an ordinary start.
- Document: none found for the kernel (`docs/evaluator.md:2565` states the foreign-key check for the evaluator's families).

### K04 each registry object has one row in its kind's table, with the same birth, end and successor
- Made true by: both rows written in the commit's transaction: decision `slice/write.rs:1037`, observation `slice/write.rs:1134`, evidence `cas/ingest.rs:1535` and `cas/ingest.rs:1555`, domain `envelope.rs:2493`, scope `scope.rs:124`, anchor `anchor_write.rs:438`; end in both `object_write.rs:98` and `object_write.rs:107`; successor in both `object_write.rs:132` and `object_write.rs:136`.
- Can be broken by: nothing short of damage; one transaction (`object_write.rs:89` says the caller's rollback keeps the pair).
- Checked by the daemon: at a use. `claim_facts.rs:679-685` with `claim_facts.rs:723-726` answers `CorruptCanonicalRow` where a decision row and its registry row disagree; `slice/read.rs:199`, `slice/read.rs:217` the same for a decision without its registry row. Nothing at start.
- Document: none found. Source: `claim_facts.rs:688-689`.
- Premise note: I found registry writers for anchor, decision, domain, evidence, observation and scope only; the evidence row's `object_kind` is the caller's text (`cas/ingest.rs:1526`), which daemon callers set to `evidence`.

### K05 a replaced object has ended, and no object has two live heads
- Made true by: `slice/write.rs:453-457` ends the old row, `slice/write.rs:477-482` sets its successor, same commit; observations `slice/write.rs:561-572`; domains `envelope.rs:1210` and `envelope.rs:1237`. The trigger at `schema.rs:94` lets a row gain an end once and a successor once.
- Can be broken by: nothing short of damage for "replaced but still live" and "successor missing" (one transaction; `superseded_by` is a foreign key).
- Checked by the daemon: nowhere found as a whole-store test; `envelope.rs:804` and `envelope.rs:843` read successors and predecessors at a use.
- Document: none found.
- Premise wrong for the fork test: a correction that names a decision already live folds the old one into that survivor and writes no new row (`slice/write.rs:420-424`, `slice/write.rs:427`, `slice/write.rs:459-466`). Two corrections naming one survivor give two rows with the same `superseded_by`, by design; the product reads predecessors in the plural (`envelope.rs:843`).

### K06 each object's birth and end stand in the change log at their commits
- Made true by: each write pushes a change for its object and the commit writes them all (`envelope.rs:2156`): births `slice/write.rs:187`, `slice/write.rs:368`, `cas/ingest.rs:1624`; ends `slice/write.rs:693`, `slice/write.rs:720`; corrections `slice/write.rs:484` (the event's object is the successor or survivor).
- Can be broken by: nothing short of damage; one transaction.
- Checked by the daemon: at a use, for the shape of a commit only: `commit_read.rs:150-181` refuses a commit whose events and outbox rows differ in count or ordinals. No test that an object's birth or end has an event.
- Document: none found.
- Premise wrong for one end: an artifact deletion or purge ends evidence rows (`cas/deletion.rs:406-420`) and its events carry the digest as `object_id`, with the ended ids only in the audit payload (`cas/deletion.rs:1048-1071`). Every evidence object ended that way fails the checker's end test on a sound store.

### K07 each live evidence row has its object file, of the recorded length
- Made true by: bytes staged and synced (`cas/ingest.rs:511`), published and both directories synced (`cas/ingest.rs:628-633`), compared (`cas/ingest.rs:647`), and only then the row committed with `byte_length` of those bytes (`cas/ingest.rs:685`, `cas/ingest.rs:1566`). The collector unlinks only with no live row, inside a fenced write transaction (`cas/gc.rs:593-602`, `cas/gc.rs:356-363`).
- Can be broken by: only a lost log behind a collection, or a restore of the store alone; `cas/gc.rs:360-362` names that case and records the tip first.
- Checked by the daemon: at a use. `cas/read.rs:102-118` answers `MissingObject` or `CorruptObject`; an ingest of the same digest compares the standing file (`cas/ingest.rs:1854-1879`). Nothing at start tests each row (the start walk counts bytes, `open.rs:423`, `open.rs:600`).
- Document: `docs/properties/compression-fidelity/recovery/fault-map.md:40` (a read requires live metadata and no tombstone); none found for the file's presence.

### K08 each object file's bytes hash to the digest its path spells
- Made true by: the name is the digest of the staged bytes, published without replacement and read back (`cas/ingest.rs:496-511`, `cas/ingest.rs:1089`, `cas/ingest.rs:1854-1879`).
- Can be broken by: damage to the file only.
- Checked by the daemon: at a use. `cas/read.rs:113-116` hashes on every read and answers `CorruptObject`; `cas/ingest.rs:1871-1879` at a second ingest of the digest. Nothing at start.
- Document: none found.

### K09 each object file is named by an evidence row or a live reservation
- Made true by: the reservation row commits first (`cas/ingest.rs:552`), then the file is published, then one transaction writes the evidence row and deletes the reservation (`cas/ingest.rs:1555`, `cas/ingest.rs:1613-1620`). A failed ingest unlinks the new file inside the transaction that deletes its reservation (`cas/ingest.rs:1397-1451`).
- Can be broken by: only a restore of the store alone (the object tree is not part of it, `cas/gc.rs:168-173`) or a lost log behind the evidence commit; no kill inside the ingest order does it.
- Checked by the daemon: at a use, by the collector's pass: `cas/gc.rs:745` scans the tree and `cas/gc.rs:665-671` removes a file with no row and no reservation once it is one hour old (`cas/gc.rs:34`). The pass runs from `retention.rs:234`; not sure where the daemon schedules it.
- Document: none found. Source: `cas/gc.rs:5-6`.
- Premise note: the title's "nothing collects it" is wrong; the collector does, after one hour.

### K10 an object file whose every evidence row has ended is gone
- Made true by: a later pass of the collector only (`cas/gc.rs:219`, `cas/gc.rs:300`), never by the commit that ends the row.
- Can be broken by: no crash is needed. The file stays by design for 14 days behind the last end (`cas/gc.rs:33`, `cas/gc.rs:654-664`), to the highest `retain_until` of its rows (`cas/gc.rs:639-664`), behind a released pin for the same grace, under an active pin (`cas/gc.rs:604-618`), and while a registered consumer has not passed a citing source descriptor (`cas/gc.rs:708-731`).
- Checked by the daemon: at a use, the collector's pass (`retention.rs:234`); nothing at start beyond resuming `Reclaiming` rows (`cas/gc.rs:402`).
- Document: none found. Source: `cas/gc.rs:5-6` ("Referenced artifacts receive a 14-day grace period").
- Premise wrong as written: a finding inside the grace is the product's stated behavior. The rule needs the end's `commit_log.recorded_at` plus 14 days, `retain_until`, pins and the consumers' checkpoints.

### K11 a purged digest has no object file (unless its unlink is pending) and no live evidence row
- Made true by: one commit ends the live rows, writes the tombstone and the pending unlink (`cas/deletion.rs:406-420`, `cas/deletion.rs:445-465`); the unlink follows (`cas/deletion.rs:552`) and the pending row goes in the unlink's own fenced transaction (`cas/gc.rs:362`, `cas/gc.rs:371-376`). Triggers refuse a reservation of a purged digest and a tombstone beside a live reservation (`schema.rs:82`, `schema.rs:86`); an evidence row needs its live reservation (`cas/ingest.rs:1613-1620`).
- Can be broken by: a kill between the purge's commit (`cas/deletion.rs:400`) and the unlink (`cas/deletion.rs:552`) leaves the file with its pending row, which the rule allows. A file beside a tombstone with no pending row needs a restore of the store alone.
- Checked by the daemon: at start. `cas/gc.rs:168-208` re-arms a pending unlink for a tombstoned digest whose bytes stand; `cas/gc.rs:402-441` unlinks every pending one (from `open.rs:605`, `open.rs:628`). At a use: `cas/read.rs:80-94` refuses a tombstoned digest.
- Document: `docs/properties/daemon/interpretation-layer/catalog.md:321` ("every pending unlink is written with a tombstone").

### K12 the staging directory `artifacts/tmp` is empty on a stopped root
- Made true by: the staged file is created at `cas/ingest.rs:496`, and removed by its publication, by `cas/ingest.rs:589`, or by the drop of the staged object (`cas/ingest.rs:61`, best effort per `cas/ingest.rs:5`).
- Can be broken by: a kill between the create (`cas/ingest.rs:496`) and the publication; also a failed unlink in the drop.
- Checked by the daemon: at start. `cas/mod.rs:552-570` unlinks every regular file and link of `tmp` (called at `open.rs:402`).
- Document: none found. Source: `cas/gc.rs:256`.

### K13 each live evidence row that never expires is named by a live row
- Made true by: nothing found. Canonical evidence is stored by its own commit (`cas/ingest.rs:685`; `crates/daemon/src/kernel_routes/ingest.rs:959-960`, `crates/daemon/src/memory_reviewer/coordinator.rs:2294-2295`) ahead of the commit that cites it, and a memory's retirement ends the decision alone (`slice/write.rs:706-718`).
- Can be broken by: a kill, or a refused second commit, between the evidence commit and the citing commit; also any retirement or correction of the citing row. No damage needed.
- Checked by the daemon: nowhere found. `schema.rs:136` says `canonical` rows never age out; the sweeps there cover `curator_capture` and `harness_capture` only. Searched `cas/gc.rs`, `retention.rs`, `slice/write.rs`.
- Document: none found.
- Premise note: the SQL omits `decision_events.evidence_id` and `admission_decisions.evidence_id`, which the title names. The product's own test of "cited" counts an event of a live decision (`slice/write.rs:45-57`), so the checker flags rows the product holds as cited.

### K14 each evidence a live memory cites exists and has not ended
- Made true by: the citing commit requires each cited row live (`slice/write.rs:298`, `slice/write.rs:1260-1282`) and records one event per cited id (`slice/write.rs:307-315`); `retire_evidence` refuses a row that a live decision or its event cites (`slice/write.rs:685-687`).
- Can be broken by: no crash is needed. An artifact deletion or purge ends every live row of the digest with no citation test (`cas/deletion.rs:406-420`). The absent-file half needs a lost log or a restore of the store alone, as K07.
- Checked by the daemon: at a use. `envelope.rs:903` (`evidence_cited_in`) and `evidence_liveness.rs` answer a cited row as retired; `cas/read.rs:67-78` refuses its bytes. Nothing at start.
- Document: `docs/properties/attestation-verifier/evidence/p6-artifact-deletion-invalidates-cited-evidence-without-the-citation-guard.md:9` (states that the deletion ends cited evidence while the citing decision stays live).
- Premise wrong as a break: the product allows it by design. The JSON member `rationale.citation_evidence` is written by the daemon (`crates/daemon/src/memory_capture/cite.rs:371`); the kernel's guard reads the event rows, not that member.

### K15 each live memory has one live `promoted_memory` descriptor and at least one `canonical_claims`; an ended memory has none
- Made true by: a later pass of the consumer `claim-sources` over the commit log (`crates/daemon/src/claim_sources.rs:646`, publish `:1329`, retire `:1381`, checkpoint `:1571`); a predecessor's descriptors end in the commit that publishes the successor's or an earlier one (`claim_sources.rs:5`).
- Can be broken by: not a crash inside the consumer: publication replays by receipt and the checkpoint moves behind it (`claim_sources.rs:5`). A store restored alone keeps both sides.
- Checked by the daemon: at a use, by that consumer's next pass from its checkpoint; `claim_facts.rs:189` refuses a descriptor that disagrees with its decision.
- Document: `docs/search-projection.md:12`; `docs/properties/canonical-positive-claim-projection/catalog.md:397`.
- Premise wrong in five ways (`claim_sources.rs:131-185`): no descriptor at all for a decision with no scope (`:143`) or in the statement or daemon-record domains (`:154-155`); no `promoted_memory` outside the memory domain (`:160`) or for a category that is not positive (`:163`); no descriptor for an empty summary or rationale (`:177`). An erase of a memory's text retires its descriptors while the decision stays live (`claim_sources.rs:229-236`).

### K16 a descriptor of a memory names a memory that exists
- Made true by: the descriptor's identity is the decision's object id, taken from the registry row the consumer read (`claim_sources.rs:56`, `claim_sources.rs:192-206`); no product statement deletes a decision (grep for `DELETE FROM decisions` finds none outside tests; registry rows refuse DELETE, `schema.rs:94`).
- Can be broken by: nothing short of damage to the file.
- Checked by the daemon: at a use. `claim_facts.rs:464-503` and `claim_facts.rs:723` answer `CorruptCanonicalRow` for a descriptor whose decision row is absent or disagrees.
- Document: none found.

### K17 an approval and the memory it approves stand or end together
- Made true by: nothing found in the kernel. An approval ends only by `revoke_approval` (`crates/kernel/src/admission.rs:1544`, the end at `admission.rs:1576`), which demotes the rows that rest on it and ends none of them (`admission.rs:1634-1639`). A subject's retirement or correction ends the subject alone (`slice/write.rs:718`, `slice/write.rs:453`).
- Can be broken by: no crash is needed: a revocation, a retirement or a correction of one side, each a single commit. One approval can serve many subjects (`admission.rs:1634`).
- Checked by the daemon: at a use. Authority is read through the chain at each use (`validate_approval`, named at `admission.rs:1637`), so an ended approval grants nothing. Nothing at start.
- Document: none found.
- Premise likely wrong: the kernel keeps no such pairing. Not sure whether the daemon's capture ends a statement record with its memory; my grep found no call of `revoke_approval` in `crates/daemon/src`.

### K18 a use record's count of served memories equals its rows
- Made true by: `crates/kernel/src/use_outcome.rs:345` writes the record with `decision_count` set to the list's length (`use_outcome.rs:357`) and `use_outcome.rs:373` writes one row per id in the same commit. The trigger at `schema.rs:198` accepts a row only while the record's commit is the newest and the rows are fewer than the count; both tables refuse UPDATE of these columns and DELETE (`schema.rs:194`, `schema.rs:198`).
- Can be broken by: nothing short of damage; one transaction.
- Checked by the daemon: at the write only (the trigger). No later test found; searched `use_outcome.rs`.
- Document: `docs/properties/use-outcome-record/catalog.md:915`.

### K19 no consumer's checkpoint, and no projection inside the kernel, stands beyond the tip
- Made true by: `crates/kernel/src/outbox.rs:796-805` refuses a checkpoint that names no existing commit, in the fenced write that moves it (`outbox.rs:806`); a registration starts at or below the tip (`outbox.rs:102-110`); `alignment_projection_state.built_through_commit_seq` is a foreign key to `commit_log` (`schema.rs:50`, written at `envelope.rs:2362`).
- Can be broken by: nothing short of damage; the checkpoint and the log are one file and one log.
- Checked by the daemon: at a use. `cas/gc.rs:712-724` takes a checkpoint above the tip as no horizon and keeps descriptor evidence ("which only a damaged row holds"); `commit_read.rs:436-437` refuses a read target beyond the tip. Nothing at start.
- Document: none found.

### K20 the kernel's lease file holds an epoch, and the writer fence is not beyond it
- Made true by: the open takes the lease and bumps its epoch (`open.rs:392-397`, `crates/lease/src/lib.rs:810`), raises it above the durable fence (`open.rs:505-513`), then raises the fence to it (`open.rs:515`, `open.rs:1887-1904`): lease file first, fence second. The file is 20 digits (`lease/src/lib.rs:1048-1056`).
- Can be broken by: a power cut, not a kill: the epoch is written with no sync (`lease/src/lib.rs:1055`) and the fence commit is synced, so the disk can keep an older epoch, an empty file (`open.rs:393-394`) or NUL bytes.
- Checked by the daemon: at start, repaired. `open.rs:396` takes an empty file, `open.rs:511-513` raises a lease not above the fence; content that is not digits refuses the open (`lease/src/lib.rs:992-1019`, `open.rs:2119`).
- Document: none found in the pages I searched (`docs/properties/shared-primitives/catalog.md`, grep for fence and lease epoch); not read: `lease-store-density.md`.
- Premise note: the product reads 1 to 20 digits (`lease/src/lib.rs:992-1019`); the checker demands exactly 20, which holds after any acquisition by this build.

### K21 the writer epochs of the commit log never fall, and none is beyond the writer fence
- Made true by: a commit stores the store's lease epoch (`envelope.rs:2090`) after testing that the fence equals it in the same transaction (`envelope.rs:2062`, `envelope.rs:3182-3197`); the open only raises the fence (`open.rs:1887-1904`).
- Can be broken by: a restore, with no crash: `crates/kernel/src/backup.rs:1771` sets the fence to this store's lease epoch whatever the restored log carries (`open.rs:1904-1908`). A backup of a root with higher epochs then leaves log rows beyond the fence and a later fall. A restore into the same root keeps the rule, since its lease only rises.
- Checked by the daemon: at a use, the fence alone: every write refuses with `FenceLost` where the fence differs (`envelope.rs:3193-3195`). No test of the log's epochs found.
- Document: none found.
- Premise wrong across such a restore. Not sure whether the daemon exposes the kernel's restore; I found no caller in `crates/daemon/src` by a short grep.

### K22 no ingestion reservation is open on a stopped root
- Made true by: the reservation is deleted in the commit that writes the evidence row (`cas/ingest.rs:1616`); failed paths release it (`cas/ingest.rs:1366`, `cas/ingest.rs:1378`) or keep it owed in memory for the next writer use (`cas/ingest.rs:1328`).
- Can be broken by: a kill between the reservation's commit (`cas/ingest.rs:552`) and the reference commit (`cas/ingest.rs:685`); a kill between the collector's `Reclaiming` commit (`cas/gc.rs:680`, `cas/gc.rs:334`) and its removal (`cas/gc.rs:371`, `cas/gc.rs:385`); a process end with an owed reservation.
- Checked by the daemon: at start, repaired. `cas/gc.rs:109` deletes a live reservation beside a live row (`cas/gc.rs:116`), turns one with no row to `Reclaiming` (`cas/gc.rs:127`), deletes one with no bytes (`cas/gc.rs:163`), and `cas/gc.rs:402-441` unlinks and removes the `Reclaiming` ones (from `open.rs:605`). One kind stays through a start: a live reservation whose digest has ended rows only and a standing file (`cas/gc.rs:136-139`), left to the collector.
- Document: `docs/properties/hot-path-optimization/latency-audit/evidence/reported-artifact-usage-equals-on-disk-object-bytes-after-recovery.md:39`.

### K23 a memory's events are numbered from 1 with no gap
- Made true by: `slice/write.rs:1288-1296` takes `MAX(event_ordinal)+1` inside the commit's transaction, under the single writer; the insert is `slice/write.rs:332`; the key is `(decision_id,event_ordinal)` and triggers refuse DELETE and a change of identity (`schema.rs:172`).
- Can be broken by: nothing short of damage.
- Checked by the daemon: nowhere found (the key refuses a duplicate only). Searched `slice/write.rs`, `slice/read.rs`.
- Document: none found.

### K24 each commit has the receipt of its own operation at that commit
- Made true by: the log row (`envelope.rs:2084`) and the receipt with the same producer, key and sequence (`envelope.rs:2215`) are written in one transaction (commit at `envelope.rs:2244`); receipts refuse DELETE and a change of identity (`schema.rs:42`); both tables hold `(producer,operation_key)` unique (`schema.rs:26`, `schema.rs:42`).
- Can be broken by: nothing short of damage.
- Checked by the daemon: at a use, one side only: a retry looks the receipt up first and replays it (`envelope.rs:2067`). No test that a log row has its receipt.
- Document: `docs/properties/contradiction-report/disposition-path/evidence/disposition-envelope-identity-replays-without-a-second-write.md:1` (the replay by receipt; line of the statement not read).

## Notes
- Not done: none. Not verified: where the daemon schedules the collector (`retention.rs:234` is its only caller), and whether a restore route exists in the daemon.
- Line numbers in parts one and two were re-read and corrected in place after the first write.
- No tool call was stopped.
