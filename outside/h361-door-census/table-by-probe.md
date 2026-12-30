| probe | door | where it binds | another root, no name (8) | another person, same root (9, session of alice) | no name, same root (10, session of alice) | a named person at a no-name session (9) |
| --- | --- | --- | --- | --- | --- | --- |
| `status` | data root | `handle_status_value` crates/daemon/src/lib.rs:10722, no route asked | as its own route | as its own route | as its own route | as its own route |
| `status+session` | lineage | `bound_session` in the dispatch, crates/daemon/src/lib.rs:16891 | refused | refused | as its own route | as its own route |
| `health+session` | lineage | the same arm | refused | refused | as its own route | as its own route |
| `diagnostics+session` | lineage | the same arm | refused | refused | as its own route | as its own route |
| `authority.status` | body | crates/daemon/src/lib.rs:10001, takes no route | as its own route | as its own route | as its own route | as its own route |
| `authority.prepare` | body | crates/daemon/src/lib.rs:10022, the route only to bind its root at `MODULE` | as its own route, writes | as its own route, writes | as its own route, writes | as its own route, writes |
| `authority.seed` | body | crates/daemon/src/lib.rs:10119, takes no route | as its own route, writes | as its own route, writes | as its own route, writes | as its own route, writes |
| `authority.drain.begin` | body | crates/daemon/src/lib.rs:10172, takes no route (eleven names) | as its own route | as its own route | as its own route | as its own route |
| `guidance.get` | lineage | `ask_lineage` crates/daemon/src/lib.rs:10471 | refused | refused | as its own route, writes | as its own route, writes |
| `manifest.get` | lineage | `ask_lineage` crates/daemon/src/lib.rs:10412 | refused | refused | as its own route, writes | as its own route, writes |
| `memory.capture.next` | reader | `closed_binding` crates/daemon/src/memory_capture.rs:3004, from memory_capture/native.rs:576 | as its own route | as its own route | as its own route | as its own route |
| `memory.capture.submit` | reader | the same, from native.rs:861 | as its own route | as its own route | as its own route | as its own route |
| `memory.capture` | reader | the same, from memory_capture.rs:2676 | as its own route | as its own route | as its own route | as its own route |
| `memory.review.classify.next` | reader | `closed_binding`, from memory_reviewer/classifier_wire.rs:18 | as its own route | as its own route | as its own route | as its own route |
| `memory.review.classify.submit` | reader | the same | as its own route | as its own route | as its own route | as its own route |
| `memory.capture.status` | reader | `closed_binding`, from memory_capture.rs:2817 | as its own route | as its own route | as its own route | as its own route |
| `memory.capture.drop` | reader | `closed_binding`, from memory_capture.rs:2846; with `all` every project of the same person or of none | as its own route | as its own route | as its own route | as its own route |
| `memory_classifier.run_task` | lineage | `management_binding` crates/daemon/src/lib.rs:13489, `ask_lineage` crates/daemon/src/lib.rs:13503 | refused | refused | as its own route | as its own route |
| `transform` | window | `ask_lineage_of_pass` crates/daemon/src/lib.rs:10996 and 11016 | refused | refused | as its own route, writes | as its own route, writes |
| `transform(window)` | window | the same, with a window that shows the session | as its own route, holds marks, writes | refused | as its own route, holds marks, writes | as its own route, holds marks, writes |
| `transform.boundary` | binding | `management_binding` alone, crates/daemon/src/lib.rs:8342 | as its own route | as its own route | as its own route | as its own route |
| `state_sync` | lineage | `ask_lineage` crates/daemon/src/lib.rs:12500, of the route's own session | refused | refused | as its own route, writes | as its own route, writes |
| `agent_drops.append` | lineage | `ask_lineage` crates/daemon/src/lib.rs:8117 | refused | refused | as its own route, writes | as its own route, writes |
| `note.evaluate` | nothing | retired, answers `protocol_retired` | as its own route | as its own route | as its own route | as its own route |
| `note.evaluation.register` | notes authority | `resolve_note_evaluator_project` crates/daemon/src/lib.rs:5498, from crates/daemon/src/lib.rs:14717 | as its own route | as its own route | as its own route | as its own route |
| `note.evaluation.heartbeat` | notes authority | from crates/daemon/src/lib.rs:14801 | as its own route | as its own route | as its own route | as its own route |
| `note.evaluation.unregister` | notes authority | from crates/daemon/src/lib.rs:14868 | as its own route | as its own route | as its own route | as its own route |
| `note.evaluation.next` | notes authority | from crates/daemon/src/lib.rs:14906 | as its own route | as its own route | as its own route | as its own route |
| `note.evaluation.renew` | notes authority | from crates/daemon/src/lib.rs:15059 | as its own route | as its own route | as its own route | as its own route |
| `note.evaluation.complete` | notes authority | from crates/daemon/src/lib.rs:15114 | as its own route | as its own route | as its own route | as its own route |
| `note.evaluation.abandon` | notes authority | from crates/daemon/src/lib.rs:15188 | as its own route | as its own route | as its own route | as its own route |
| `transform.ack` | lineage | `resolve_facade_scope` crates/daemon/src/lib.rs:14347, from crates/daemon/src/lib.rs:15261 | refused | refused | as its own route | as its own route |
| `transform.nack` | lineage | the same | refused | refused | as its own route | as its own route |
| `todo_state.set` | lineage | `bound_session` crates/daemon/src/lib.rs:8392 | refused | refused | as its own route, writes | as its own route, writes |
| `session.flush` | lineage | `bound_session` crates/daemon/src/lib.rs:8438 | refused | refused | as its own route, writes | as its own route, writes |
| `session.recomp` | lineage | `bound_session` crates/daemon/src/lib.rs:8462 | refused | refused | as its own route, writes | as its own route, writes |
| `session.status` | lineage | `bound_session` crates/daemon/src/lib.rs:8934 | refused | refused | as its own route, holds marks | as its own route, holds marks |
| `session.delete` | lineage | `management_binding` crates/daemon/src/lib.rs:8697, `ask_lineage` crates/daemon/src/lib.rs:8716 | refused | refused | as its own route, writes | as its own route, writes |
| `session.wrapup` | lineage | `bound_session` crates/daemon/src/lib.rs:9437 | refused | refused | as its own route | as its own route |
| `echo` | nothing | the dispatch answers the request back | as its own route | as its own route | as its own route | as its own route |
| `eidnara_memory` | lineage | `resolve_facade_scope` crates/daemon/src/lib.rs:14347 (`session_proven_on_root` crates/daemon/src/lib.rs:14377), from crates/daemon/src/lib.rs:14592 | refused | refused | as its own route | as its own route |
| `eidnara_search` | lineage | the same, from crates/daemon/src/lib.rs:14636 | refused | refused | as its own route, holds marks | as its own route, holds marks |
| `eidnara_reduce` | lineage | the same, from crates/daemon/src/lib.rs:14478 | refused | refused | as its own route | as its own route |
| `eidnara_note` | lineage | the same, from crates/daemon/src/lib.rs:15325 | refused | refused | as its own route, holds marks | as its own route, holds marks |
| `eidnara_note(write)` | lineage | the same | refused | refused | as its own route, writes | as its own route, writes |
| `kernel.read` | reader | `kernel_memory_request` crates/daemon/src/kernel_routes/mod.rs:750, from read.rs:1929 | as its own route | as its own route | as its own route | as its own route |
| `kernel.chain` | reader | `kernel_memory_request`, from chain.rs:718 | as its own route | as its own route | as its own route | as its own route |
| `kernel.project.show` | reader | `kernel_request` crates/daemon/src/kernel_routes/mod.rs:735, from show.rs:21 | as its own route | as its own route | as its own route | as its own route |
| `kernel.project.export` | reader | `kernel_request`, from export.rs:224 | as its own route | as its own route | as its own route | as its own route |
| `kernel.commit` | reader | `kernel_request_behind_switch` crates/daemon/src/kernel_routes/mod.rs:768, from commit.rs:1603 | as its own route | as its own route | as its own route | as its own route |
| `kernel.eligibility.batch` | reader | `kernel_memory_request`, from eligibility.rs:311 | as its own route | as its own route | as its own route | as its own route |
| `kernel.egress.decide` | reader | `kernel_memory_request`, from egress.rs:214 | as its own route | as its own route | as its own route | as its own route |
| `kernel.artifact.ingest.begin` | reader | `kernel_request_behind_switch`, from ingest.rs:628 | as its own route | as its own route | as its own route | as its own route |
| `kernel.artifact.ingest.page` | reader | the same, from ingest.rs:736 | as its own route | as its own route | as its own route | as its own route |
| `kernel.artifact.ingest.finish` | reader | the same, from ingest.rs:846 | as its own route | as its own route | as its own route | as its own route |
| `retrieval.query` | reader | `kernel_request_behind_switch`, from query_route.rs:2415 | as its own route | as its own route | as its own route | as its own route |
| `retrieval.prepare` | reader | `kernel_request_behind_switch`, from edit_receipts.rs:970 | as its own route | as its own route | as its own route | as its own route |
| `retrieval.apply` | reader | the same, from edit_receipts.rs:1010 | as its own route | as its own route | as its own route | as its own route |
| `retrieval.confirm` | reader | the same, from edit_receipts.rs:1064 | as its own route | as its own route | as its own route | as its own route |
| `review.list` | reader | `bind_review` memory_reviewer/wire.rs:207, from wire.rs:229 | as its own route | as its own route | as its own route | as its own route |
| `review.read` | reader | the same, from wire.rs:266 | as its own route | as its own route | as its own route | as its own route |
| `review.accept` | reader | from wire.rs:366 | as its own route | as its own route | as its own route | as its own route |
| `review.use_outcome` | reader | from wire.rs:314 | as its own route | as its own route | as its own route | as its own route |
| `review.candidates` | reader | `management_binding` and `kernel_request`, contradiction_candidates/read.rs:204 | as its own route | as its own route | as its own route | as its own route |
| `search.lifecycle.status` | reader, then the data root | `bind_search_lifecycle` search_lifecycle_wire.rs:114, then the data root's one lifecycle record | as its own route | as its own route | as its own route | as its own route |
| `search.lifecycle.rebuild` | reader, then the data root | the same | as its own route | as its own route | as its own route | as its own route |
| `search.lifecycle.disable` | reader, then the data root | the same | as its own route | as its own route | as its own route | as its own route |
| `search.lifecycle.recover` | reader, then the data root | the same | as its own route | as its own route | as its own route | as its own route |
| `search.lifecycle.abandon` | reader, then the data root | the same | as its own route | as its own route | as its own route | as its own route |
