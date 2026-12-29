# Lookup B: Memory Store, capture queue, session delete, use records, search projection, run files (tip 6b2eedd55)

Paths are relative to /data/tsw/checkout. "storage" is crates/storage/src/lib.rs, "ms" is crates/memory-store/src/lib.rs,
"msq" is crates/memory-store/src/memory_capture.rs, "dmc" is crates/daemon/src/memory_capture.rs, "dlib" is crates/daemon/src/lib.rs.

### M01 memory store: SQLite's own check of the file and of every declared foreign key passes
- Made true by: the one read-write connection of the store sets `foreign_keys=ON` before its first transaction (storage:2373) and pins WAL and the durability pragmas (storage:2368 `pin_durability_once`); the baseline declares the keys (crates/memory-store/baseline.sql:139, 462, 724, 758, 1247, 1255, 1268, 1270, 1282).
- Can be broken by: damage to the file, or a write by another program with foreign keys off. No kill of the daemon: each write is one SQLite transaction.
- Checked by the daemon: nowhere found as a whole-file check. `rg quick_check|foreign_key_check|integrity_check crates` hits the kernel (crates/kernel/src/open.rs:1610-1640), the search seed (crates/daemon/src/search_seed.rs:497, 512), crates/retrieval/src/coverage.rs:436-439 and eval tools, none for store.db. At start `MemoryStore::open` (ms:8735-8736) calls `open_sqlite_by_header`, which checks the header, the format identity and the schema (storage:3128 `inspect_existing`, storage:2355 `classify`) and says "The open checks no page that its own statements do not read" (storage:2202-2203). At a use the engine's corruption error is mapped to `StoreError::Damaged` (storage:830 `damage_or`).
- Document: docs/properties/memory-store/catalog.md:224 (`foreign_keys = ON` at open); no line found that states a whole-file check.

### M02 session: each row that belongs to a session has that session's record (`cache_state`)
- Made true by: no schema constraint; baseline.sql declares no foreign key to `cache_state` (keys listed under M01). The one place that keeps the two together is the delete: `MemoryStore::delete_session` (ms:9665-9748) deletes in ONE fenced transaction from every table that has a `session_id` column (ms:9697-9742), `cache_state` included.
- Can be broken by: no crash is needed. PREMISE WRONG for at least two tables: `pass_trace` is written by `trace_pass_received` (ms:10344-10385) for a session that may have no `cache_state` row yet (it only asks whether one exists, ms:10372-10377), and `transform_session_roots` is built to stand without one: its `session_activity_at` is NULL when no `cache_state` row exists (baseline.sql:828-835, 871-876) and its row is written in `commit_transform` (ms:12692). A pass that is received and never committed leaves both. Not sure for `pending_agent_drops` (ms:10969), `tags` (ms:11161), `user_hints` (ms:11576): each has a write path of its own that I did not read to the end.
- Checked by the daemon: at start, for `transform_session_roots` only: `prune_transform_session_roots` (ms:8889-8913) deletes roots idle more than 30 days (SQL at ms:547-548) and logs the count (ms:557). Nothing found for the other tables.
- Document: none found for the rule as the checker states it; docs/host-wire-protocol.md:394 says a bound session with no transform lineage is still a session.

### M03 lease: the Memory Store's lease file holds an epoch, and the store's fence is not beyond it
- Made true by: order at each open: the fence is read on a read-only inspection (storage:2251-2254, `floor_of`), the lease is taken with `acquire_above(key, epoch_floor)` (storage:2283-2285), which writes max(file, floor)+1 into `<dir of store.db>/<fnv>.lease` as twenty digits (crates/lease/src/lib.rs:1031-1038 `bump_epoch_above`, 1048-1056 `persist_epoch`), and only then the fence row is written with that epoch in the claim transaction (storage:2382, `claim_fence_strict` storage:3363-3386). Lease file first, fence row second.
- Can be broken by: (a) power loss, not a kill: `persist_epoch` ends with `flush()` and no fsync (lease lib.rs:1055; the crate says so at lease lib.rs:5-7), while the fence row is a synced SQLite commit, so the file can fall back behind the fence; (b) a restore or removal of the lease file alone. "Not twenty digits" has two more causes: a kill right after the file is made leaves it empty, and a short write leaves 1 to 19 bytes (comment at lease lib.rs:1040-1047). A kill between the lease write and the fence commit leaves lease > fence, which the rule allows.
- Checked by the daemon: at start, repaired: the next open raises the lease above the fence it reads (`acquire_above`, lease lib.rs:781-787) and an empty file is recovered with the floor (lease lib.rs:1023-1028 `read_epoch_or`); a malformed nonempty file is refused (lease lib.rs:992-1020), so the store does not open. `claim_fence_strict` refuses an epoch at or below the fence (storage:3378-3383).
- Document: docs/properties/shared-primitives/catalog.md:108 (the guarantee) and :110 (unsynced write loss, old-file restore and power loss "remain threats").
- Note: not sure that `eidnara/context` holds one `.lease` file only; the checker flags more than one, and the file name is the FNV hash of (module, backend, namespace/file name) (storage:113-134, lease lib.rs:758-761).

### Q01 queue: each capture job marked stored at a commit has the kernel's receipt for it at that commit
- Made true by: two stores, fixed order: the kernel commit under producer `memory_capture` and key `<reader_key>:memory_capture:<job_id>` (dmc:7552-7568; crates/daemon/src/kernel_routes/project.rs:120-125, 140-145), then `complete_memory_capture(job.row(), receipt.commit_seq)` (dmc:3315-3318; the UPDATE at msq:1500).
- Can be broken by: PREMISE WRONG in one handled case: when the kernel already holds a receipt for the job under another plan (the queue row was pruned by `prune_terminal_captures`, msq:210-215, and the message was queued and planned again), the commit answers `Conflict`, `taken_in_before` returns the kernel's TIP (dmc:3405-3417) and the job is completed with that tip (dmc:3290-3293), so `commit_seq` is later than the receipt's commit. The checker reports that as a break. Otherwise only a restore of the kernel alone (job beyond the tip or with no receipt).
- Checked by the daemon: nowhere found. A stored row is read again only for status counts and replay of the identity (msq:107 `STATUS_SQL`; baseline.sql:65-66). Start runs `resume_memory_capture_after_open` (msq:760-768), which only clears pauses.
- Document: docs/properties/cited-capture-anchors/catalog.md:246-247 (the key, the replay, and the digest conflict "the source is completed and no new row is written").

### Q02 queue: each capture job the kernel holds a receipt for is marked stored
- Made true by: the same order as Q01; the mark is a second transaction in another store (dmc:3315-3318).
- Can be broken by: a kill between the kernel commit inside `publish_captured_memories` (dmc:3279-3289) and `complete_memory_capture` (dmc:3315-3318); in-process the same gap is the outcome `Unpublished::Committed` (dmc:3320). State "given up" with a receipt: a job in that gap that a project delete then abandons (`abandon_captures_of_project`, msq:1816-1840).
- Checked by the daemon: at a use, repaired: the next publication of the waiting job reads the stored receipt first (dmc:7601-7608, or the commit replays it) and completes the job at the receipt's commit (dmc:3315-3318). Not at start.
- Document: docs/properties/cited-capture-anchors/catalog.md:246 (a replay returns the stored receipt with no new rows); baseline.sql:65 "Automatic capture keeps input until a kernel receipt is confirmed."

### Q03 queue: no waiting capture job belongs to a session that was deleted
- Made true by: step 2 of `session.delete`: `store.delete_session` (dlib:8490-8491) deletes in one transaction every row with that `session_id`, `memory_capture_jobs` among them (ms:9697-9742; its scans at ms:9698, msq:743-757). Behind it the in-memory gate takes the id (dlib:8498) and refuses new jobs of it (dmc:2331, dmc:2642; crates/daemon/src/memory_capture/deleted.rs:27-45).
- Can be broken by: (a) a kill, or the answer `store_write_failed`, between the kernel step that marks the use records (dlib:8473; the commit at crates/daemon/src/use_outcome_writer.rs:354-362) and the store delete (dlib:8490); (b) by design, no crash: the gate is memory only ("A daemon that starts again keeps none", deleted.rs:29-31), so after a restart or 4,096 later deletions a `memory.capture` of the old id queues a job while the use records still read deleted.
- Checked by the daemon: nowhere found at start. Repair is the caller's next `session.delete` (dlib:8409). The checker joins `u.project_digest=j.project`, but `j.project` is the reader key, `digest` or `digest:<principal term>` (crates/daemon/src/kernel_routes/project.rs:120-125; dmc:2280-2282): jobs of a route with a principal never match, so the rule misses them.
- Document: docs/host-wire-protocol.md:1309 (the 4,096 ids, forgotten at stop; "The id is added once the memory store's delete of the session has committed").

### Q04 queue: each waiting capture job belongs to a session the Memory Store has a record of
- Made true by: nothing found. The queue's writes read no `cache_state` (`rg cache_state crates/memory-store/src/memory_capture.rs`: no hit; `rg has_cache_state crates/daemon/src/memory_capture*`: no hit). A job is keyed by project, harness, session and message (baseline.sql:69-88).
- Can be broken by: no crash needed: a `memory.capture` request of a bound session that has sent no accepted transform has no `cache_state` row (docs/host-wire-protocol.md:394 says such a session is valid). The premise is not a rule of the product; the checker's "info" kind fits.
- Checked by the daemon: nowhere found (searched msq and dmc for `cache_state`).
- Document: none found.

### X01 session delete: a session whose use records are all deleted has no live captured message that was stored before the delete
- Made true by: order inside step 1, under the capture commit gate: `retire_captured_sources` first (dlib:8327; pages, each one kernel commit, crates/daemon/src/source_capture.rs:1567-1612, `retire_page` :1615), then `mark_use_outcomes_deleted` (dlib:8328; one commit, use_outcome_writer.rs:354-362; SQL at crates/kernel/src/use_outcome.rs:36). The mark is the last commit, so a kill before it leaves the use records live and the rule not applicable.
- Can be broken by: nothing short of a restore or damage for one project and harness. Not sure about two cases the checker's join allows: it matches by session id and project digest and ignores `harness`, while retirement and the mark are per (project, harness, session) (source_capture.rs:1595; use_outcome.rs:31-33); and both times are wall clock milliseconds (crates/kernel/src/lib.rs:273-278; dlib:16655-16660), so a clock that steps back can put a message republished after the delete (X04) at or before `deleted_at`.
- Checked by the daemon: at a use: a repeated `session.delete` runs the inventory again and retires what is live (dlib:8400, 8409). Nothing at start.
- Document: docs/properties/use-outcome-record/catalog.md:1335-1339; the handler's own text at dlib:8395-8398.

### X04 session delete: a deleted session has no captured message stored after its delete
- Made true by: while the daemon runs, the gate: the id is kept (dlib:8498) and a source capture handed off before the delete rechecks its ticket (dlib:8520 `count_deletion`).
- Can be broken by: by design, no crash: "A harness session that keeps running after the delete republishes its sources on its next pass" (dlib:8409); only `memory.capture` and what a pass holds for capture are refused while the gate keeps the id. The new messages are live and the old use records stay deleted until a new serve writes a live record.
- Checked by the daemon: nowhere found; a later `session.delete` marks and retires again.
- Document: docs/properties/use-outcome-record/catalog.md:1338 ("a serve published after it stays live until a later delete"); docs/host-wire-protocol.md:1309.

### X02 session: each session with a live captured message in the kernel has a session record in the Memory Store
- Made true by: only the delete's order (kernel first, store second, dlib:8473 then 8490) keeps it on the delete path. On the write path I found no single transaction: the descriptor is a kernel commit, the session record a Memory Store commit (`commit_transform`, ms:12278, writes `cache_state` and `transform_session_roots` at ms:12692).
- Can be broken by: not sure of the write order between the pass's store commit and the source publication; I did not read crates/daemon/src/source_capture.rs and harness_sources.rs for it. Known without a crash: `prune_transform_session_roots` deletes a root after 30 idle days (ms:8889-8913), and a session captured through `memory.capture` alone has neither row.
- Checked by the daemon: nowhere found.
- Document: none found.

### U01 session delete: a session whose use records are all deleted has no session record in the Memory Store from before the delete
- Made true by: two stores in a fixed order: the kernel commit that sets `deleted_at` (dlib:8328; use_outcome_writer.rs:354), then `store.delete_session` (dlib:8490-8491), which deletes `cache_state` with the other session rows in one transaction (ms:9665-9748).
- Can be broken by: a kill, a panic or `store_write_failed` between the two (dlib:8473 and dlib:8490); the handler names this state: "`store_write_failed` when the memory-store delete fails after step 1 committed" (dlib:8406). Also a session that goes on after the delete writes `cache_state` again; the checker's `last_activity_at<=deleted_at` test excludes that only if the new write stamps a later time (not verified which clock `last_activity_at` takes).
- Checked by the daemon: not at start. Repair: the caller's next `session.delete` (dlib:8409); the plugin's note under `context/deletions` (D01) is what carries the retry across a restart.
- Document: docs/properties/use-outcome-record/catalog.md:1335-1337 and :1345-1348; dlib:8395-8409.

### U02 use record: each session with a use record that is not deleted has a session record in the Memory Store
- Made true by: nothing found that ties the two; a use record is a kernel commit by the serve path (crates/daemon/src/use_outcome_writer.rs) and the session record is the transform's. Not read further.
- Can be broken by: no crash needed, as far as I read: record expiry and delete treat the two apart ("a record expiry retired before that step keeps its state", catalog.md:1337), and a use record of a session whose store rows were deleted and which was then served again is live with no `cache_state` until its next committed pass. Not sure.
- Checked by the daemon: nowhere found.
- Document: none found; docs/properties/use-outcome-record/catalog.md:1338 covers the serve after a delete.

### D01 session delete: no noted deletion of a session waits under `context/deletions`
- Made true by: the plugin, not the daemon: `deleteDaemonSession` writes `<sha256 of session id>.json` atomically BEFORE it sends the call (packages/opencode-plugin/src/shared/session-deletions.ts:112-127), and `send` removes the file once the daemon has answered (ts:96-101).
- Can be broken by: a plugin process that ends, or a daemon that is off or answers an error, between the note (ts:123) and the removal (ts:101). A note that waits is the intended record of a deletion that has not been confirmed, so "residue" fits. A note can also stand for a session the daemon has fully deleted (kill of the plugin after the answer, before `rmSync`).
- Checked by the daemon: nowhere found; `rg deletions crates/daemon/src` was not run, but the directory is named only in the plugin file I read. The plugin resends: `resendDeletions` and `sendNoted` (ts:136-174) send each note again, drop a damaged one (ts:90-91), give up on `session_unresolved` (ts:143-145) and on `source_retirement_failed` after 30 days (ts:151-153).
- Document: docs/host-wire-protocol.md:1309 covers the retry of `session.delete`; no line found for the notes directory.

### X03 descriptor: a live descriptor's evidence row is live and holds the digest the descriptor names
- Made true by: the kernel refuses to end evidence that a live observation cites: `retire_evidence` answers `Conflict` (crates/kernel/src/slice/write.rs:624-632, 668-687). The session delete retires in one commit a page's descriptors first and then the evidence that no live row cites (crates/daemon/src/source_capture.rs:1562, 1614-1615).
- Can be broken by: damage or a hand edit only, as far as I read; both sides are one kernel commit. Not verified: the write that puts the same digest in the descriptor's detail and in `evidence_meta` (crates/daemon/src/harness_sources.rs, claim_sources.rs), and the erase route (crates/daemon/src/kernel_routes/).
- Checked by the daemon: at a use, by refusal, at the retirement of evidence (write.rs:683-685). No start check found.
- Document: source_capture.rs:1562 is the nearest text ("Evidence that a live row outside the session cites stays live and readable"); no docs/ line found.

### S01 search: the selected family stands and holds a projection file
- Made true by: selection writes the family directory and copies the seed before the profile names it (events `MetadataWritten`, `Copied`, `Profile` in that order, crates/daemon/src/search_replacement/selection.rs:84-88; directory made at selection.rs:530, path `search-families/<digest>` at selection.rs:41, 714). The profile file is `search-profile.json` (crates/host-runtime/src/generation.rs:45, written by `select_owner`, generation.rs:1624).
- Can be broken by: removal of the family by hand or a restore of the lifecycle directory alone. Not sure of every kill point in `select`; I did not read selection.rs:500-720 line by line.
- Checked by the daemon: at start or at a lifecycle request, not sure which: `reconcile_owner` (generation.rs:1705) and crates/daemon/src/search_replacement/selection/recovery.rs exist for it; not read.
- Document: docs/search-projection.md:134-136 (what a family whose identity or incarnation differs earns).

### S02 search: SQLite's own check of the projection file and of every declared foreign key passes
- Made true by: the projection opens through the same storage crate with `foreign_keys=ON` (crates/daemon/src/search_projection.rs:153 `open_sqlite`; storage:2373); keys declared at crates/retrieval/baseline.sql:49, 68, 83, 125-126, 145-146, 169, 198.
- Can be broken by: damage to the file only.
- Checked by the daemon: at a use, when a seed or replacement is verified: `PRAGMA integrity_check` and `PRAGMA foreign_key_check` on the closed file (crates/daemon/src/search_seed.rs:450, 497, 512) and crates/retrieval/src/coverage.rs:433-439. At open the daemon reads the `foreign_keys` pragma as a fact (search_projection.rs:284, 304-306). No whole-file check at each start found.
- Document: baseline.sql:4-5 ("a projection whose identity or schema no longer matches is rebuilt from the canonical store, never patched"); docs/properties/search-projection/verification.md not read.

### S03 search: the projection was built from this kernel store (the same incarnation)
- Made true by: `projection_identity.kernel_incarnation_id` is written once at install (crates/retrieval/src/lib.rs:373).
- Can be broken by: a restore or replacement of the kernel store alone (or of the family alone).
- Checked by the daemon: at a use: every read of the checkpoint refuses another incarnation with `IdentityMismatch` (crates/retrieval/src/batch.rs:326-333), catch-up refuses with `IncarnationMismatch` (crates/daemon/src/search_catchup.rs:312, 401) and the replacement paths too (crates/daemon/src/search_replacement.rs:499, 513, 733).
- Document: docs/search-projection.md:134 (`KernelRestored`) and :136 ("A family built over another kernel incarnation earns no rebuild").

### S04 search: the projection's checkpoint is not beyond the kernel's tip, and its snapshot not beyond its checkpoint
- Made true by: the second half is a CHECK (baseline.sql:102). The first half: the checkpoint moves only in the transaction that applies a batch exported from the kernel through that commit (crates/retrieval/src/batch.rs:733-746).
- Can be broken by: a restore of the kernel alone to an older tip with the same incarnation id; no kill, since the kernel commit is durable before it is exported. Not sure whether a kernel commit that is acknowledged but lost at power loss can be exported first.
- Checked by the daemon: not sure. I found the incarnation checks (S03) and `older_prefix` (batch.rs:565), not a comparison of the checkpoint with the tip; search_catchup.rs not read to the end.
- Document: baseline.sql:97-98 ("The canonical consumer checkpoint never moves ahead of this").

### S05 search: each live row of the search names a kernel object that still stood at the projection's checkpoint
- Made true by: one transaction per batch: the rows created in the window, the tombstones of rows that stopped being live, the pending work and the checkpoint (crates/retrieval/src/batch.rs:1-6, `apply_batch_inner` 628-750; tombstone insert at crates/retrieval/src/lib.rs:892; checkpoint at batch.rs:733-746).
- Can be broken by: damage, or a restore of the kernel or of the family alone; not a kill, since the tombstone and the checkpoint commit together. This rests on the batch holding every invalidation of its window, which the caller must establish ("Admission checks local bounds and identities, not canonical history coverage", batch.rs:387-388); I did not read the exporter.
- Checked by the daemon: at a use: an eligibility verdict is asked of the kernel for the rows a search returns and "the kernel revalidates canonical state at use" (crates/retrieval/src/eligibility.rs:1). Coverage verification exists for a seed (crates/retrieval/src/coverage.rs, search_seed.rs:450). No start check found.
- Document: baseline.sql:64-66 (what a tombstone is); docs/properties/search-projection/projection-coverage not read.

### S06 search: each kernel descriptor that stood at the projection's checkpoint has its live row in the search
- Made true by: the same batch transaction as S05 (batch.rs:628-750; rows at crates/retrieval/src/lib.rs:613-616).
- Can be broken by: as S05. Not sure the premise holds for every observation the checker counts: it takes each observation whose payload has a JSON `detail`, while the projection holds six classes only (baseline.sql:44) and a descriptor without an `occurrence_id` in its detail joins to nothing. I did not read the exporter's selection.
- Checked by the daemon: at a use of a seed: coverage against the kernel (`observe`, `verify_pages`, `verify_active_visiting`, imported at selection.rs:16-19). Not at each start.
- Document: batch.rs:1-6 is the clearest statement; docs/search-projection.md not searched for it.

### S07 search: each row's evidence exists in the kernel with the digest the row records
- Made true by: the row stores `source_evidence_id` and `source_artifact_digest` as exported, in the insert at crates/retrieval/src/lib.rs:616; the columns are NOT NULL (baseline.sql:52-54).
- Can be broken by: a restore of the kernel alone. The checker tests ended rows too; that holds only while the kernel keeps ended `evidence_meta` rows, which I did not verify.
- Checked by the daemon: not sure; eligibility at a use (eligibility.rs:1) is the nearest. No digest comparison found in the files I read.
- Document: none found.

### S08 search: each stored payload is used by a live row
- Made true by: only for class `messages`: the cleanup deletes a tombstoned message row, its vectors, its tombstone and then a payload no row uses (crates/retrieval/src/message_cleanup.rs:1, 14-16, 129-136; driven by crates/daemon/src/message_cleanup.rs:8).
- Can be broken by: no crash needed. PREMISE WRONG as a rule for the whole file: an ended row of the five other classes keeps its payload, and so does an ended message row while an embedding job row names it (`ELIGIBLE`, message_cleanup.rs:14-16) or while its tombstone is above the acknowledged prefix or the checkpoint (message_cleanup.rs:19-29). "The occurrence row stays so the invalidation fact keeps its identity" (baseline.sql:64-66).
- Checked by the daemon: at a background pass for messages (daemon message_cleanup.rs); nothing for the other classes short of a rebuild of the family.
- Document: baseline.sql:64-66; crates/daemon/src/search_replacement/selection/residue.rs:1 names the question ("can hold a text that the Kernel no longer does").

### S09 search: the words index holds exactly the live rows
- Made true by: the lexical row is inserted in the batch transaction with its occurrence (crates/retrieval/src/lexical/index.rs:113; batch.rs:685-699) and deleted in the transaction that tombstones it (index.rs:131; batch.rs:671-680).
- Can be broken by: damage only; both sides are one transaction.
- Checked by the daemon: at a use of a seed: "one lexical row per live occurrence" (crates/daemon/src/search_seed.rs:450); `integrity_check` there also re-tokenizes the index (crates/retrieval/src/coverage.rs:433). Not at each start.
- Document: baseline.sql:90-94 ("One row per live occurrence ... Tombstoning an occurrence deletes its row").

### S10 search: each live row has a vector or a job that will make one
- Made true by: the batch queues one `pending` job per new live row in the same transaction (batch.rs:703-720), and the vector is inserted by crates/retrieval/src/vectors.rs:157.
- Can be broken by: no crash needed. PREMISE WRONG twice: classes `raw_tool_spans` and `repository_documents` are lexical only and queue no job (`dense_eligible`, batch.rs:110-116; `queues_work`, batch.rs:478-489), and a batch with no vector generation queues none for any class (`if let Some(generation)`, batch.rs:703). The checker also counts a `failed` job as one "that will make" a vector, and crates/retrieval/src/identity_sweep.rs:128-136 deletes vectors and finished jobs of a generation.
- Checked by the daemon: at a use of a seed: "every completed job with its vector" (search_seed.rs:450). Not at start, as far as found.
- Document: batch.rs:110 ("raw tool spans and repository documents stay lexical-only"); baseline.sql:136-142 (a pending row is the crash source of the job table).

### S11 search: no family directory stands beside the selected one
- Made true by: retirement of the old family behind a selection: `retire` (crates/daemon/src/search_replacement/selection/retirement.rs:73), `remove_retiring_family` (retirement.rs:353), and `delete_sqlite_family` (crates/daemon/src/projection_lifecycle.rs:1079, 1177; storage:2607). The new family's `bootstrap.json` carries the `retiring` family (selection.rs:57-64), which is what a later run can finish from.
- Can be broken by: a kill between the profile's switch to the new family and the removal of the old one; two steps on the file system. Not sure of the exact lines: I did not read retirement.rs or recovery.rs.
- Checked by the daemon: not sure; `built_from` walks every family, staged seed and replacement in work (crates/daemon/src/search_replacement/selection/residue.rs:8-14), and selection/recovery.rs exists. Whether a start removes a left family I did not find.
- Document: docs/search-projection.md:134-136 (families and what they earn); no line found for the removal.

### S12 lease: the selected family's lease file holds an epoch, and the projection's fence is not beyond it
- Made true by: the same code as M03: the projection opens with `storage::open_sqlite` (crates/daemon/src/search_projection.rs:153), so the lease file stands in the directory of `search.sqlite` and is raised above the fence before the fence row is written (storage:2285, storage:2382).
- Can be broken by: as M03: power loss (the lease write is not synced, crates/lease/src/lib.rs:1055), a restore or removal of the lease file alone, an empty or short file after a kill at its creation. A family copied from a seed starts with the seed's fence and a new lease file; the open's `acquire_above` covers that.
- Checked by the daemon: at start of the family's open, repaired or refused as in M03 (crates/lease/src/lib.rs:781-787, 1023-1038; storage:3363-3386).
- Document: docs/properties/shared-primitives/catalog.md:108, :110.

### F01 run record: a stopped root's lifecycle record does not say that a daemon runs
- Made true by: an orderly stop writes `stopping` first (`begin_stopping`, crates/host-runtime/src/lifecycle.rs:329-335) and removes the record under the instance lock, fenced by launch and daemon identity (lifecycle.rs:337-345 comment). The record is written by `write_lifecycle_record` (lifecycle.rs:309); phases are `starting`, `running`, `stopping` (lifecycle.rs:219-243).
- Can be broken by: any kill of a running daemon: nothing removes the record, so `running` stays. This is the expected state after a crash, so "residue" fits.
- Checked by the daemon: at start and at each probe, by the lock and not by the record: a free lifetime lock classifies the host as stopped whatever the record says (`instance_lock_free`, lifecycle.rs:758-767; `LifecycleState::Stopped` at lifecycle.rs:843, 927), and `pid` decides nothing (lifecycle.rs:245-246). Not verified that the next start overwrites the record with `starting`.
- Document: docs/host-wire-protocol.md:135 (the three phases; cleanup "runs under the instance lock before lock release") and :4919.

### F02 logs: no store of a stopped root holds an unapplied write-ahead log
- Made true by: not a rule of the product. SQLite checkpoints at the clean close of the last connection; the daemon truncates on purpose only in places: the Memory Store behind a session delete (`truncate_write_ahead_log`, ms:9750-9772, called at dlib:8538), the kernel writer (crates/kernel/src/open.rs:883) and the projection (crates/daemon/src/search_projection.rs:258-268).
- Can be broken by: any kill, and a clean stop whose close did not checkpoint. "SQLite does not sync the truncation, so a power cut can bring the frames back" (ms:9751-9752).
- Checked by the daemon: at start: a store with a `-wal` or `-journal` is copied and replayed in a private copy for inspection (storage:3141-3170), then the read-write open recovers it; the kernel has its own open. No refusal.
- Document: docs/host-wire-protocol.md:1309 (`ok` of `session.delete` waits for the truncation of the Memory Store's log).

## Notes for the seat

- Premise wrong or not a product rule: M02 (`pass_trace`, `transform_session_roots` stand without `cache_state`), Q01 (a job completed through `taken_in_before` carries the kernel tip, not the receipt's commit), S08 (only ended `messages` rows are reclaimed), S10 (two classes are lexical only; no generation means no job). Not rules of the product, and marked info or residue by the checker already: Q04, X04, U02, F02. Q03 misses jobs of a route with a principal (`project` is the reader key).
- Not sure, with what I saw written under the rule: X02, U02, S01, S04, S06, S07, S11, and the harness and clock points of X01.
- Not done: none of the 28 is missing, but X03, S01, S04, S06, S07 and S11 rest on files I did not read to the end (named under each).
- No call was stopped by a tool or a provider. One slip of mine: a search pattern in double quotes held backquoted words, so the shell tried to run `store_write_failed` and `session.delete` as commands; both answered "command not found", nothing ran and nothing was written.
- Line numbers of crates/retrieval/baseline.sql comments and of lifecycle.rs:337-345 were read from output with blank lines removed or cut; they can be off by a line or two.
