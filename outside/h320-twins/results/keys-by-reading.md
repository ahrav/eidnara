# The keys of the daemon's state, by reading

A helper of seat h320 read the sources at `b21f05bf5` (non-test code) for the key of each piece of state that outlives a
request. Its answer stands below as it gave it; the paths are those of the checkout. The seat checked by hand the lines
that its requests cite and no others.

## Result

Principal is part of four kinds of key: the capture queue (inside the `project` string), the capture lease and outstanding-checkpoint keys, the kernel operation keys (receipts and use-outcome commits), and the kernel read scope. Every other per-session or per-route key I read holds only the session id, or `(project_root, harness, session)`. Twins that share a root and session therefore share those states.

The capture queue keeps the twins apart, but only by refusing the second one. The check is keyed by session id alone. Once one twin has rows for a session, the other twin's captures of that session return `project_mismatch`.

Twins that differ only in `project_root` share every session-keyed state below. They also meet the cross-root lineage refusal.

Paths below are absolute, under ``. Only non-test code was read.

## 1. Session registry and route binding

| State | Location | Key | Principal in key | Root in key |
|---|---|---|---|---|
| Daemon route bindings | `crates/daemon/src/lib.rs:330` | `by_route: HashMap<RouteHandle, BoundRoute>`. One entry per route. | No | No (`project_root` is a field, `lib.rs:274`) |
| Sibling test | `lib.rs:492-497` | `other.binding.session == route.binding.session` | No | No |
| Other-keys test | `lib.rs:422`, `lib.rs:444-450` | `kept.harness == binding.harness && kept.session == binding.session` | No | No |
| Bind | `lib.rs:15421-15436`, `bind_session` at `lib.rs:5223-5262` | `principal: identity.principal` (`lib.rs:5254`) is stored. No duplicate check; returns `BindOutcome::Accept`. | Stored, not keyed | Stored |
| Host route map | `crates/host-runtime/src/model_execution/mod.rs:53`, `543-547` | `HashMap<RouteHandle, SessionKey>`, built from `project_root`, `harness`, `session` | No | Yes |
| Host session key | `crates/host-runtime/src/model_execution/supervisor.rs:37-41` | `pub project_root`, `pub harness`, `pub session: String` | No | Yes |
| Host session index | `supervisor.rs:125`, `338` | `sessions: HashMap<RunKey, SessionEntry>`, with `RunKey::Public(SessionKey)` | No | Yes |
| Run idempotency | `supervisor.rs:506-531` | `index.sessions.get(&RunKey::Public(key.clone()))`; `"idempotency_conflict"` (524), `"session_deleted"` (528) | No | Yes |
| Session resolver | `crates/daemon/src/session_resolver.rs:20-52`; `lib.rs:4422` | `resolve_session(project_root, harness, instance_token)`. Production uses `MissingSessionResolver`, which returns `Ok(None)`. | No | n/a |

A second route with the same session id binds with no refusal. The host session entry is shared. A second route whose body matches the live run gets that run's id. A different body gets `idempotency_conflict`.

The strings `session_in_use`, `another root` as an error, and the "chosen name" rule from your brief do not occur in non-test production code (grep across `crates/`). The nearest refusal is `CROSS_ROOT_LINEAGE_MESSAGE` at `lib.rs:1084-1086` ("this session is not open on this route; start a new session."). `session_proven_on_root` (`lib.rs:5901-5912`) returns it as `session_unresolved` (`lib.rs:18697-18702`). It reads `transform_session_roots` by `WHERE session_id = ?1` (`crates/memory-store/src/lib.rs:8963-8964`). No refusal reads `principal`.

## 2. Capture queue

| State | Location | Key | Principal | Root |
|---|---|---|---|---|
| `memory_capture_jobs` table | `crates/memory-store/baseline.sql:69-87` | `job_id TEXT PRIMARY KEY`; columns `project`, `harness`, `session_id`, `message_id`, `role`, `text`. No principal column. | Only through `project` | Only through `project` |
| `project` value | `crates/daemon/src/kernel_routes/project.rs:120-125` | `format!("{}:{}", self.digest, principal.term)` when a principal is named, else `self.digest` | Yes | Yes (digest of canonical root) |
| `job_id` | `crates/memory-store/src/memory_capture.rs:663-677` | SHA-256 over `project, harness, session_id, message_id, role, redacted text` | Yes | Yes |
| Indexes | `baseline.sql:89-91` | `idx_memory_capture_pending (project,harness,created_at_ms) WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL`; `idx_memory_capture_session_project (session_id,project)` | Yes | Yes |
| Session mismatch check | `memory_capture.rs:1113-1118` | `"SELECT EXISTS(SELECT 1 FROM memory_capture_jobs WHERE session_id=?1 AND project<>?2)"` returns `ProjectMismatch` | No (session id only) | No (session id only) |
| Mismatch reply | `crates/daemon/src/memory_capture.rs:2698-2700` | `respond(json!({"state":"project_mismatch",...}))` | n/a | n/a |
| Lease key | `crates/daemon/src/memory_capture/native.rs:23`, `603`, `921`; `memory_capture.rs:2282-2284` | `type LeaseKey = (String, String)`; `(capture_project(&binding), binding.harness.clone())`; `capture_project` = `binding.reader().reader_key()` | Yes | Yes |
| Outstanding checkpoints | `memory_capture.rs:2048`; `native.rs:616` | `outstanding: HashMap<String, usize>`, read as `.outstanding(&key.0)` | Yes | Yes |
| Batch query | `memory_capture.rs:169-172`, `177-181`, `164` | `... WHERE rowid IN (...) AND +project=?1 AND +harness=?2 AND +commit_seq IS NULL AND +abandoned_at_ms IS NULL AND prepared_json IS NULL AND +rowid>?6 AND (?4 IS NULL OR +session_id=?4 OR +rowid>?5) ...`, then `LIMIT 32` (`MAX_CAPTURE_BATCH_JOBS`, line 47) | Yes (one principal per batch) | Yes |
| Session gate | `memory_capture.rs:1200-1206` | `kept_for_own_session_through` returns the rowid at store open | n/a | n/a |
| Extractor request | `crates/daemon/src/memory_capture.rs:796-802`; `native.rs:447-460`; call at `native.rs:2028` | `json!({"messages":messages,"existing_memories":existing})`; `messages_for` sets `id: format!("source_{}", index + 1)` and `text: job.text.clone()` | n/a | n/a |
| Existing memories in prompt | `crates/daemon/src/memory_capture.rs:3195-3216` | `select_existing_memories(&kernel, &self.reader, ...)`, with `reader = binding.reader()` (`native.rs:543`) | Yes | Yes |
| Fragment dedupe | `memory_capture.rs:2042`, `2052`, `2478` | `sessions: HashMap<String, SessionCaptureMemo>`; `memo.contains(&binding.session, &digest)` | No | No |

Batch composition: the query has no `GROUP BY`. It returns the first 32 ripe rows, in rowid order, of one `(project, harness)` queue. One batch can hold rows from several sessions. When a session gate is set, rows of other sessions queued before store open are excluded. Rows of other sessions queued after open still pass `rowid>?5`. A batch never mixes principals or roots, because `project` is in the `WHERE` clause.

Enforcement of "captured under one name, or under none": `memory_capture.rs:1115` compares `project` with the session id alone. The query has no `commit_seq` filter, so pending, completed, and abandoned rows all count. Rows stay until pruning (`CAPTURE_REPLAY_RETENTION_MS`, `memory_capture.rs:72`, 30 days) or until `session.delete`.

## 3. Per-session rows in the memory store and kernel

| State | Location | Key | Principal | Root |
|---|---|---|---|---|
| Session row, including to-do state (`ModuleMeta.last_todo_state`, `memory-store/src/lib.rs:2343`, `2372`) | `baseline.sql:12-19`; insert `lib.rs:8644` | `session_id TEXT PRIMARY KEY` | No | No |
| Block identities | `baseline.sql:32-39` | `(session_id, mid)` | No | No |
| Covered system messages | `baseline.sql:52-58` | `(session_id, ordinal)` | No | No |
| History segments (folds) | `baseline.sql:96-115` | `(session_id, sequence)` | No | No |
| Chunk transcripts | `baseline.sql:171-181` | `(session_id, history_segment_seq)` | No | No |
| Pending history publications | `baseline.sql:596-601` | `session_id TEXT PRIMARY KEY` | No | No |
| History side-channel outbox | `baseline.sql:968-985` | `(session_id, firing_seq, kind, source_start, source_end, item_index)` | No | No |
| Primer candidates | `baseline.sql:937-951` | `UNIQUE(project_path, harness, session_id, source_start_message_id, source_end_message_id)` | No | No (`project_path` is the authority path) |
| Tags, user hints, temporal marks, channel1 appends | `baseline.sql:186-205`, `219-244` | `(session_id, tag_number)`, `(session_id, block_id)` | No | No |
| Reduce, wrapup, recomp command ledgers | `baseline.sql:208-217`, `246-272` | `(session_id, command_id)` | No | No |
| Pending agent drops | `baseline.sql:150-159` | `UNIQUE(session_id, target_id)` | No | No |
| Facade mutation ledger | `baseline.sql:991-999`; caller `lib.rs:15026-15027`, `15084` | `(identity_scope, tool, action, command_id)`; `identity_scope` is the `session` value, which is `facade_scope.conversation_key` (bound session, `lib.rs:14052-14055`) | No | No |
| Session notes | `baseline.sql:313-357`; `note_deliveries` `360-373` | `session_id` and `project_path` columns; `UNIQUE(note_id, session_id, delivered_pass_fingerprint)` | No | No |
| Transform session roots | `baseline.sql:817-822` | `PRIMARY KEY(session_id, project_root)` | No | Yes |
| MemoryReviewer jobs | `baseline.sql:517-540`; `crates/daemon/src/memory_reviewer/worker.rs:411` | `UNIQUE(project, causal_identity)`; `project = binding.kernel_project.digest()` | No | Yes (digest) |
| MemoryReviewer receipts, attempts | `baseline.sql:700`, `737` | `(project, causal_identity)`; `(project, causal_identity, generation, attempt_index)` | No | Yes |
| Handoff key | `crates/daemon/src/memory_reviewer/handoff.rs:104-115` | SHA-256 over `project_digest, session_id, template` | No | Yes |
| Classifier receipts and attempts | `baseline.sql:419-466` | `(project, producer, operation_key)`; `project` value not traced | Not read | Not read |
| Note evaluation claims | `baseline.sql:1174-1199` | `UNIQUE (project, task_kind, acquisition_id)`; `project` value not traced | Not read | Not read |
| Kernel use-outcome session | `crates/kernel/src/schema.rs:189` | `UNIQUE(project_digest,harness,session_id)` | No | Yes |
| Kernel use outcome (served memories) | `crates/kernel/src/use_outcome.rs:89-100`, `334-341`; `schema.rs:194` | `use_outcome_id` = SHA-256 of `(project_digest, harness, session_id, served_set_digest)`; writer sets `project_digest: project.digest()` (`crates/daemon/src/use_outcome_writer.rs:541`) | No | Yes |
| Kernel commit key for the use outcome | `use_outcome_writer.rs:521-523` | `project.operation_key(FAMILY, "{session}:{digest}")` | Yes | Yes |
| Kernel operation receipts | `schema.rs:42` `UNIQUE(producer,operation_key)`; `crates/daemon/src/kernel_routes/project.rs:141-146` | `format!("{}:{family}:{operation_key}", self.reader_key())` | Yes | Yes |
| Source descriptor identity | `crates/daemon/src/harness_sources.rs:55-59`; `source_capture.rs:553` | `SessionIdentity { project_id: offer.project.digest(), harness, session_id }` | No | Yes |
| Source settlement key | `crates/daemon/src/memory_capture/cite.rs:123-131` | `project_id: job.project.clone()` (principal-bearing) | Yes | Yes |

Session delete reaches the twin's rows. `MemoryStore::delete_session` (`memory-store/src/lib.rs:9679-9760`) runs `DELETE FROM {table} WHERE session_id = ?1` for every table with a `session_id` column. This includes `memory_capture_jobs`, `cache_state`, and `transform_session_roots`. Notes are the only exception (`project_path = ?2 AND type = 'session'`). The caller is `lib.rs:8568`. It also clears `capture_memo` for the session (`lib.rs:8589-8593`).

## 4. In-memory caches keyed by session or root

| State | Location | Key type | Principal | Root |
|---|---|---|---|---|
| Route bindings, review switch | `lib.rs:330`, `333`, `400-408`, `543-547` | `RouteHandle`; `reviewed: HashMap<PathBuf, ...>` (newest binding per root) | No | Yes (as spelled) |
| Transform snapshots | `lib.rs:2325-2326`, insert `2385` | `HashMap<String, TransformSnapshot>`, `session_id` | No | No |
| Serialized outputs | `crates/daemon/src/transform.rs:466`, insert `536` | `HashMap<String, SerializedOutputSession>`, `session_id` | No | No |
| Native outputs | `lib.rs:2962-2963`, insert `3022` | `HashMap<String, RetainedNativeOutput>`, `session_id` | No | No |
| Boundary tokens | `lib.rs:2732-2733`, insert `2431` | `HashMap<String, BoundaryTokenCacheSession>`, `session_id` | No | No |
| Tag mint frontier | `transform.rs:9508`, insert `9560` | `HashMap<String, TagMintFrontierMemo>`, `session_id` | No | No |
| State-sync seeds | `lib.rs:1376-1377`, `12404` | `HashMap<String, StateSyncSeedSession>`, `binding.session` | No | No |
| Transform pages | `lib.rs:1527-1528`, `1606` | `HashMap<String, TransformPageSession>`, `session_id` | No | No |
| Prompt surface epochs | `lib.rs:3191`, `10080` | `HashMap<String, PromptSurfaceSelection>`, `session_id` | No | No |
| Scheduler observations | `lib.rs:3189`, `6208-6212` | `HashMap<String, SchedulerObservation>`, `session_id` | No | No |
| Wrapup, recomp, reattaching, live history | `lib.rs:3177-3180`, `6351`, `6365` | `HashMap<String, _>` or `HashSet<String>`, session id | No | No |
| Transform session roots | `lib.rs:3276` | `HashMap<String, HashSet<PathBuf>>`, session id | No | Yes (value) |
| Transform route channels | `lib.rs:3271` | `HashMap<RouteHandle, (String, PathBuf)>` | No | Yes (value) |
| Unsupported sessions, missing facade ids | `lib.rs:3257`, `3291` | `HashSet<String>`, session id | No | No |
| Capture fragment memo | `memory_capture.rs:2042-2048` | `HashMap<String, SessionCaptureMemo>`, session id; `outstanding` keyed by capture project | No (memo) / Yes (outstanding) | No / Yes |
| Failure memo | `crates/daemon/src/memory_capture/failures.rs:318-330`; refusal at `failures.rs:1540` | `sessions: HashMap<String, SessionCalls>`, `active: HashMap<String, u64>`, session id. Failure capture is off when `binding.principal.is_some()`. | No | No |
| Capture leases | `native.rs:23`, `29-30` | `LeaseKey = (capture project, harness)` | Yes | Yes |
| Config cache | `crates/daemon/src/config.rs:738-746` | `admitted_projects: VecDeque<(PathBuf, Admitted)>`, per root | No | Yes |
| Open loads | `lib.rs:3147` | `HashMap<OsString, RunningLoad>`, root bytes | No | Yes |
| Note evaluation capability | `lib.rs:3265` | `HashMap<OsString, bool>`, resolved root bytes | No | Yes |
| Note evaluator registrations | `lib.rs:3268` | `HashMap<String, Vec<...>>`, notes project | No | No |
| Source capture memo | `source_capture.rs:206`, key at `963-969` | `HashMap<String, MemoEntry>`; key = incarnation, class code, revision, representation, identity fields. Identity fields not read. | Not read | Not read |
| Tail hygiene memo | `tail_hygiene.rs:264-272`, `323`; `lib.rs:8372` | `(namespace: u64, session id)`, namespace from `store.tag_cache_namespace()` | No | No |
| Change detection | `memory_reviewer/change_detection.rs:150`, `188` | `quiet_at: HashMap<String, i64>`, project | Not per principal | Yes |
| MemoryReviewer resume | `memory_reviewer/review_cycle.rs:255`, `1190` | `HashMap<String, String>`, `project_digest` | No | Yes |
| Edit receipts | `crates/daemon/src/edit_receipts.rs:230`, `265-266` | `BTreeMap<String, ProjectReceipts>`; string not traced | Not read | Not read |
| Model-execution routes | `model_execution/mod.rs:53-54` | `HashMap<RouteHandle, SessionKey>`, `HashMap<RouteHandle, RouteShown>` | No | Yes |
| Token cache | `crates/daemon/src/token_cache.rs:101-109` | `[u8; 32]`; derivation not read | n/a (text) | n/a (text) |
| Clean-text set | `crates/daemon/src/served_text.rs:36-38` | `HashSet<u64>` of keyed hash of text | n/a (text) | n/a (text) |

## 5. Log lines

Daemon stderr is redirected into `eidnara.log`. `daemon_log_path` is `coordination_dir_path(None)?.join("eidnara.log")` (`crates/daemon/src/bin/eidnara-host.rs:1607-1608`), and the spawn code dup2s the log fd onto fds 1 and 2 (`crates/daemon/src/bin/eidnara_host/spawn.rs:465-466`). The coordination directory sits under the data directory (`crates/host-runtime/src/lifecycle.rs:48-49`).

- Raw session ids are logged. `lib.rs:5486-5489` writes `"transform_page_collection_discarded session={session_id} ..."`. `lib.rs:3009` and `3031` write `session={session_id}` and `session={oldest}`. `history_summarizer_chunk.rs:1061-1062` writes `session={}`. `history_summarizer_archive.rs:333` writes `session={session_id}`. `history_summarizer.rs:753` and `2471` and `lib.rs:6627` write `for {session_id}`. `transform.rs:13474-13476` logs `duplicate_tool_use_report(session_id, ...)`; its formatter was not read.
- Hashed session id. `memory_reviewer/change_detection.rs:2165-2167` logs the first 16 hex characters of `Sha256(read.session)`.
- Text. I found no log line that writes message text, memory text, or a query string. The `reportln!` and `eprintln!` call sites I searched use fixed text, counts, or error codes.
- Not read. `compression_fidelity_observation.rs:106-112` and `search_seed.rs:712-719` write JSON reports to files. Their struct fields were not read.

## Shared by twins who differ only in principal

Twins share a root, harness, and session id. These states do not include principal in their key:

1. Host session entry and run index: `supervisor.rs:37-41`, `338`, `506-531`.
2. Host route map: `model_execution/mod.rs:53`, `543-547`.
3. Route bindings and sibling checks: `lib.rs:330`, `422`, `444-450`, `492-497`. Fold authority treats the twins as siblings.
4. Review switch per root: `lib.rs:333`, `400-408`. The review runs under the newest binding of the root (`latest_for_root`, `lib.rs:543-547`), so whichever twin bound last sets the principal.
5. Every `session_id`-keyed table in section 3, including `cache_state`, history, tags, hints, marks, command ledgers, outbox, `facade_mutation_ledger`, and session notes.
6. `transform_session_roots` (session, root) and the cross-root refusal.
7. Capture fragment memo (`memory_capture.rs:2042`, `2478`): one twin's seen fragment digest makes the other twin skip that fragment before it reaches the store.
8. Failure memo (`failures.rs:319`, `330`).
9. In-memory per-session caches in section 4: transform snapshots, serialized outputs, native outputs, boundary tokens, tag mint frontier, state-sync seeds, transform pages, prompt surface epochs, scheduler observations, wrapup, recomp, reattaching, unsupported sessions, missing facade ids, and tail hygiene.
10. Kernel use-outcome rows and their ids (`use_outcome.rs:89-100`). The commit key does include principal, so the row and the commit do not match on the same field.
11. MemoryReviewer jobs, receipts, attempts, and handoff keys, all keyed by project digest and session.
12. `session.delete` (`lib.rs:8568`), which deletes the other twin's rows in every project and principal.

Principal is in the key for the capture queue, capture leases, outstanding checkpoints, kernel operation keys, and the source settlement key. Twins that differ only in principal get separate queues and separate receipts.

## Twins that differ only in project root

Session-keyed states (items 5, 7, 8, 9, and the section 3 table) are shared, as above. Root-keyed states separate the twins: the supervisor key, the capture queue `project` digest, `reviewed`, `ConfigCache`, `open_loads`, and kernel operation keys. The cross-root lineage refusal (`lib.rs:5901-5912`) applies once the session has lineage on the first root. The capture mismatch check (`memory_capture.rs:1115`) still refuses the second root's captures for that session.

## Not read

- The kernel's handling of a duplicate `use_outcome_id` (`use_outcome.rs:334-341` onward).
- The `send` path of the supervisor. Only `existing_session_outcome` was read.
- The kernel `lineage_id` derivation and source-capture identity fields.
- How `cite.rs` settlement matches the digest-keyed source capture entries (`source_capture.rs:553`) and the principal-keyed ones (`cite.rs:128`).
- The `project` values for classifier receipts and note evaluation claims.
- The `ProjectReceipts` key in `edit_receipts.rs`.
- `named_files`, `summarizer_failures`, and `block_order::Judging`.
- `guidance_dates` has no production write I could find, only a test write.
