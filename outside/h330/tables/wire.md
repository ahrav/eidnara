
### arm `on`, fault `none`, cell `wf0001` (commit e35d9790b, 2026-12-30T12:07:08.980Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | accepted, 1 job | 85 | context/store.db-wal: 4, context/kernel/kernel.sqlite-wal: 1, context/kernel/kernel.sqlite: 1; first 72 ms behind the send, -13 ms against the answer | context/kernel/kernel.sqlite-wal; context/kernel/kernel.sqlite:decisions.decision_payload | context/kernel/kernel.sqlite-wal; context/kernel/kernel.sqlite:decisions.decision_payload | context/kernel/kernel.sqlite-wal; context/kernel/kernel.sqlite:decisions.decision_payload | context/kernel/kernel.sqlite; context/kernel/kernel.sqlite:decisions.decision_payload |
| `ta` memory.capture: an assistant's message on its session's route | accepted, 1 job | 60 | context/store.db-wal: 5; first 50 ms behind the send, -10 ms against the answer | 0 | 0 | 0 | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | work | 25 | 0 | 0 | 0 | 0 | 0 |
| `ws` memory.capture.submit: the work's hand-back under its lease (a memory that quotes the typed sentence) | processed | 90 | 0 | 0 | 0 | 0 | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 5 | 0 | 0 | 0 | 0 | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 10 | 0 | 0 | 0 | 0 | 0 |
| `tr` memory.capture for the same session id from a route of another project root | project_mismatch | 13 | 0 | 0 | 0 | 0 | 0 |
| `tp` memory.capture for the same session from a route that names a principal | project_mismatch | 6 | 0 | 0 | 0 | 0 | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 4 | 0 | 0 | 0 | 0 | 0 |
| `da` memory.capture for a session that is deleted next | accepted, 1 job | 16 | context/store.db-wal: 1; first 10 ms behind the send, -6 ms against the answer | 0 | 0 | 0 | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 35 | 0 | 0 | 0 | 0 | 0 |
| `dd` memory.capture for the deleted session | accepted, no job | 9 | 0 | 0 | 0 | 0 | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 4 | 0 | 0 | 0 | 0 | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 11 | 0 | 0 | 0 | 0 | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 11 | context/store.db-wal: 5, context/.inspect-*/store.db: 3, context/store.db: 3; first 5 ms behind the send, -6 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 10 | context/store.db-wal: 2, context/.inspect-*/store.db: 2, context/store.db: 2; first 5 ms behind the send, -5 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 10 | context/store.db-wal: 1; first 5 ms behind the send, -5 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | context/store.db-wal; row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 17 | context/store.db-wal: 1, context/.inspect-*/store.db: 1, context/store.db: 1; first 11 ms behind the send, -6 ms against the answer | context/store.db-wal; row user_memories.content | context/store.db-wal; row user_memories.content | context/store.db; row user_memories.content | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 6 | 0 | 0 | 0 | 0 | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | error session_unresolved | 12 | 0 | 0 | 0 | 0 | 0 |
| `wr` memory.capture.next behind the restart (no word of its own) | ready | 9 | 0 | 0 | 0 | 0 | 0 |

Searched: behind-submit: 20 files, 2532124 bytes; at-rest: 20 files, 2556957 bytes; killed: 22 files, 2558711 bytes; restarted: 22 files, 2125880 bytes; stopped: 18 files, 1788096 bytes. Write calls of the daemon that carried a word of the cell: 24. Notes: [667 ms] the leased work shows 2 messages to the model fixture/deterministic / [5692 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":true,"auto_capture":true,"auto_promote":true},"source_cap

### arm `on`, fault `none`, cell `wf0002` (commit e35d9790b, 2026-12-30T12:07:08.986Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | accepted, 1 job | 108 | context/store.db-wal: 4, context/kernel/kernel.sqlite-wal: 1, context/kernel/kernel.sqlite: 1; first 99 ms behind the send, -9 ms against the answer | context/kernel/kernel.sqlite-wal; context/kernel/kernel.sqlite:decisions.decision_payload | context/kernel/kernel.sqlite-wal; context/kernel/kernel.sqlite:decisions.decision_payload | context/kernel/kernel.sqlite-wal; context/kernel/kernel.sqlite:decisions.decision_payload | context/kernel/kernel.sqlite; context/kernel/kernel.sqlite:decisions.decision_payload |
| `ta` memory.capture: an assistant's message on its session's route | accepted, 1 job | 29 | context/store.db-wal: 5; first 18 ms behind the send, -11 ms against the answer | 0 | 0 | 0 | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | work | 23 | 0 | 0 | 0 | 0 | 0 |
| `ws` memory.capture.submit: the work's hand-back under its lease (a memory that quotes the typed sentence) | processed | 78 | 0 | 0 | 0 | 0 | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 5 | 0 | 0 | 0 | 0 | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 9 | 0 | 0 | 0 | 0 | 0 |
| `tr` memory.capture for the same session id from a route of another project root | project_mismatch | 12 | 0 | 0 | 0 | 0 | 0 |
| `tp` memory.capture for the same session from a route that names a principal | project_mismatch | 7 | 0 | 0 | 0 | 0 | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 3 | 0 | 0 | 0 | 0 | 0 |
| `da` memory.capture for a session that is deleted next | accepted, 1 job | 15 | context/store.db-wal: 1; first 11 ms behind the send, -4 ms against the answer | 0 | 0 | 0 | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 38 | 0 | 0 | 0 | 0 | 0 |
| `dd` memory.capture for the deleted session | accepted, no job | 9 | 0 | 0 | 0 | 0 | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 4 | 0 | 0 | 0 | 0 | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 12 | 0 | 0 | 0 | 0 | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 11 | context/store.db-wal: 5, context/.inspect-*/store.db: 3, context/store.db: 3; first 6 ms behind the send, -5 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 11 | context/store.db-wal: 2, context/.inspect-*/store.db: 2, context/store.db: 2; first 6 ms behind the send, -5 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 12 | context/store.db-wal: 1; first 7 ms behind the send, -5 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | context/store.db-wal; row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 16 | context/store.db-wal: 1, context/.inspect-*/store.db: 1, context/store.db: 1; first 10 ms behind the send, -6 ms against the answer | context/store.db-wal; row user_memories.content | context/store.db-wal; row user_memories.content | context/store.db; row user_memories.content | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 5 | 0 | 0 | 0 | 0 | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | error session_unresolved | 12 | 0 | 0 | 0 | 0 | 0 |
| `wr` memory.capture.next behind the restart (no word of its own) | ready | 9 | 0 | 0 | 0 | 0 | 0 |

Searched: behind-submit: 20 files, 2532134 bytes; at-rest: 20 files, 2556967 bytes; killed: 22 files, 2558721 bytes; restarted: 22 files, 2125878 bytes; stopped: 18 files, 1788096 bytes. Write calls of the daemon that carried a word of the cell: 24. Notes: [721 ms] the leased work shows 2 messages to the model fixture/deterministic / [5725 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":true,"auto_capture":true,"auto_promote":true},"source_cap

### arm `capoff`, fault `none`, cell `wf0003` (commit e35d9790b, 2026-12-30T12:07:08.991Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | disabled | 8 | 0 | 0 | 0 | 0 | 0 |
| `ta` memory.capture: an assistant's message on its session's route | disabled | 6 | 0 | 0 | 0 | 0 | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | disabled | 7 | 0 | 0 | 0 | 0 | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 32 | 0 | 0 | 0 | 0 | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 32 | 0 | 0 | 0 | 0 | 0 |
| `tr` memory.capture for the same session id from a route of another project root | disabled | 19 | 0 | 0 | 0 | 0 | 0 |
| `tp` memory.capture for the same session from a route that names a principal | disabled | 8 | 0 | 0 | 0 | 0 | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 9 | 0 | 0 | 0 | 0 | 0 |
| `da` memory.capture for a session that is deleted next | disabled | 20 | 0 | 0 | 0 | 0 | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 92 | 0 | 0 | 0 | 0 | 0 |
| `dd` memory.capture for the deleted session | disabled | 5 | 0 | 0 | 0 | 0 | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 6 | 0 | 0 | 0 | 0 | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 14 | 0 | 0 | 0 | 0 | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 12 | context/store.db-wal: 5, context/.inspect-*/store.db: 3, context/store.db: 3; first 7 ms behind the send, -5 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 14 | context/store.db-wal: 2, context/.inspect-*/store.db: 2, context/store.db: 2; first 7 ms behind the send, -7 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 15 | context/store.db-wal: 1; first 12 ms behind the send, -3 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | context/store.db-wal; row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 19 | context/store.db-wal: 1, context/.inspect-*/store.db: 1, context/store.db: 1; first 12 ms behind the send, -7 ms against the answer | context/store.db-wal; row user_memories.content | context/store.db-wal; row user_memories.content | context/store.db; row user_memories.content | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 7 | 0 | 0 | 0 | 0 | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | error session_unresolved | 13 | 0 | 0 | 0 | 0 | 0 |
| `wr` memory.capture.next behind the restart (no word of its own) | disabled | 4 | 0 | 0 | 0 | 0 | 0 |

Searched: at-rest: 20 files, 2288973 bytes; killed: 22 files, 2290157 bytes; restarted: 22 files, 1853331 bytes; stopped: 18 files, 1779335 bytes. Write calls of the daemon that carried a word of the cell: 15. Notes: [3973 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":true,"auto_capture":false,"auto_promote":true},"source_ca

### arm `capoff`, fault `none`, cell `wf0004` (commit e35d9790b, 2026-12-30T12:07:08.986Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | disabled | 57 | 0 | 0 | 0 | 0 | 0 |
| `ta` memory.capture: an assistant's message on its session's route | disabled | 10 | 0 | 0 | 0 | 0 | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | disabled | 12 | 0 | 0 | 0 | 0 | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 7 | 0 | 0 | 0 | 0 | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 19 | 0 | 0 | 0 | 0 | 0 |
| `tr` memory.capture for the same session id from a route of another project root | disabled | 21 | 0 | 0 | 0 | 0 | 0 |
| `tp` memory.capture for the same session from a route that names a principal | disabled | 8 | 0 | 0 | 0 | 0 | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 5 | 0 | 0 | 0 | 0 | 0 |
| `da` memory.capture for a session that is deleted next | disabled | 13 | 0 | 0 | 0 | 0 | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 85 | 0 | 0 | 0 | 0 | 0 |
| `dd` memory.capture for the deleted session | disabled | 5 | 0 | 0 | 0 | 0 | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 5 | 0 | 0 | 0 | 0 | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 16 | 0 | 0 | 0 | 0 | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 11 | context/store.db-wal: 5, context/.inspect-*/store.db: 3, context/store.db: 3; first 6 ms behind the send, -5 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 13 | context/store.db-wal: 2, context/.inspect-*/store.db: 2, context/store.db: 2; first 7 ms behind the send, -6 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 12 | context/store.db-wal: 1; first 9 ms behind the send, -3 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | context/store.db-wal; row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 17 | context/store.db-wal: 1, context/.inspect-*/store.db: 1, context/store.db: 1; first 11 ms behind the send, -6 ms against the answer | context/store.db-wal; row user_memories.content | context/store.db-wal; row user_memories.content | context/store.db; row user_memories.content | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 6 | 0 | 0 | 0 | 0 | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | error session_unresolved | 11 | 0 | 0 | 0 | 0 | 0 |
| `wr` memory.capture.next behind the restart (no word of its own) | disabled | 4 | 0 | 0 | 0 | 0 | 0 |

Searched: at-rest: 20 files, 2288969 bytes; killed: 22 files, 2290153 bytes; restarted: 22 files, 1853344 bytes; stopped: 18 files, 1779335 bytes. Write calls of the daemon that carried a word of the cell: 15. Notes: [3966 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":true,"auto_capture":false,"auto_promote":true},"source_ca

### arm `memoff`, fault `none`, cell `wf0005` (commit e35d9790b, 2026-12-30T12:07:08.988Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | disabled | 11 | 0 | 0 | 0 | 0 | 0 |
| `ta` memory.capture: an assistant's message on its session's route | disabled | 8 | 0 | 0 | 0 | 0 | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | disabled | 8 | 0 | 0 | 0 | 0 | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 11 | 0 | 0 | 0 | 0 | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 27 | 0 | 0 | 0 | 0 | 0 |
| `tr` memory.capture for the same session id from a route of another project root | disabled | 17 | 0 | 0 | 0 | 0 | 0 |
| `tp` memory.capture for the same session from a route that names a principal | disabled | 19 | 0 | 0 | 0 | 0 | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 12 | 0 | 0 | 0 | 0 | 0 |
| `da` memory.capture for a session that is deleted next | disabled | 31 | 0 | 0 | 0 | 0 | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 124 | 0 | 0 | 0 | 0 | 0 |
| `dd` memory.capture for the deleted session | disabled | 8 | 0 | 0 | 0 | 0 | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 12 | 0 | 0 | 0 | 0 | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 26 | 0 | 0 | 0 | 0 | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 15 | context/store.db-wal: 5, context/.inspect-*/store.db: 3, context/store.db: 3; first 9 ms behind the send, -6 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 18 | context/store.db-wal: 2, context/.inspect-*/store.db: 2, context/store.db: 2; first 11 ms behind the send, -7 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 15 | context/store.db-wal: 1; first 12 ms behind the send, -3 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | context/store.db-wal; row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 21 | context/store.db-wal: 1, context/.inspect-*/store.db: 1, context/store.db: 1; first 13 ms behind the send, -8 ms against the answer | context/store.db-wal; row user_memories.content | context/store.db-wal; row user_memories.content | context/store.db; row user_memories.content | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 6 | 0 | 0 | 0 | 0 | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | tool error: Error: memory is off for this project: a configuration file  | 10 | 0 | 0 | 0 | 0 | 0 |
| `wr` memory.capture.next behind the restart (no word of its own) | disabled | 4 | 0 | 0 | 0 | 0 | 0 |

Searched: at-rest: 20 files, 2288977 bytes; killed: 22 files, 2290161 bytes; restarted: 22 files, 1853337 bytes; stopped: 18 files, 1779336 bytes. Write calls of the daemon that carried a word of the cell: 15. Notes: [3861 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":false,"auto_capture":false,"auto_promote":true},"source_c

### arm `memoff`, fault `none`, cell `wf0006` (commit e35d9790b, 2026-12-30T12:07:08.996Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | disabled | 11 | 0 | 0 | 0 | 0 | 0 |
| `ta` memory.capture: an assistant's message on its session's route | disabled | 12 | 0 | 0 | 0 | 0 | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | disabled | 11 | 0 | 0 | 0 | 0 | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 9 | 0 | 0 | 0 | 0 | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 20 | 0 | 0 | 0 | 0 | 0 |
| `tr` memory.capture for the same session id from a route of another project root | disabled | 28 | 0 | 0 | 0 | 0 | 0 |
| `tp` memory.capture for the same session from a route that names a principal | disabled | 17 | 0 | 0 | 0 | 0 | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 11 | 0 | 0 | 0 | 0 | 0 |
| `da` memory.capture for a session that is deleted next | disabled | 15 | 0 | 0 | 0 | 0 | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 125 | 0 | 0 | 0 | 0 | 0 |
| `dd` memory.capture for the deleted session | disabled | 10 | 0 | 0 | 0 | 0 | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 9 | 0 | 0 | 0 | 0 | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 19 | 0 | 0 | 0 | 0 | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 14 | context/store.db-wal: 5, context/.inspect-*/store.db: 3, context/store.db: 3; first 9 ms behind the send, -5 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 15 | context/store.db-wal: 2, context/.inspect-*/store.db: 2, context/store.db: 2; first 8 ms behind the send, -7 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 16 | context/store.db-wal: 1; first 12 ms behind the send, -4 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | context/store.db-wal; row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 18 | context/store.db-wal: 1, context/.inspect-*/store.db: 1, context/store.db: 1; first 12 ms behind the send, -6 ms against the answer | context/store.db-wal; row user_memories.content | context/store.db-wal; row user_memories.content | context/store.db; row user_memories.content | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 6 | 0 | 0 | 0 | 0 | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | tool error: Error: memory is off for this project: a configuration file  | 12 | 0 | 0 | 0 | 0 | 0 |
| `wr` memory.capture.next behind the restart (no word of its own) | disabled | 5 | 0 | 0 | 0 | 0 | 0 |

Searched: at-rest: 20 files, 2288974 bytes; killed: 22 files, 2290158 bytes; restarted: 22 files, 1853333 bytes; stopped: 18 files, 1779336 bytes. Write calls of the daemon that carried a word of the cell: 15. Notes: [3880 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":false,"auto_capture":false,"auto_promote":true},"source_c

### arm `projoff`, fault `none`, cell `wf0007` (commit e35d9790b, 2026-12-30T12:07:08.992Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | disabled | 12 | 0 | 0 | 0 | 0 | 0 |
| `ta` memory.capture: an assistant's message on its session's route | disabled | 8 | 0 | 0 | 0 | 0 | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | disabled | 10 | 0 | 0 | 0 | 0 | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 11 | 0 | 0 | 0 | 0 | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 25 | 0 | 0 | 0 | 0 | 0 |
| `tr` memory.capture for the same session id from a route of another project root | accepted, 1 job | 97 | context/store.db-wal: 1, context/store.db: 1; first 90 ms behind the send, -7 ms against the answer | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text |
| `tp` memory.capture for the same session from a route that names a principal | disabled | 7 | 0 | 0 | 0 | 0 | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 20 | 0 | 0 | 0 | 0 | 0 |
| `da` memory.capture for a session that is deleted next | disabled | 48 | 0 | 0 | 0 | 0 | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 57 | 0 | 0 | 0 | 0 | 0 |
| `dd` memory.capture for the deleted session | disabled | 7 | 0 | 0 | 0 | 0 | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 5 | 0 | 0 | 0 | 0 | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 17 | 0 | 0 | 0 | 0 | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 17 | context/store.db-wal: 5, context/.inspect-*/store.db: 3, context/store.db: 3; first 10 ms behind the send, -7 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 15 | context/store.db-wal: 2, context/.inspect-*/store.db: 2, context/store.db: 2; first 9 ms behind the send, -6 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 14 | context/store.db-wal: 1; first 9 ms behind the send, -5 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | context/store.db-wal; row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 17 | context/store.db-wal: 1, context/.inspect-*/store.db: 1, context/store.db: 1; first 12 ms behind the send, -5 ms against the answer | context/store.db-wal; row user_memories.content | context/store.db-wal; row user_memories.content | context/store.db; row user_memories.content | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 8 | 0 | 0 | 0 | 0 | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | tool error: Error: memory is off for this project: a configuration file  | 10 | 0 | 0 | 0 | 0 | 0 |
| `wr` memory.capture.next behind the restart (no word of its own) | disabled | 4 | 0 | 0 | 0 | 0 | 0 |

Searched: at-rest: 21 files, 2289000 bytes; killed: 23 files, 2290184 bytes; restarted: 23 files, 1853364 bytes; stopped: 19 files, 1779362 bytes. Write calls of the daemon that carried a word of the cell: 17. Notes: [3871 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":true,"auto_capture":true,"auto_promote":true},"source_cap

### arm `projoff`, fault `none`, cell `wf0008` (commit e35d9790b, 2026-12-30T12:07:08.992Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | disabled | 11 | 0 | 0 | 0 | 0 | 0 |
| `ta` memory.capture: an assistant's message on its session's route | disabled | 12 | 0 | 0 | 0 | 0 | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | disabled | 8 | 0 | 0 | 0 | 0 | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 9 | 0 | 0 | 0 | 0 | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 26 | 0 | 0 | 0 | 0 | 0 |
| `tr` memory.capture for the same session id from a route of another project root | accepted, 1 job | 126 | context/store.db-wal: 1, context/store.db: 1; first 117 ms behind the send, -9 ms against the answer | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text |
| `tp` memory.capture for the same session from a route that names a principal | disabled | 9 | 0 | 0 | 0 | 0 | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 8 | 0 | 0 | 0 | 0 | 0 |
| `da` memory.capture for a session that is deleted next | disabled | 19 | 0 | 0 | 0 | 0 | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 48 | 0 | 0 | 0 | 0 | 0 |
| `dd` memory.capture for the deleted session | disabled | 6 | 0 | 0 | 0 | 0 | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 6 | 0 | 0 | 0 | 0 | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 20 | 0 | 0 | 0 | 0 | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 14 | context/store.db-wal: 5, context/.inspect-*/store.db: 3, context/store.db: 3; first 8 ms behind the send, -6 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 14 | context/store.db-wal: 2, context/.inspect-*/store.db: 2, context/store.db: 2; first 9 ms behind the send, -5 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 13 | context/store.db-wal: 1; first 8 ms behind the send, -5 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | context/store.db-wal; row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 18 | context/store.db-wal: 1, context/.inspect-*/store.db: 1, context/store.db: 1; first 12 ms behind the send, -6 ms against the answer | context/store.db-wal; row user_memories.content | context/store.db-wal; row user_memories.content | context/store.db; row user_memories.content | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 7 | 0 | 0 | 0 | 0 | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | tool error: Error: memory is off for this project: a configuration file  | 9 | 0 | 0 | 0 | 0 | 0 |
| `wr` memory.capture.next behind the restart (no word of its own) | disabled | 4 | 0 | 0 | 0 | 0 | 0 |

Searched: at-rest: 21 files, 2289002 bytes; killed: 23 files, 2290186 bytes; restarted: 23 files, 1853364 bytes; stopped: 19 files, 1779362 bytes. Write calls of the daemon that carried a word of the cell: 17. Notes: [3882 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":true,"auto_capture":true,"auto_promote":true},"source_cap

### arm `unread`, fault `none`, cell `wf0009` (commit e35d9790b, 2026-12-30T12:07:08.994Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | disabled, unread | 11 | 0 | 0 | 0 | 0 | 0 |
| `ta` memory.capture: an assistant's message on its session's route | disabled, unread | 8 | 0 | 0 | 0 | 0 | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | disabled, unread | 9 | 0 | 0 | 0 | 0 | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 4 | 0 | 0 | 0 | 0 | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 8 | 0 | 0 | 0 | 0 | 0 |
| `tr` memory.capture for the same session id from a route of another project root | disabled, unread | 13 | 0 | 0 | 0 | 0 | 0 |
| `tp` memory.capture for the same session from a route that names a principal | disabled, unread | 11 | 0 | 0 | 0 | 0 | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 3 | 0 | 0 | 0 | 0 | 0 |
| `da` memory.capture for a session that is deleted next | disabled, unread | 15 | 0 | 0 | 0 | 0 | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 77 | 0 | 0 | 0 | 0 | 0 |
| `dd` memory.capture for the deleted session | accepted, no job | 13 | 0 | 0 | 0 | 0 | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 5 | 0 | 0 | 0 | 0 | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 11 | 0 | 0 | 0 | 0 | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 10 | context/store.db-wal: 5, context/.inspect-*/store.db: 3, context/store.db: 3; first 5 ms behind the send, -5 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 13 | context/store.db-wal: 2, context/.inspect-*/store.db: 2, context/store.db: 2; first 7 ms behind the send, -6 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 14 | context/store.db-wal: 1; first 10 ms behind the send, -4 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | context/store.db-wal; row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 17 | context/store.db-wal: 1, context/.inspect-*/store.db: 1, context/store.db: 1; first 11 ms behind the send, -6 ms against the answer | context/store.db-wal; row user_memories.content | context/store.db-wal; row user_memories.content | context/store.db; row user_memories.content | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 6 | 0 | 0 | 0 | 0 | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | error session_unresolved | 12 | 0 | 0 | 0 | 0 | 0 |
| `wr` memory.capture.next behind the restart (no word of its own) | disabled | 5 | 0 | 0 | 0 | 0 | 0 |

Searched: at-rest: 20 files, 2305607 bytes; killed: 22 files, 2344756 bytes; restarted: 22 files, 1893699 bytes; stopped: 18 files, 1830696 bytes. Write calls of the daemon that carried a word of the cell: 15. Notes: [5049 ms] the user's file behind the restart: "this is no JSON object"

### arm `unread`, fault `none`, cell `wf0010` (commit e35d9790b, 2026-12-30T12:07:08.995Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | disabled, unread | 11 | 0 | 0 | 0 | 0 | 0 |
| `ta` memory.capture: an assistant's message on its session's route | disabled, unread | 8 | 0 | 0 | 0 | 0 | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | disabled, unread | 10 | 0 | 0 | 0 | 0 | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 4 | 0 | 0 | 0 | 0 | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 8 | 0 | 0 | 0 | 0 | 0 |
| `tr` memory.capture for the same session id from a route of another project root | disabled, unread | 13 | 0 | 0 | 0 | 0 | 0 |
| `tp` memory.capture for the same session from a route that names a principal | disabled, unread | 9 | 0 | 0 | 0 | 0 | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 3 | 0 | 0 | 0 | 0 | 0 |
| `da` memory.capture for a session that is deleted next | disabled, unread | 13 | 0 | 0 | 0 | 0 | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 78 | 0 | 0 | 0 | 0 | 0 |
| `dd` memory.capture for the deleted session | accepted, no job | 16 | 0 | 0 | 0 | 0 | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 5 | 0 | 0 | 0 | 0 | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 10 | 0 | 0 | 0 | 0 | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 12 | context/store.db-wal: 5, context/.inspect-*/store.db: 3, context/store.db: 3; first 6 ms behind the send, -6 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 11 | context/store.db-wal: 2, context/.inspect-*/store.db: 2, context/store.db: 2; first 6 ms behind the send, -5 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 12 | context/store.db-wal: 1; first 9 ms behind the send, -3 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | context/store.db-wal; row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 16 | context/store.db-wal: 1, context/.inspect-*/store.db: 1, context/store.db: 1; first 10 ms behind the send, -6 ms against the answer | context/store.db-wal; row user_memories.content | context/store.db-wal; row user_memories.content | context/store.db; row user_memories.content | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 6 | 0 | 0 | 0 | 0 | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | error session_unresolved | 10 | 0 | 0 | 0 | 0 | 0 |
| `wr` memory.capture.next behind the restart (no word of its own) | disabled | 4 | 0 | 0 | 0 | 0 | 0 |

Searched: at-rest: 20 files, 2305609 bytes; killed: 22 files, 2344758 bytes; restarted: 22 files, 1893700 bytes; stopped: 18 files, 1830696 bytes. Write calls of the daemon that carried a word of the cell: 15. Notes: [4995 ms] the user's file behind the restart: "this is no JSON object"

### arm `slow`, fault `none`, cell `wf0017` (commit e35d9790b, 2026-12-30T12:07:09.005Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | disabled, unread | 10 | 0 | 0 | not searched | not searched | 0 |
| `ta` memory.capture: an assistant's message on its session's route | disabled, unread | 8 | 0 | 0 | not searched | not searched | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | disabled, unread | 9 | 0 | 0 | not searched | not searched | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 4 | 0 | 0 | not searched | not searched | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 9 | 0 | 0 | not searched | not searched | 0 |
| `tr` memory.capture for the same session id from a route of another project root | disabled, unread | 15 | 0 | 0 | not searched | not searched | 0 |
| `tp` memory.capture for the same session from a route that names a principal | disabled, unread | 9 | 0 | 0 | not searched | not searched | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 4 | 0 | 0 | not searched | not searched | 0 |
| `da` memory.capture for a session that is deleted next | disabled, unread | 13 | 0 | 0 | not searched | not searched | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 79 | 0 | 0 | not searched | not searched | 0 |
| `dd` memory.capture for the deleted session | accepted, no job | 15 | 0 | 0 | not searched | not searched | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 5 | 0 | 0 | not searched | not searched | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 11 | 0 | 0 | not searched | not searched | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 12 | context/store.db-wal: 5, context/store.db: 3; first 6 ms behind the send, -6 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | not searched | not searched | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 12 | context/store.db-wal: 2, context/store.db: 2; first 6 ms behind the send, -6 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | not searched | not searched | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 12 | context/store.db-wal: 1; first 9 ms behind the send, -3 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | not searched | not searched | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 17 | context/store.db-wal: 1, context/store.db: 1; first 11 ms behind the send, -6 ms against the answer | context/store.db-wal; row user_memories.content | not searched | not searched | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 8 | 0 | 0 | not searched | not searched | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | error session_unresolved | 12 | 0 | 0 | not searched | not searched | 0 |

Searched: at-rest: 19 files, 2314249 bytes; stopped: 16 files, 1863835 bytes. Write calls of the daemon that carried a word of the cell: 11. Notes: [556 ms] the user's file is now a FIFO (mkfifo exit 0) / [3548 ms] the arm slow ends at rest

### arm `slow`, fault `none`, cell `wf0018` (commit e35d9790b, 2026-12-30T12:07:09.007Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | disabled, unread | 10 | 0 | 0 | not searched | not searched | 0 |
| `ta` memory.capture: an assistant's message on its session's route | disabled, unread | 9 | 0 | 0 | not searched | not searched | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | disabled, unread | 9 | 0 | 0 | not searched | not searched | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 4 | 0 | 0 | not searched | not searched | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 9 | 0 | 0 | not searched | not searched | 0 |
| `tr` memory.capture for the same session id from a route of another project root | disabled, unread | 15 | 0 | 0 | not searched | not searched | 0 |
| `tp` memory.capture for the same session from a route that names a principal | disabled, unread | 11 | 0 | 0 | not searched | not searched | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 5 | 0 | 0 | not searched | not searched | 0 |
| `da` memory.capture for a session that is deleted next | disabled, unread | 14 | 0 | 0 | not searched | not searched | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 78 | 0 | 0 | not searched | not searched | 0 |
| `dd` memory.capture for the deleted session | accepted, no job | 16 | 0 | 0 | not searched | not searched | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 4 | 0 | 0 | not searched | not searched | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 10 | 0 | 0 | not searched | not searched | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 13 | context/store.db-wal: 5, context/store.db: 3; first 7 ms behind the send, -6 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | not searched | not searched | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 13 | context/store.db-wal: 2, context/store.db: 2; first 7 ms behind the send, -6 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | not searched | not searched | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 14 | context/store.db-wal: 1; first 10 ms behind the send, -4 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | not searched | not searched | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 17 | context/store.db-wal: 1, context/store.db: 1; first 12 ms behind the send, -5 ms against the answer | context/store.db-wal; row user_memories.content | not searched | not searched | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 6 | 0 | 0 | not searched | not searched | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | error session_unresolved | 11 | 0 | 0 | not searched | not searched | 0 |

Searched: at-rest: 19 files, 2314247 bytes; stopped: 16 files, 1863835 bytes. Write calls of the daemon that carried a word of the cell: 11. Notes: [610 ms] the user's file is now a FIFO (mkfifo exit 0) / [3609 ms] the arm slow ends at rest

### arm `flip`, fault `none`, cell `wf0011` (commit e35d9790b, 2026-12-30T12:07:08.997Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | accepted, 1 job | 93 | context/store.db-wal: 2, context/store.db: 1; first 85 ms behind the send, -8 ms against the answer | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | 0 |
| `ta` memory.capture: an assistant's message on its session's route | accepted, 1 job | 21 | context/store.db-wal: 1, context/store.db: 1; first 14 ms behind the send, -7 ms against the answer | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | 0 |
| `tf` memory.capture: a user's message typed behind the no | disabled | 5 | 0 | 0 | 0 | 0 | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | disabled | 3 | 0 | 0 | 0 | 0 | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 3 | 0 | 0 | 0 | 0 | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 10 | 0 | 0 | 0 | 0 | 0 |
| `tr` memory.capture for the same session id from a route of another project root | disabled | 8 | 0 | 0 | 0 | 0 | 0 |
| `tp` memory.capture for the same session from a route that names a principal | disabled | 4 | 0 | 0 | 0 | 0 | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 3 | 0 | 0 | 0 | 0 | 0 |
| `da` memory.capture for a session that is deleted next | disabled | 7 | 0 | 0 | 0 | 0 | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 31 | 0 | 0 | 0 | 0 | 0 |
| `dd` memory.capture for the deleted session | disabled | 5 | 0 | 0 | 0 | 0 | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 4 | 0 | 0 | 0 | 0 | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 15 | 0 | 0 | 0 | 0 | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 13 | context/store.db-wal: 5, context/.inspect-*/store.db: 3, context/store.db: 3; first 6 ms behind the send, -7 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 13 | context/store.db-wal: 2, context/.inspect-*/store.db: 2, context/store.db: 2; first 7 ms behind the send, -6 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 12 | context/store.db-wal: 1; first 7 ms behind the send, -5 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | context/store.db-wal; row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 18 | context/store.db-wal: 1, context/.inspect-*/store.db: 1, context/store.db: 1; first 12 ms behind the send, -6 ms against the answer | context/store.db-wal; row user_memories.content | context/store.db-wal; row user_memories.content | context/store.db; row user_memories.content | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 6 | 0 | 0 | 0 | 0 | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | error session_unresolved | 11 | 0 | 0 | 0 | 0 | 0 |
| `wr` memory.capture.next behind the restart (no word of its own) | disabled | 5 | 0 | 0 | 0 | 0 | 0 |
| `dv` memory.capture.drop as a count (no word of its own) | waiting | 5 | 0 | 0 | 0 | 0 | 0 |
| `dp` memory.capture.drop as the drop (no word of its own) | dropped | 17 | 0 | 0 | 0 | 0 | 0 |

Searched: before-flip: 20 files, 1996336 bytes; at-rest: 20 files, 2288970 bytes; killed: 22 files, 2290154 bytes; restarted: 22 files, 1861528 bytes; behind-drop: 22 files, 1861528 bytes; stopped: 18 files, 1787527 bytes. Write calls of the daemon that carried a word of the cell: 18. Notes: [1847 ms] the user's file now turns memory.auto_capture off / [5093 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":true,"auto_capture":false,"auto_promote":true},"source_ca

### arm `flip`, fault `none`, cell `wf0012` (commit e35d9790b, 2026-12-30T12:07:08.995Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | accepted, 1 job | 101 | context/store.db-wal: 2, context/store.db: 1; first 93 ms behind the send, -8 ms against the answer | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | 0 |
| `ta` memory.capture: an assistant's message on its session's route | accepted, 1 job | 26 | context/store.db-wal: 1, context/store.db: 1; first 17 ms behind the send, -9 ms against the answer | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | 0 |
| `tf` memory.capture: a user's message typed behind the no | disabled | 5 | 0 | 0 | 0 | 0 | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | disabled | 3 | 0 | 0 | 0 | 0 | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 3 | 0 | 0 | 0 | 0 | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 9 | 0 | 0 | 0 | 0 | 0 |
| `tr` memory.capture for the same session id from a route of another project root | disabled | 9 | 0 | 0 | 0 | 0 | 0 |
| `tp` memory.capture for the same session from a route that names a principal | disabled | 4 | 0 | 0 | 0 | 0 | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 3 | 0 | 0 | 0 | 0 | 0 |
| `da` memory.capture for a session that is deleted next | disabled | 8 | 0 | 0 | 0 | 0 | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 34 | 0 | 0 | 0 | 0 | 0 |
| `dd` memory.capture for the deleted session | disabled | 5 | 0 | 0 | 0 | 0 | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 5 | 0 | 0 | 0 | 0 | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 16 | 0 | 0 | 0 | 0 | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 11 | context/store.db-wal: 5, context/.inspect-*/store.db: 3, context/store.db: 3; first 5 ms behind the send, -6 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 13 | context/store.db-wal: 2, context/.inspect-*/store.db: 2, context/store.db: 2; first 8 ms behind the send, -5 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 12 | context/store.db-wal: 1; first 7 ms behind the send, -5 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | context/store.db-wal; row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 18 | context/store.db-wal: 1, context/.inspect-*/store.db: 1, context/store.db: 1; first 12 ms behind the send, -6 ms against the answer | context/store.db-wal; row user_memories.content | context/store.db-wal; row user_memories.content | context/store.db; row user_memories.content | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 6 | 0 | 0 | 0 | 0 | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | error session_unresolved | 10 | 0 | 0 | 0 | 0 | 0 |
| `wr` memory.capture.next behind the restart (no word of its own) | disabled | 4 | 0 | 0 | 0 | 0 | 0 |
| `dv` memory.capture.drop as a count (no word of its own) | waiting | 5 | 0 | 0 | 0 | 0 | 0 |
| `dp` memory.capture.drop as the drop (no word of its own) | dropped | 17 | 0 | 0 | 0 | 0 | 0 |

Searched: before-flip: 20 files, 1996345 bytes; at-rest: 20 files, 2288979 bytes; killed: 22 files, 2290163 bytes; restarted: 22 files, 1861528 bytes; behind-drop: 22 files, 1861528 bytes; stopped: 18 files, 1787527 bytes. Write calls of the daemon that carried a word of the cell: 18. Notes: [1863 ms] the user's file now turns memory.auto_capture off / [5117 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":true,"auto_capture":false,"auto_promote":true},"source_ca

### arm `flipmem`, fault `none`, cell `wf0013` (commit e35d9790b, 2026-12-30T12:07:08.995Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | accepted, 1 job | 91 | context/store.db-wal: 2, context/store.db: 1; first 81 ms behind the send, -10 ms against the answer | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | 0 |
| `ta` memory.capture: an assistant's message on its session's route | accepted, 1 job | 19 | context/store.db-wal: 1, context/store.db: 1; first 12 ms behind the send, -7 ms against the answer | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | 0 |
| `tf` memory.capture: a user's message typed behind the no | disabled | 5 | 0 | 0 | 0 | 0 | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | disabled | 4 | 0 | 0 | 0 | 0 | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 4 | 0 | 0 | 0 | 0 | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 10 | 0 | 0 | 0 | 0 | 0 |
| `tr` memory.capture for the same session id from a route of another project root | disabled | 8 | 0 | 0 | 0 | 0 | 0 |
| `tp` memory.capture for the same session from a route that names a principal | disabled | 3 | 0 | 0 | 0 | 0 | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 4 | 0 | 0 | 0 | 0 | 0 |
| `da` memory.capture for a session that is deleted next | disabled | 7 | 0 | 0 | 0 | 0 | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 33 | 0 | 0 | 0 | 0 | 0 |
| `dd` memory.capture for the deleted session | disabled | 4 | 0 | 0 | 0 | 0 | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 4 | 0 | 0 | 0 | 0 | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 14 | 0 | 0 | 0 | 0 | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 11 | context/store.db-wal: 5, context/.inspect-*/store.db: 3, context/store.db: 3; first 5 ms behind the send, -6 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 13 | context/store.db-wal: 2, context/.inspect-*/store.db: 2, context/store.db: 2; first 7 ms behind the send, -6 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 13 | context/store.db-wal: 1; first 6 ms behind the send, -7 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | context/store.db-wal; row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 16 | context/store.db-wal: 1, context/.inspect-*/store.db: 1, context/store.db: 1; first 11 ms behind the send, -5 ms against the answer | context/store.db-wal; row user_memories.content | context/store.db-wal; row user_memories.content | context/store.db; row user_memories.content | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 6 | 0 | 0 | 0 | 0 | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | tool error: Error: memory is off for this project: a configuration file  | 10 | 0 | 0 | 0 | 0 | 0 |
| `wr` memory.capture.next behind the restart (no word of its own) | disabled | 4 | 0 | 0 | 0 | 0 | 0 |
| `dv` memory.capture.drop as a count (no word of its own) | waiting | 5 | 0 | 0 | 0 | 0 | 0 |
| `dp` memory.capture.drop as the drop (no word of its own) | dropped | 18 | 0 | 0 | 0 | 0 | 0 |

Searched: before-flip: 20 files, 1996340 bytes; at-rest: 20 files, 2289152 bytes; killed: 22 files, 2290867 bytes; restarted: 22 files, 1862064 bytes; behind-drop: 22 files, 1862064 bytes; stopped: 18 files, 1788059 bytes. Write calls of the daemon that carried a word of the cell: 18. Notes: [1838 ms] the user's file now turns memory off / [5079 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":false,"auto_capture":false,"auto_promote":true},"source_c

### arm `flipmem`, fault `none`, cell `wf0014` (commit e35d9790b, 2026-12-30T12:07:08.996Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | accepted, 1 job | 89 | context/store.db-wal: 2, context/store.db: 1; first 81 ms behind the send, -8 ms against the answer | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | 0 |
| `ta` memory.capture: an assistant's message on its session's route | accepted, 1 job | 19 | context/store.db-wal: 1, context/store.db: 1; first 12 ms behind the send, -7 ms against the answer | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | 0 |
| `tf` memory.capture: a user's message typed behind the no | disabled | 6 | 0 | 0 | 0 | 0 | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | disabled | 3 | 0 | 0 | 0 | 0 | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 4 | 0 | 0 | 0 | 0 | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 9 | 0 | 0 | 0 | 0 | 0 |
| `tr` memory.capture for the same session id from a route of another project root | disabled | 8 | 0 | 0 | 0 | 0 | 0 |
| `tp` memory.capture for the same session from a route that names a principal | disabled | 4 | 0 | 0 | 0 | 0 | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 3 | 0 | 0 | 0 | 0 | 0 |
| `da` memory.capture for a session that is deleted next | disabled | 8 | 0 | 0 | 0 | 0 | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 32 | 0 | 0 | 0 | 0 | 0 |
| `dd` memory.capture for the deleted session | disabled | 4 | 0 | 0 | 0 | 0 | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 4 | 0 | 0 | 0 | 0 | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 16 | 0 | 0 | 0 | 0 | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 12 | context/store.db-wal: 5, context/.inspect-*/store.db: 3, context/store.db: 3; first 6 ms behind the send, -6 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 12 | context/store.db-wal: 2, context/.inspect-*/store.db: 2, context/store.db: 2; first 7 ms behind the send, -5 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 11 | context/store.db-wal: 1; first 5 ms behind the send, -6 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | context/store.db-wal; row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 16 | context/store.db-wal: 1, context/.inspect-*/store.db: 1, context/store.db: 1; first 11 ms behind the send, -5 ms against the answer | context/store.db-wal; row user_memories.content | context/store.db-wal; row user_memories.content | context/store.db; row user_memories.content | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 6 | 0 | 0 | 0 | 0 | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | tool error: Error: memory is off for this project: a configuration file  | 10 | 0 | 0 | 0 | 0 | 0 |
| `wr` memory.capture.next behind the restart (no word of its own) | disabled | 4 | 0 | 0 | 0 | 0 | 0 |
| `dv` memory.capture.drop as a count (no word of its own) | waiting | 6 | 0 | 0 | 0 | 0 | 0 |
| `dp` memory.capture.drop as the drop (no word of its own) | dropped | 18 | 0 | 0 | 0 | 0 | 0 |

Searched: before-flip: 20 files, 1996343 bytes; at-rest: 20 files, 2289155 bytes; killed: 22 files, 2290870 bytes; restarted: 22 files, 1862050 bytes; behind-drop: 22 files, 1862050 bytes; stopped: 18 files, 1788059 bytes. Write calls of the daemon that carried a word of the cell: 18. Notes: [1844 ms] the user's file now turns memory off / [5085 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":false,"auto_capture":false,"auto_promote":true},"source_c

### arm `flipwork`, fault `none`, cell `wf0015` (commit e35d9790b, 2026-12-30T12:07:09.007Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | accepted, 1 job | 112 | context/store.db-wal: 3, context/store.db: 1; first 105 ms behind the send, -7 ms against the answer | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | 0 |
| `ta` memory.capture: an assistant's message on its session's route | accepted, 1 job | 19 | context/store.db-wal: 2, context/store.db: 1; first 12 ms behind the send, -7 ms against the answer | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | work | 20 | 0 | 0 | 0 | 0 | 0 |
| `ws` memory.capture.submit: the work's hand-back under its lease (a memory that quotes the typed sentence) | disabled | 5 | 0 | 0 | 0 | 0 | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 4 | 0 | 0 | 0 | 0 | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 9 | 0 | 0 | 0 | 0 | 0 |
| `tr` memory.capture for the same session id from a route of another project root | disabled | 9 | 0 | 0 | 0 | 0 | 0 |
| `tp` memory.capture for the same session from a route that names a principal | disabled | 4 | 0 | 0 | 0 | 0 | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 4 | 0 | 0 | 0 | 0 | 0 |
| `da` memory.capture for a session that is deleted next | disabled | 7 | 0 | 0 | 0 | 0 | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 28 | 0 | 0 | 0 | 0 | 0 |
| `dd` memory.capture for the deleted session | disabled | 4 | 0 | 0 | 0 | 0 | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 4 | 0 | 0 | 0 | 0 | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 13 | 0 | 0 | 0 | 0 | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 10 | context/store.db-wal: 5, context/.inspect-*/store.db: 3, context/store.db: 3; first 5 ms behind the send, -5 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 12 | context/store.db-wal: 2, context/.inspect-*/store.db: 2, context/store.db: 2; first 7 ms behind the send, -5 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 11 | context/store.db-wal: 1; first 7 ms behind the send, -4 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | context/store.db-wal; row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 15 | context/store.db-wal: 1, context/.inspect-*/store.db: 1, context/store.db: 1; first 10 ms behind the send, -5 ms against the answer | context/store.db-wal; row user_memories.content | context/store.db-wal; row user_memories.content | context/store.db; row user_memories.content | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 5 | 0 | 0 | 0 | 0 | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | error session_unresolved | 10 | 0 | 0 | 0 | 0 | 0 |
| `wr` memory.capture.next behind the restart (no word of its own) | disabled | 5 | 0 | 0 | 0 | 0 | 0 |
| `dv` memory.capture.drop as a count (no word of its own) | waiting | 5 | 0 | 0 | 0 | 0 | 0 |
| `dp` memory.capture.drop as the drop (no word of its own) | dropped | 18 | 0 | 0 | 0 | 0 | 0 |

Searched: behind-submit: 20 files, 2000458 bytes; at-rest: 20 files, 2288971 bytes; killed: 22 files, 2290155 bytes; restarted: 22 files, 1861530 bytes; behind-drop: 22 files, 1861530 bytes; stopped: 18 files, 1787527 bytes. Write calls of the daemon that carried a word of the cell: 19. Notes: [1804 ms] the user's file now turns memory.auto_capture off, with the work leased and not handed back / [1805 ms] the leased work shows 2 messages to the model fixture/deterministic / [6616 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":true,"auto_capture":false,"auto_promote":true},"source_ca

### arm `flipwork`, fault `none`, cell `wf0016` (commit e35d9790b, 2026-12-30T12:07:09.006Z)

| door | answer | ms to answer | write calls with the word (file: calls; first one against the send, against the answer) | at rest | killed | restarted | stopped |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `tc` memory.capture: a user's message on its session's route | accepted, 1 job | 82 | context/store.db-wal: 3, context/store.db: 1; first 75 ms behind the send, -7 ms against the answer | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | 0 |
| `ta` memory.capture: an assistant's message on its session's route | accepted, 1 job | 18 | context/store.db-wal: 2, context/store.db: 1; first 12 ms behind the send, -6 ms against the answer | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | context/store.db; row memory_capture_jobs.text | 0 |
| `wn` memory.capture.next on the same route (no word of its own) | work | 22 | 0 | 0 | 0 | 0 | 0 |
| `ws` memory.capture.submit: the work's hand-back under its lease (a memory that quotes the typed sentence) | disabled | 5 | 0 | 0 | 0 | 0 | 0 |
| `tw` memory.capture that names another project's root than its route | error invalid_params | 4 | 0 | 0 | 0 | 0 | 0 |
| `ts` memory.capture that names another session than its route | error session_mismatch | 10 | 0 | 0 | 0 | 0 | 0 |
| `tr` memory.capture for the same session id from a route of another project root | disabled | 9 | 0 | 0 | 0 | 0 | 0 |
| `tp` memory.capture for the same session from a route that names a principal | disabled | 3 | 0 | 0 | 0 | 0 | 0 |
| `tu` memory.capture with a field the method does not know | error invalid_params | 4 | 0 | 0 | 0 | 0 | 0 |
| `da` memory.capture for a session that is deleted next | disabled | 7 | 0 | 0 | 0 | 0 | 0 |
| `dx` session.delete of that session (no word of its own) | ok | 32 | 0 | 0 | 0 | 0 | 0 |
| `dd` memory.capture for the deleted session | disabled | 4 | 0 | 0 | 0 | 0 | 0 |
| `tx` memory.capture.submit under a lease that was never given out | stale | 3 | 0 | 0 | 0 | 0 | 0 |
| `ap` authority.prepare begin for a project that the route does not hold (no word of its own) | PREPARING | 21 | 0 | 0 | 0 | 0 | 0 |
| `as` authority.seed of a note for a project that the route does not hold | ok | 11 | context/store.db-wal: 5, context/.inspect-*/store.db: 3, context/store.db: 3; first 6 ms behind the send, -5 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json | context/store.db; row changefeed.full_row_snapshot; row notes.content; row authority_seed_rows.snapshot_json |
| `nt` eidnara_note write (the model's tool, through the facade) | note saved | 10 | context/store.db-wal: 2, context/.inspect-*/store.db: 2, context/store.db: 2; first 5 ms behind the send, -5 ms against the answer | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db-wal; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content | context/store.db; row changefeed.full_row_snapshot; row notes.content |
| `td` todo_state.set | ok | 12 | context/store.db-wal: 1; first 6 ms behind the send, -6 ms against the answer | context/store.db-wal; row cache_state.meta (digest) | context/store.db-wal; row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) | context/store.db (digest or other form); row cache_state.meta (digest) |
| `ss` state_sync with a line of the user's profile | ok | 17 | context/store.db-wal: 1, context/.inspect-*/store.db: 1, context/store.db: 1; first 11 ms behind the send, -6 ms against the answer | context/store.db-wal; row user_memories.content | context/store.db-wal; row user_memories.content | context/store.db; row user_memories.content | context/store.db; row user_memories.content |
| `sq` eidnara_search (the model's tool): the question | error session_unresolved | 5 | 0 | 0 | 0 | 0 | 0 |
| `mq` eidnara_memory create through the facade (the host's own tool serves memory writes, not this door) | error session_unresolved | 10 | 0 | 0 | 0 | 0 | 0 |
| `wr` memory.capture.next behind the restart (no word of its own) | disabled | 4 | 0 | 0 | 0 | 0 | 0 |
| `dv` memory.capture.drop as a count (no word of its own) | waiting | 5 | 0 | 0 | 0 | 0 | 0 |
| `dp` memory.capture.drop as the drop (no word of its own) | dropped | 19 | 0 | 0 | 0 | 0 | 0 |

Searched: behind-submit: 20 files, 2000449 bytes; at-rest: 20 files, 2288962 bytes; killed: 22 files, 2290146 bytes; restarted: 22 files, 1861522 bytes; behind-drop: 22 files, 1861522 bytes; stopped: 18 files, 1787527 bytes. Write calls of the daemon that carried a word of the cell: 19. Notes: [1824 ms] the user's file now turns memory.auto_capture off, with the work leased and not handed back / [1825 ms] the leased work shows 2 messages to the model fixture/deterministic / [6648 ms] the user's file behind the restart: {"history_summarizer":{"module_model":"fixture/deterministic"},"memory":{"enabled":true,"auto_capture":false,"auto_promote":true},"source_ca
