
### Pi, arm `all`, cell `pf0001` (commit e35d9790b, 2026-12-30T12:07:09.006Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | history_segments.content; history_segments.p1; history_segments.p2; kernel/artifacts/objects/*; kernel/kernel.sqlite-wal (digest or other form); kernel/kernel.sqlite:evidence_meta.artifact_digest (digest); kernel/kernel.sqlite:observations.observation_payload (digest); memory_capture_jobs.text; tags.source_bytes | stopped: -kernel/kernel.sqlite-wal (digest or other form) | Pi's session file | store.db-wal: 120, kernel/artifacts/tmp/.artifact-ec005cbf29317e7c693b10adf7aa3193061940166060da98e438044bd62035a9-1475412723209601027.tmp: 1, store.db: 7 |
| `an` the assistant's answer | history_segments.content; history_segments.p1; history_segments.p2; kernel/artifacts/objects/*; kernel/kernel.sqlite-wal (digest or other form); kernel/kernel.sqlite:evidence_meta.artifact_digest (digest); kernel/kernel.sqlite:observations.observation_payload (digest); memory_capture_jobs.text; tags.source_bytes | stopped: -kernel/kernel.sqlite-wal (digest or other form) | Pi's session file | store.db-wal: 112, kernel/artifacts/tmp/.artifact-255f3f323191b806c545556b0b6592748f536a640bb2c5524a5333cf6f46955f-1475412723209601039.tmp: 1, store.db: 7 |
| `pa` a typed line with a pasted block | history_segments.content; history_segments.p1; history_segments.p2; kernel/artifacts/objects/*; kernel/kernel.sqlite-wal (digest or other form); kernel/kernel.sqlite:evidence_meta.artifact_digest (digest); kernel/kernel.sqlite:observations.observation_payload (digest); memory_capture_jobs.text; tags.source_bytes | stopped: -kernel/kernel.sqlite-wal (digest or other form) | Pi's session file | store.db-wal: 108, kernel/artifacts/tmp/.artifact-6663918b1b081816bd6f4f1740473de74df2dac4c6fdd1d927487f9ffdb5872e-1475412723209601040.tmp: 1, store.db: 7 |
| `tl` an unlisted tool's result | history_segments.content; history_segments.p1; history_segments.p2; kernel/artifacts/objects/*; kernel/kernel.sqlite-wal (digest or other form); kernel/kernel.sqlite:evidence_meta.artifact_digest (digest); kernel/kernel.sqlite:observations.observation_payload (digest); tags.source_bytes | stopped: -kernel/kernel.sqlite-wal (digest or other form) | Pi's session file | store.db-wal: 26, kernel/artifacts/tmp/.artifact-51bdadb29d5f670805761c6e797cf9a5baad11ed9de81844b13b5dc34b74ca7d-1475412723209601050.tmp: 1, store.db: 3 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | history_segments.content; history_segments.p1; history_segments.p2; kernel/artifacts/objects/*; kernel/kernel.sqlite-wal (digest or other form); kernel/kernel.sqlite:evidence_meta.artifact_digest (digest); kernel/kernel.sqlite:observations.observation_payload (digest); tags.source_bytes | stopped: -kernel/kernel.sqlite-wal (digest or other form) | Pi's session file | store.db-wal: 22, kernel/artifacts/tmp/.artifact-654a3eb0cb63a08b49a432f62cd2c343e71fe0de4874536bf8746139af356586-1475412723209601064.tmp: 1, store.db: 3 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; kernel/artifacts/objects/*; kernel/kernel.sqlite-wal (digest or other form); kernel/kernel.sqlite:evidence_meta.artifact_digest (digest); kernel/kernel.sqlite:observations.observation_payload (digest); store.db-wal | restarted: -store.db-wal; stopped: -kernel/kernel.sqlite-wal (digest or other form), -store.db-wal | Pi's session file | store.db-wal: 72, kernel/artifacts/tmp/.artifact-959f2bdefc4b43e14d1b38c21d960a15fd9b8e8b1b994834c396e71691f09b0e-1475412723209601030.tmp: 1, store.db: 5, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | history_segments.content; history_segments.p1; history_segments.p2; kernel/artifacts/objects/*; kernel/kernel.sqlite:decisions.decision_payload; tags.source_bytes | nothing | Pi's session file | kernel/kernel.sqlite-wal: 1, kernel/kernel.sqlite: 1, store.db-wal: 6, kernel/artifacts/tmp/.artifact-74c96462feeb00adbe2fc23fad1da1d98c68b74fceec448888c9678741f60c71-1475412723209601108.tmp: 1, store.db: 4 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content | nothing | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | history_segments.content; history_segments.p1; history_segments.p2; kernel/artifacts/objects/*; tags.source_bytes | nothing | Pi's session file | store.db-wal: 6, kernel/artifacts/tmp/.artifact-74c96462feeb00adbe2fc23fad1da1d98c68b74fceec448888c9678741f60c71-1475412723209601108.tmp: 1, store.db: 4 |
| `nf` a file's path that a typed line named and the agent read | history_segments.content; history_segments.p1; history_segments.p2; kernel/artifacts/objects/*; kernel/kernel.sqlite-wal (digest or other form); kernel/kernel.sqlite:decisions.decision_payload; kernel/kernel.sqlite:evidence_meta.artifact_digest (digest); kernel/kernel.sqlite:observations.observation_payload (digest); memory_capture_jobs.text; store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -kernel/kernel.sqlite-wal (digest or other form), -store.db-wal | Pi's session file | store.db-wal: 76, kernel/artifacts/tmp/.artifact-5d14ca66ccbc6d0c6120e69287fb124ccfc45c118475c4b626d9dbbe6c276a66-1475412723209601068.tmp: 1, store.db: 7, kernel/kernel.sqlite-wal: 2, kernel/kernel.sqlite: 1 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) | cache_state.core_state; store.db-wal; user_memories.content | restarted: -store.db-wal; stopped: -store.db-wal | 0 | store.db-wal: 73, store.db: 6, .inspect-*/store.db: 1 |

Searched: doors: 56 files, 10839661 bytes; at-rest: 68 files, 12496197 bytes; killed: 70 files, 12673049 bytes; restarted: 70 files, 8465262 bytes; stopped: 66 files, 4179876 bytes. Rows of the capture queue that hold text at rest: 44 of 44. Write calls that carried a word: 255.

Notes: [9397 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1,"up":1} / [9400 ms] source capture: {"active":0,"adapter_refused":0,"admitted":30,"completed":30,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_d…

### Pi, arm `all`, cell `pf0002` (commit e35d9790b, 2026-12-30T12:07:09.010Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | history_segments.content; history_segments.p1; history_segments.p2; kernel/artifacts/objects/*; kernel/kernel.sqlite-wal (digest or other form); kernel/kernel.sqlite:evidence_meta.artifact_digest (digest); kernel/kernel.sqlite:observations.observation_payload (digest); memory_capture_jobs.text; tags.source_bytes | stopped: -kernel/kernel.sqlite-wal (digest or other form) | Pi's session file | store.db-wal: 120, kernel/artifacts/tmp/.artifact-b3f4c7d9907df0219b41d5ac31c945f0876de9f51e3874a967f00556c530feff-1545717626993377283.tmp: 1, store.db: 7 |
| `an` the assistant's answer | history_segments.content; history_segments.p1; history_segments.p2; kernel/artifacts/objects/*; kernel/kernel.sqlite-wal (digest or other form); kernel/kernel.sqlite:evidence_meta.artifact_digest (digest); kernel/kernel.sqlite:observations.observation_payload (digest); memory_capture_jobs.text; tags.source_bytes | stopped: -kernel/kernel.sqlite-wal (digest or other form) | Pi's session file | store.db-wal: 112, kernel/artifacts/tmp/.artifact-1da03ad340df3b1afe593aeb429c2368309ce1b85a3fa4666c6bf341495a9be9-1545717626993377295.tmp: 1, store.db: 7 |
| `pa` a typed line with a pasted block | history_segments.content; history_segments.p1; history_segments.p2; kernel/artifacts/objects/*; kernel/kernel.sqlite-wal (digest or other form); kernel/kernel.sqlite:evidence_meta.artifact_digest (digest); kernel/kernel.sqlite:observations.observation_payload (digest); memory_capture_jobs.text; tags.source_bytes | stopped: -kernel/kernel.sqlite-wal (digest or other form) | Pi's session file | store.db-wal: 108, kernel/artifacts/tmp/.artifact-0246a19a13da23300c6e7311bc686407954dfd8753399698cc60e18f43b80a51-1545717626993377296.tmp: 1, store.db: 7 |
| `tl` an unlisted tool's result | history_segments.content; history_segments.p1; history_segments.p2; kernel/artifacts/objects/*; kernel/kernel.sqlite-wal (digest or other form); kernel/kernel.sqlite:evidence_meta.artifact_digest (digest); kernel/kernel.sqlite:observations.observation_payload (digest); tags.source_bytes | stopped: -kernel/kernel.sqlite-wal (digest or other form) | Pi's session file | store.db-wal: 26, kernel/artifacts/tmp/.artifact-b286f39678552251ee06e650743ade51d734c6bb293a291f845d7da7bc7cb3f4-1545717626993377306.tmp: 1, store.db: 3 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | history_segments.content; history_segments.p1; history_segments.p2; kernel/artifacts/objects/*; kernel/kernel.sqlite-wal (digest or other form); kernel/kernel.sqlite:evidence_meta.artifact_digest (digest); kernel/kernel.sqlite:observations.observation_payload (digest); tags.source_bytes | stopped: -kernel/kernel.sqlite-wal (digest or other form) | Pi's session file | store.db-wal: 22, kernel/artifacts/tmp/.artifact-b845a53e2a835d33b1c233dac8574c34a06b79885ef4c7f5efb200e7317c32bc-1545717626993377320.tmp: 1, store.db: 3 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; kernel/artifacts/objects/*; kernel/kernel.sqlite-wal (digest or other form); kernel/kernel.sqlite:evidence_meta.artifact_digest (digest); kernel/kernel.sqlite:observations.observation_payload (digest); store.db-wal | restarted: -store.db-wal; stopped: -kernel/kernel.sqlite-wal (digest or other form), -store.db-wal | Pi's session file | store.db-wal: 72, kernel/artifacts/tmp/.artifact-a671dd991b53e23633a007af7f8cf49a62acc62d23d917221fcbbe92d402bf79-1545717626993377286.tmp: 1, store.db: 5, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | history_segments.content; history_segments.p1; history_segments.p2; kernel/artifacts/objects/*; kernel/kernel.sqlite:decisions.decision_payload; tags.source_bytes | nothing | Pi's session file | kernel/kernel.sqlite-wal: 1, kernel/kernel.sqlite: 1, store.db-wal: 6, kernel/artifacts/tmp/.artifact-9d3e5c6108be425f3001020e189727152d1ade5f96ce49c3529f994dd02a2056-1545717626993377365.tmp: 1, store.db: 4 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content | nothing | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | history_segments.content; history_segments.p1; history_segments.p2; kernel/artifacts/objects/*; tags.source_bytes | nothing | Pi's session file | store.db-wal: 6, kernel/artifacts/tmp/.artifact-9d3e5c6108be425f3001020e189727152d1ade5f96ce49c3529f994dd02a2056-1545717626993377365.tmp: 1, store.db: 4 |
| `nf` a file's path that a typed line named and the agent read | history_segments.content; history_segments.p1; history_segments.p2; kernel/artifacts/objects/*; kernel/kernel.sqlite-wal (digest or other form); kernel/kernel.sqlite:decisions.decision_payload; kernel/kernel.sqlite:evidence_meta.artifact_digest (digest); kernel/kernel.sqlite:observations.observation_payload (digest); memory_capture_jobs.text; store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -kernel/kernel.sqlite-wal (digest or other form), -store.db-wal | Pi's session file | store.db-wal: 76, kernel/artifacts/tmp/.artifact-68c819a0d956b10a7e433fd22f6f9a5ec871a08f1cdfcda2845fb6e836a8b611-1545717626993377324.tmp: 1, store.db: 7, kernel/kernel.sqlite-wal: 2, kernel/kernel.sqlite: 1 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) | cache_state.core_state; store.db-wal; user_memories.content | restarted: -store.db-wal; stopped: -store.db-wal | 0 | store.db-wal: 73, store.db: 6, .inspect-*/store.db: 1 |

Searched: doors: 56 files, 10839679 bytes; at-rest: 68 files, 12496212 bytes; killed: 70 files, 12673055 bytes; restarted: 70 files, 8465271 bytes; stopped: 66 files, 4175771 bytes. Rows of the capture queue that hold text at rest: 44 of 44. Write calls that carried a word: 255.

Notes: [9394 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1,"up":1} / [9397 ms] source capture: {"active":0,"adapter_refused":0,"admitted":30,"completed":30,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_d…

### Pi, arm `default`, cell `pf0003` (commit e35d9790b, 2026-12-30T12:07:09.010Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | history_segments.content; history_segments.p1; history_segments.p2; memory_capture_jobs.text; tags.source_bytes | nothing | Pi's session file | store.db-wal: 123, store.db: 7 |
| `an` the assistant's answer | history_segments.content; history_segments.p1; history_segments.p2; memory_capture_jobs.text; tags.source_bytes | nothing | Pi's session file | store.db-wal: 115, store.db: 7 |
| `pa` a typed line with a pasted block | history_segments.content; history_segments.p1; history_segments.p2; memory_capture_jobs.text; tags.source_bytes | nothing | Pi's session file | store.db-wal: 111, store.db: 7 |
| `tl` an unlisted tool's result | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 26, store.db: 3 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 22, store.db: 3 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 72, store.db: 5, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | history_segments.content; history_segments.p1; history_segments.p2; kernel/kernel.sqlite-wal; kernel/kernel.sqlite:decisions.decision_payload; tags.source_bytes | stopped: -kernel/kernel.sqlite-wal | Pi's session file | kernel/kernel.sqlite-wal: 1, store.db-wal: 6, store.db: 4, kernel/kernel.sqlite: 1 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content | nothing | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 6, store.db: 4 |
| `nf` a file's path that a typed line named and the agent read | history_segments.content; history_segments.p1; history_segments.p2; kernel/kernel.sqlite-wal; kernel/kernel.sqlite:decisions.decision_payload; memory_capture_jobs.text; store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -kernel/kernel.sqlite-wal, -store.db-wal | Pi's session file | store.db-wal: 92, store.db: 7, kernel/kernel.sqlite-wal: 2, .inspect-*/store.db: 1, kernel/kernel.sqlite: 1 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) | cache_state.core_state; store.db-wal; user_memories.content | restarted: -store.db-wal; stopped: -store.db-wal | 0 | store.db-wal: 73, store.db: 6, .inspect-*/store.db: 1 |

Searched: doors: 28 files, 6834423 bytes; at-rest: 28 files, 8149768 bytes; killed: 30 files, 8326338 bytes; restarted: 30 files, 4118636 bytes; stopped: 26 files, 3352422 bytes. Rows of the capture queue that hold text at rest: 44 of 44. Write calls that carried a word: 238.

Notes: [8769 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1,"up":1} / [8772 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…

### Pi, arm `default`, cell `pf0004` (commit e35d9790b, 2026-12-30T12:07:09.010Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | history_segments.content; history_segments.p1; history_segments.p2; memory_capture_jobs.text; tags.source_bytes | nothing | Pi's session file | store.db-wal: 127, store.db: 8 |
| `an` the assistant's answer | history_segments.content; history_segments.p1; history_segments.p2; memory_capture_jobs.text; tags.source_bytes | nothing | Pi's session file | store.db-wal: 118, store.db: 8 |
| `pa` a typed line with a pasted block | history_segments.content; history_segments.p1; history_segments.p2; memory_capture_jobs.text; tags.source_bytes | nothing | Pi's session file | store.db-wal: 114, store.db: 8 |
| `tl` an unlisted tool's result | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 26, store.db: 3 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 22, store.db: 3 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 72, store.db: 5, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | history_segments.content; history_segments.p1; history_segments.p2; kernel/kernel.sqlite-wal; kernel/kernel.sqlite:decisions.decision_payload; tags.source_bytes | stopped: -kernel/kernel.sqlite-wal | Pi's session file | kernel/kernel.sqlite-wal: 1, store.db-wal: 6, store.db: 4, kernel/kernel.sqlite: 1 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content | nothing | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 6, store.db: 4 |
| `nf` a file's path that a typed line named and the agent read | history_segments.content; history_segments.p1; history_segments.p2; kernel/kernel.sqlite-wal; kernel/kernel.sqlite:decisions.decision_payload; memory_capture_jobs.text; store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -kernel/kernel.sqlite-wal, -store.db-wal | Pi's session file | store.db-wal: 94, store.db: 8, kernel/kernel.sqlite-wal: 2, .inspect-*/store.db: 1, kernel/kernel.sqlite: 1 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) | cache_state.core_state; store.db-wal; user_memories.content | restarted: -store.db-wal; stopped: -store.db-wal | 0 | store.db-wal: 73, store.db: 6, .inspect-*/store.db: 1 |

Searched: doors: 28 files, 6831154 bytes; at-rest: 28 files, 8150599 bytes; killed: 30 files, 8327172 bytes; restarted: 30 files, 4123570 bytes; stopped: 26 files, 3357361 bytes. Rows of the capture queue that hold text at rest: 44 of 44. Write calls that carried a word: 241.

Notes: [8791 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1,"up":1} / [8794 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…

### Pi, arm `capoff`, cell `pf0005` (commit e35d9790b, 2026-12-30T12:07:09.015Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 30, store.db: 3 |
| `an` the assistant's answer | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 28, store.db: 3 |
| `pa` a typed line with a pasted block | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 28, store.db: 3 |
| `tl` an unlisted tool's result | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 26, store.db: 3 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 22, store.db: 3 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 72, store.db: 4, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | history_segments.content; history_segments.p1; history_segments.p2; kernel/kernel.sqlite-wal; kernel/kernel.sqlite:decisions.decision_payload; tags.source_bytes | stopped: -kernel/kernel.sqlite-wal | Pi's session file | kernel/kernel.sqlite-wal: 1, store.db-wal: 6, store.db: 4, kernel/kernel.sqlite: 1 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content | nothing | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 6, store.db: 4 |
| `nf` a file's path that a typed line named and the agent read | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 21, store.db: 3 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) | cache_state.core_state; store.db-wal; user_memories.content | restarted: -store.db-wal; stopped: -store.db-wal | 0 | store.db-wal: 73, store.db: 5, .inspect-*/store.db: 1 |

Searched: doors: 28 files, 6339035 bytes; at-rest: 28 files, 7440555 bytes; killed: 30 files, 7617089 bytes; restarted: 30 files, 3339814 bytes; stopped: 26 files, 2944508 bytes. Rows of the capture queue that hold text at rest: 0 of 0. Write calls that carried a word: 125.

Notes: [8253 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1,"up":1} / [8256 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…

### Pi, arm `capoff`, cell `pf0006` (commit e35d9790b, 2026-12-30T12:07:09.012Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 30, store.db: 3 |
| `an` the assistant's answer | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 28, store.db: 3 |
| `pa` a typed line with a pasted block | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 28, store.db: 3 |
| `tl` an unlisted tool's result | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 26, store.db: 3 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 22, store.db: 3 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 72, store.db: 4, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | history_segments.content; history_segments.p1; history_segments.p2; kernel/kernel.sqlite-wal; kernel/kernel.sqlite:decisions.decision_payload; tags.source_bytes | stopped: -kernel/kernel.sqlite-wal | Pi's session file | kernel/kernel.sqlite-wal: 1, store.db-wal: 6, store.db: 4, kernel/kernel.sqlite: 1 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content | nothing | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 6, store.db: 4 |
| `nf` a file's path that a typed line named and the agent read | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 21, store.db: 3 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) | cache_state.core_state; store.db-wal; user_memories.content | restarted: -store.db-wal; stopped: -store.db-wal | 0 | store.db-wal: 73, store.db: 5, .inspect-*/store.db: 1 |

Searched: doors: 28 files, 6339039 bytes; at-rest: 28 files, 7436441 bytes; killed: 30 files, 7612987 bytes; restarted: 30 files, 3339831 bytes; stopped: 26 files, 2944521 bytes. Rows of the capture queue that hold text at rest: 0 of 0. Write calls that carried a word: 125.

Notes: [8176 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1,"up":1} / [8179 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…

### Pi, arm `memoff`, cell `pf0007` (commit e35d9790b, 2026-12-30T12:07:09.015Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 31, store.db: 3 |
| `an` the assistant's answer | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 29, store.db: 3 |
| `pa` a typed line with a pasted block | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 29, store.db: 3 |
| `tl` an unlisted tool's result | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 26, store.db: 3 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 23, store.db: 3 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 72, store.db: 4, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | 0 | nothing | Pi's session file | 0 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content | nothing | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | history_segments.content; history_segments.p1; history_segments.p2 | nothing | Pi's session file | store.db-wal: 3, store.db: 3 |
| `nf` a file's path that a typed line named and the agent read | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 22, store.db: 3 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) (the word reached no request of the model) | user_memories.content | nothing | 0 | store.db-wal: 1, store.db: 1 |

Searched: doors: 28 files, 6107703 bytes; at-rest: 28 files, 7106163 bytes; killed: 30 files, 7282068 bytes; restarted: 30 files, 3017381 bytes; stopped: 26 files, 2939274 bytes. Rows of the capture queue that hold text at rest: 0 of 0. Write calls that carried a word: 117.

Notes: [7932 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1} / [7935 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…

### Pi, arm `memoff`, cell `pf0008` (commit e35d9790b, 2026-12-30T12:07:09.015Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 31, store.db: 3 |
| `an` the assistant's answer | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 29, store.db: 3 |
| `pa` a typed line with a pasted block | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 29, store.db: 3 |
| `tl` an unlisted tool's result | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 26, store.db: 3 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 23, store.db: 3 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 72, store.db: 4, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | 0 | nothing | Pi's session file | 0 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content | nothing | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | history_segments.content; history_segments.p1; history_segments.p2 | nothing | Pi's session file | store.db-wal: 3, store.db: 3 |
| `nf` a file's path that a typed line named and the agent read | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 22, store.db: 3 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) (the word reached no request of the model) | user_memories.content | nothing | 0 | store.db-wal: 1, store.db: 1 |

Searched: doors: 28 files, 6111823 bytes; at-rest: 28 files, 7114407 bytes; killed: 30 files, 7290336 bytes; restarted: 30 files, 3013245 bytes; stopped: 26 files, 2939299 bytes. Rows of the capture queue that hold text at rest: 0 of 0. Write calls that carried a word: 117.

Notes: [7912 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1} / [7915 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…

### Pi, arm `projoff`, cell `pf0009` (commit e35d9790b, 2026-12-30T12:07:09.017Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 31, store.db: 3 |
| `an` the assistant's answer | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 29, store.db: 3 |
| `pa` a typed line with a pasted block | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 29, store.db: 3 |
| `tl` an unlisted tool's result | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 27, store.db: 3 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 23, store.db: 3 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 72, store.db: 4, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | 0 | nothing | Pi's session file | 0 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content | nothing | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | history_segments.content; history_segments.p1; history_segments.p2 | nothing | Pi's session file | store.db-wal: 3, store.db: 3 |
| `nf` a file's path that a typed line named and the agent read | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 22, store.db: 3 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) (the word reached no request of the model) | user_memories.content | nothing | 0 | store.db-wal: 1, store.db: 1 |

Searched: doors: 29 files, 6079023 bytes; at-rest: 29 files, 7098064 bytes; killed: 31 files, 7273966 bytes; restarted: 31 files, 3009256 bytes; stopped: 27 files, 2935303 bytes. Rows of the capture queue that hold text at rest: 0 of 0. Write calls that carried a word: 117.

Notes: [7903 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1} / [7906 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…

### Pi, arm `projoff`, cell `pf0010` (commit e35d9790b, 2026-12-30T12:07:09.013Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 31, store.db: 3 |
| `an` the assistant's answer | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 29, store.db: 3 |
| `pa` a typed line with a pasted block | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 29, store.db: 3 |
| `tl` an unlisted tool's result | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 27, store.db: 3 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 23, store.db: 3 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 72, store.db: 4, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | 0 | nothing | Pi's session file | 0 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content | nothing | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | history_segments.content; history_segments.p1; history_segments.p2 | nothing | Pi's session file | store.db-wal: 3, store.db: 3 |
| `nf` a file's path that a typed line named and the agent read | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 22, store.db: 3 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) (the word reached no request of the model) | user_memories.content | nothing | 0 | store.db-wal: 1, store.db: 1 |

Searched: doors: 29 files, 6079039 bytes; at-rest: 29 files, 7089843 bytes; killed: 31 files, 7265772 bytes; restarted: 31 files, 3009288 bytes; stopped: 27 files, 2935334 bytes. Rows of the capture queue that hold text at rest: 0 of 0. Write calls that carried a word: 117.

Notes: [7951 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1} / [7954 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…

### Pi, arm `quiet`, cell `pf0011` (commit e35d9790b, 2026-12-30T12:07:09.018Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | 0 | nothing | Pi's session file | 0 |
| `an` the assistant's answer | 0 | nothing | Pi's session file | 0 |
| `pa` a typed line with a pasted block | 0 | nothing | Pi's session file | 0 |
| `tl` an unlisted tool's result | 0 | nothing | Pi's session file | 0 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | 0 | nothing | Pi's session file | 0 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | 0 | store.db-wal: 30, store.db: 2, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | 0 | nothing | Pi's session file | 0 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | 0 | nothing | Pi's session file | 0 |
| `nf` a file's path that a typed line named and the agent read | 0 | nothing | Pi's session file | 0 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) (the word reached no request of the model) | user_memories.content | nothing | 0 | store.db-wal: 1, store.db: 1 |

Searched: doors: 28 files, 4776366 bytes; at-rest: 28 files, 6304390 bytes; killed: 30 files, 6464308 bytes; restarted: 30 files, 2274926 bytes; stopped: 26 files, 2200984 bytes. Rows of the capture queue that hold text at rest: 0 of 0. Write calls that carried a word: 39.

Notes: [7046 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1,"nf":1} / [7048 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…

### Pi, arm `quiet`, cell `pf0012` (commit e35d9790b, 2026-12-30T12:07:09.022Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | 0 | nothing | Pi's session file | 0 |
| `an` the assistant's answer | 0 | nothing | Pi's session file | 0 |
| `pa` a typed line with a pasted block | 0 | nothing | Pi's session file | 0 |
| `tl` an unlisted tool's result | 0 | nothing | Pi's session file | 0 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | 0 | nothing | Pi's session file | 0 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | 0 | store.db-wal: 30, store.db: 2, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | 0 | nothing | Pi's session file | 0 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | 0 | nothing | Pi's session file | 0 |
| `nf` a file's path that a typed line named and the agent read | 0 | nothing | Pi's session file | 0 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) (the word reached no request of the model) | user_memories.content | nothing | 0 | store.db-wal: 1, store.db: 1 |

Searched: doors: 28 files, 4776365 bytes; at-rest: 28 files, 6304387 bytes; killed: 30 files, 6464299 bytes; restarted: 30 files, 2274928 bytes; stopped: 26 files, 2200976 bytes. Rows of the capture queue that hold text at rest: 0 of 0. Write calls that carried a word: 39.

Notes: [7041 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1,"nf":1} / [7044 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…

### Pi, arm `split`, cell `pf0013` (commit e35d9790b, 2026-12-30T12:07:09.021Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 31, store.db: 3 |
| `an` the assistant's answer | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 29, store.db: 3 |
| `pa` a typed line with a pasted block | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 29, store.db: 3 |
| `tl` an unlisted tool's result | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 27, store.db: 3 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 23, store.db: 3 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 72, store.db: 3, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | 0 | nothing | Pi's session file | 0 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content | nothing | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 6, store.db: 5 |
| `nf` a file's path that a typed line named and the agent read | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 22, store.db: 3 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) (the word reached no request of the model) | user_memories.content | nothing | 0 | store.db-wal: 1, store.db: 1 |

Searched: doors: 28 files, 6111821 bytes; at-rest: 28 files, 6741577 bytes; killed: 30 files, 6917550 bytes; restarted: 30 files, 3013255 bytes; stopped: 26 files, 2939314 bytes. Rows of the capture queue that hold text at rest: 0 of 0. Write calls that carried a word: 118.

Notes: [8140 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1} / [8143 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…

### Pi, arm `split`, cell `pf0014` (commit e35d9790b, 2026-12-30T12:07:09.024Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 31, store.db: 3 |
| `an` the assistant's answer | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 29, store.db: 3 |
| `pa` a typed line with a pasted block | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 29, store.db: 3 |
| `tl` an unlisted tool's result | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 27, store.db: 3 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 23, store.db: 3 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 72, store.db: 3, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | 0 | nothing | Pi's session file | 0 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content | nothing | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 6, store.db: 5 |
| `nf` a file's path that a typed line named and the agent read | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 22, store.db: 3 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) (the word reached no request of the model) | user_memories.content | nothing | 0 | store.db-wal: 1, store.db: 1 |

Searched: doors: 28 files, 6111836 bytes; at-rest: 28 files, 6679792 bytes; killed: 30 files, 6855771 bytes; restarted: 30 files, 3017424 bytes; stopped: 26 files, 2939323 bytes. Rows of the capture queue that hold text at rest: 0 of 0. Write calls that carried a word: 118.

Notes: [8189 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1} / [8192 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…

### Pi, arm `splitquiet`, cell `pf0015` (commit e35d9790b, 2026-12-30T12:07:09.025Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | 0 | nothing | Pi's session file | 0 |
| `an` the assistant's answer | 0 | nothing | Pi's session file | 0 |
| `pa` a typed line with a pasted block | 0 | nothing | Pi's session file | 0 |
| `tl` an unlisted tool's result | 0 | nothing | Pi's session file | 0 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | 0 | nothing | Pi's session file | 0 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | 0 | store.db-wal: 30, store.db: 2, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | 0 | nothing | Pi's session file | 0 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | 0 | nothing | Pi's session file | 0 |
| `nf` a file's path that a typed line named and the agent read | 0 | nothing | Pi's session file | 0 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) (the word reached no request of the model) | user_memories.content | nothing | 0 | store.db-wal: 1, store.db: 1 |

Searched: doors: 28 files, 4777877 bytes; at-rest: 28 files, 6184819 bytes; killed: 30 files, 6344919 bytes; restarted: 30 files, 2155509 bytes; stopped: 26 files, 2081556 bytes. Rows of the capture queue that hold text at rest: 0 of 0. Write calls that carried a word: 39.

Notes: [7444 ms] fold: the request behind it holds <session-history>: false; doors of this cell's words in that request: {"ty":1,"an":1,"pa":1,"tl":1,"tt":1,"fr":1,"nf":1,"mt":1,"nt":1,"cn":1,"cw":1,"sq":1} / [7447 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…

### Pi, arm `splitquiet`, cell `pf0016` (commit e35d9790b, 2026-12-30T12:07:09.028Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | 0 | nothing | Pi's session file | 0 |
| `an` the assistant's answer | 0 | nothing | Pi's session file | 0 |
| `pa` a typed line with a pasted block | 0 | nothing | Pi's session file | 0 |
| `tl` an unlisted tool's result | 0 | nothing | Pi's session file | 0 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | 0 | nothing | Pi's session file | 0 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | 0 | store.db-wal: 30, store.db: 2, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | 0 | nothing | Pi's session file | 0 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | 0 | nothing | Pi's session file | 0 |
| `nf` a file's path that a typed line named and the agent read | 0 | nothing | Pi's session file | 0 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) (the word reached no request of the model) | user_memories.content | nothing | 0 | store.db-wal: 1, store.db: 1 |

Searched: doors: 28 files, 4777879 bytes; at-rest: 28 files, 6184819 bytes; killed: 30 files, 6344916 bytes; restarted: 30 files, 2155507 bytes; stopped: 26 files, 2081552 bytes. Rows of the capture queue that hold text at rest: 0 of 0. Write calls that carried a word: 39.

Notes: [7420 ms] fold: the request behind it holds <session-history>: false; doors of this cell's words in that request: {"ty":1,"an":1,"pa":1,"tl":1,"tt":1,"fr":1,"nf":1,"mt":1,"nt":1,"cn":1,"cw":1,"sq":1} / [7423 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…

### Pi, arm `splitoff`, cell `pf0017` (commit e35d9790b, 2026-12-30T12:07:09.026Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 20, store.db: 2, .inspect-*/store.db: 1 |
| `an` the assistant's answer | store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 18, store.db: 2, .inspect-*/store.db: 1 |
| `pa` a typed line with a pasted block | store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 18, store.db: 2, .inspect-*/store.db: 1 |
| `tl` an unlisted tool's result | store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 16, store.db: 2, .inspect-*/store.db: 1 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 12, store.db: 2, .inspect-*/store.db: 1 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | 0 | store.db-wal: 34, store.db: 2, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | 0 | nothing | Pi's session file | 0 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content | nothing | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 2, .inspect-*/store.db: 1, store.db: 1 |
| `nf` a file's path that a typed line named and the agent read | store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 11, store.db: 2, .inspect-*/store.db: 1 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) (the word reached no request of the model) | user_memories.content | nothing | 0 | store.db-wal: 1, store.db: 1 |

Searched: doors: 28 files, 6111744 bytes; at-rest: 28 files, 6273862 bytes; killed: 30 files, 6439680 bytes; restarted: 30 files, 2485880 bytes; stopped: 26 files, 2411930 bytes. Rows of the capture queue that hold text at rest: 0 of 0. Write calls that carried a word: 66.

Notes: [7895 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1,"ty":1,"an":1,"pa":1,"tl":1,"tt":1,"fr":1,"nf":1,"mt":1,"nt":1,"cn":1,"cw":1,"sq":1} / [7897 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…

### Pi, arm `splitoff`, cell `pf0018` (commit e35d9790b, 2026-12-30T12:07:09.032Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 20, store.db: 2, .inspect-*/store.db: 1 |
| `an` the assistant's answer | store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 18, store.db: 2, .inspect-*/store.db: 1 |
| `pa` a typed line with a pasted block | store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 18, store.db: 2, .inspect-*/store.db: 1 |
| `tl` an unlisted tool's result | store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 16, store.db: 2, .inspect-*/store.db: 1 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 12, store.db: 2, .inspect-*/store.db: 1 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | 0 | store.db-wal: 34, store.db: 2, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | 0 | nothing | Pi's session file | 0 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content | nothing | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 2, .inspect-*/store.db: 1, store.db: 1 |
| `nf` a file's path that a typed line named and the agent read | store.db-wal; tags.source_bytes | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 11, store.db: 2, .inspect-*/store.db: 1 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) (the word reached no request of the model) | user_memories.content | nothing | 0 | store.db-wal: 1, store.db: 1 |

Searched: doors: 28 files, 6111748 bytes; at-rest: 28 files, 6273862 bytes; killed: 30 files, 6439683 bytes; restarted: 30 files, 2485877 bytes; stopped: 26 files, 2411932 bytes. Rows of the capture queue that hold text at rest: 0 of 0. Write calls that carried a word: 66.

Notes: [7910 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1,"ty":1,"an":1,"pa":1,"tl":1,"tt":1,"fr":1,"nf":1,"mt":1,"nt":1,"cn":1,"cw":1,"sq":1} / [7913 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…

### Pi, arm `profile`, cell `pf0019` (commit e35d9790b, 2026-12-30T12:07:09.027Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | history_segments.content; history_segments.p1; history_segments.p2; memory_capture_jobs.text; tags.source_bytes | killed: -memory_capture_jobs.text; restarted: -memory_capture_jobs.text; stopped: -memory_capture_jobs.text | Pi's session file | store.db-wal: 122, store.db: 6 |
| `an` the assistant's answer | history_segments.content; history_segments.p1; history_segments.p2; memory_capture_jobs.text; tags.source_bytes | killed: -memory_capture_jobs.text; restarted: -memory_capture_jobs.text; stopped: -memory_capture_jobs.text | Pi's session file | store.db-wal: 114, store.db: 6 |
| `pa` a typed line with a pasted block | history_segments.content; history_segments.p1; history_segments.p2; memory_capture_jobs.text; tags.source_bytes | killed: -memory_capture_jobs.text; restarted: -memory_capture_jobs.text; stopped: -memory_capture_jobs.text | Pi's session file | store.db-wal: 110, store.db: 6 |
| `tl` an unlisted tool's result | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 26, store.db: 3 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 22, store.db: 3 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 74, store.db: 6, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | history_segments.content; history_segments.p1; history_segments.p2; kernel/kernel.sqlite-wal; kernel/kernel.sqlite:decisions.decision_payload; tags.source_bytes | killed: -kernel/kernel.sqlite-wal, -kernel/kernel.sqlite:decisions.decision_payload; restarted: -kernel/kernel.sqlite-wal, -kernel/kernel.sqlite:decisions.decision_payload; stopped: -kernel/kernel.sqlite-wal, -kernel/kernel.sqlite:decisions.decision_payload | Pi's session file | kernel/kernel.sqlite-wal: 1, store.db-wal: 6, store.db: 4 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content | nothing | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 6, store.db: 4 |
| `nf` a file's path that a typed line named and the agent read | history_segments.content; history_segments.p1; history_segments.p2; kernel/kernel.sqlite-wal; kernel/kernel.sqlite:decisions.decision_payload; memory_capture_jobs.text; store.db-wal; tags.source_bytes | killed: -kernel/kernel.sqlite-wal, -kernel/kernel.sqlite:decisions.decision_payload, -memory_capture_jobs.text, -store.db-wal; restarted: -kernel/kernel.sqlite-wal, -kernel/kernel.sqlite:decisions.decision_payload, -memory_capture_jobs.text, -store.db-wal; stopped: -kernel/kernel.sqlite-wal, -kernel/kernel.sqlite:decisions.decision_payload, -memory_capture_jobs.text, -store.db-wal | Pi's session file | store.db-wal: 92, store.db: 6, kernel/kernel.sqlite-wal: 2 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) | cache_state.core_state; store.db-wal; user_memories.content | restarted: -store.db-wal; stopped: -store.db-wal | 0 | store.db-wal: 75, store.db: 7, .inspect-*/store.db: 1 |

Searched: doors: 28 files, 6834429 bytes; at-rest: 28 files, 8166160 bytes; behind-delete: 30 files, 3986611 bytes; killed: 32 files, 4168978 bytes; restarted: 32 files, 3535944 bytes; stopped: 28 files, 3400192 bytes. Rows of the capture queue that hold text at rest: 44 of 44. Write calls that carried a word: 239.

Notes: [8804 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1,"up":1} / [8806 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…

### Pi, arm `profile`, cell `pf0020` (commit e35d9790b, 2026-12-30T12:07:09.032Z)

| door | Eidnara's places at rest (store.db columns, other files) | behind SIGKILL, restart, stop: what differs | the harness's own | the daemon's write calls with the word, by file |
| --- | --- | --- | --- | --- |
| `ty` a typed line | history_segments.content; history_segments.p1; history_segments.p2; memory_capture_jobs.text; tags.source_bytes | killed: -memory_capture_jobs.text; restarted: -memory_capture_jobs.text; stopped: -memory_capture_jobs.text | Pi's session file | store.db-wal: 126, store.db: 7 |
| `an` the assistant's answer | history_segments.content; history_segments.p1; history_segments.p2; memory_capture_jobs.text; tags.source_bytes | killed: -memory_capture_jobs.text; restarted: -memory_capture_jobs.text; stopped: -memory_capture_jobs.text | Pi's session file | store.db-wal: 117, store.db: 7 |
| `pa` a typed line with a pasted block | history_segments.content; history_segments.p1; history_segments.p2; memory_capture_jobs.text; tags.source_bytes | killed: -memory_capture_jobs.text; restarted: -memory_capture_jobs.text; stopped: -memory_capture_jobs.text | Pi's session file | store.db-wal: 113, store.db: 7 |
| `tl` an unlisted tool's result | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 26, store.db: 3 |
| `tt` a listed (transient) tool's result | 0 | nothing | Pi's session file | 0 |
| `fr` a file that the agent read (`read`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 22, store.db: 3 |
| `pd` a project document (`ARCHITECTURE.md`) | cache_state.core_state; store.db-wal | restarted: -store.db-wal; stopped: -store.db-wal | Pi's session file | store.db-wal: 74, store.db: 6, .inspect-*/store.db: 1 |
| `mt` the memory tool's write (`eidnara_memory` create) | history_segments.content; history_segments.p1; history_segments.p2; kernel/kernel.sqlite-wal; kernel/kernel.sqlite:decisions.decision_payload; tags.source_bytes | killed: -kernel/kernel.sqlite-wal, -kernel/kernel.sqlite:decisions.decision_payload; restarted: -kernel/kernel.sqlite-wal, -kernel/kernel.sqlite:decisions.decision_payload; stopped: -kernel/kernel.sqlite-wal, -kernel/kernel.sqlite:decisions.decision_payload | Pi's session file | kernel/kernel.sqlite-wal: 1, store.db-wal: 6, store.db: 4 |
| `nt` the note tool's write (`eidnara_note`) | changefeed.full_row_snapshot; notes.content | nothing | Pi's session file | store.db-wal: 2, store.db: 2 |
| `sq` a search's question (`eidnara_search`) | history_segments.content; history_segments.p1; history_segments.p2; tags.source_bytes | nothing | Pi's session file | store.db-wal: 6, store.db: 4 |
| `nf` a file's path that a typed line named and the agent read | history_segments.content; history_segments.p1; history_segments.p2; kernel/kernel.sqlite-wal; kernel/kernel.sqlite:decisions.decision_payload; memory_capture_jobs.text; store.db-wal; tags.source_bytes | killed: -kernel/kernel.sqlite-wal, -kernel/kernel.sqlite:decisions.decision_payload, -memory_capture_jobs.text, -store.db-wal; restarted: -kernel/kernel.sqlite-wal, -kernel/kernel.sqlite:decisions.decision_payload, -memory_capture_jobs.text, -store.db-wal; stopped: -kernel/kernel.sqlite-wal, -kernel/kernel.sqlite:decisions.decision_payload, -memory_capture_jobs.text, -store.db-wal | Pi's session file | store.db-wal: 94, store.db: 7, kernel/kernel.sqlite-wal: 2 |
| `cn` a conditional note's content (`eidnara_note` with `surface_condition`) | 0 | nothing | Pi's session file | 0 |
| `cw` that note's condition, which names a watched file | 0 | nothing | Pi's session file | 0 |
| `up` a profile line by `state_sync`, ahead of the session (no plugin sends it) | cache_state.core_state; store.db-wal; user_memories.content | restarted: -store.db-wal; stopped: -store.db-wal | 0 | store.db-wal: 75, store.db: 7, .inspect-*/store.db: 1 |

Searched: doors: 28 files, 6831139 bytes; at-rest: 28 files, 8154675 bytes; behind-delete: 30 files, 3992399 bytes; killed: 32 files, 4174739 bytes; restarted: 32 files, 3537592 bytes; stopped: 28 files, 3401840 bytes. Rows of the capture queue that hold text at rest: 44 of 44. Write calls that carried a word: 242.

Notes: [8798 ms] fold: the request behind it holds <session-history>: true; doors of this cell's words in that request: {"pd":1,"up":1} / [8801 ms] source capture: {"active":0,"adapter_refused":0,"admitted":0,"completed":0,"deadline":0,"decisions_anchored":0,"decisions_approval_refused":0,"decisions_cited":0,"decisions_des…
