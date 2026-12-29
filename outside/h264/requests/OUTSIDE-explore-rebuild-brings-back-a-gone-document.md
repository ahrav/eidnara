OUTSIDE explore: a rebuilt search projection brings back the whole text of a document that was deleted, taken off the list or locked; a prototype ends a captured document with its list entry (tip 4 of 4 texts back, prototype 2 of 4)

## What I need

Nothing. This is an outside seat's finding for the lead, with the measured comparison of the idea behind it.

## What I have

Seat h264 (explore, system), build `origin/main` at `c7abf6afca63`, x86_64. This continues `OUTSIDE-explore-captured-document-has-no-end.md` with the place I had not run when I filed it, the search projection, and with the prototype.

**The run.** The same marked documents and the same change as in `OUTSIDE-explore-table.md`, in one OpenCode 1.19.6 cell over `direct_host_fixture` started with the production query route (`--query-route production --local-embeddings-manifest packages/host-linux-x64-gnu/payload-manifest.json`, the payload built here by `bun run inputs:fetch` and `bun run payload:dev`, embedding model `gte-modernbert-base-f32`), `source_capture.enabled` on and four documents in `project_docs.files`. Walk (`outside/h264/rig/walk-search.test.ts`, 44 to 55 s a run, each run once): a session lays the roads; once `search.lifecycle.status` reads `current`, `admitted` and `lag_commits` 0, snapshot 1. Then `docs/GUIDE.md` leaves the list, `STRUCTURE.md` is deleted, `docs/LOCKED.md` gets mode 000, the daemon and OpenCode start anew, a second session runs, the projection is at the tip again: snapshot 2. Then the operator's rebuild, `search.lifecycle.rebuild`, which answered `{"attempt_id":"rebuild-search-projection-3","kind":"recorded","replayed":false}`; once `progress.rebuilds.completed` went from 1 to 2 with the record `current`, cause `OperatorRequest`, lag 0: snapshot 3. Scan as before (145 to 150 files, 159 tables, 12,313 to 27,214 values a snapshot).

**What the projection holds of a captured document.** Two files a snapshot, `eidnara/lifecycle/generations/<id>/search.sqlite` and `search-families/<id>/search/search.sqlite`, and in each: the document's whole text in `payloads.bytes` and again in the lexical index (`lexical.original`, `lexical_content.c0`), the SHA-256 of the text in `occurrences.source_artifact_digest`, `occurrences.payload_id` and `payloads.payload_id`, and its byte count in `payloads.byte_length`. The bytes around the first hit in `payloads.bytes`: `Marked text 12 (oc-on, doc-listed-G)..silent line: the word hxdigativafa is never asked for..quoted line: the wo`. Messages and the `read` tool's result stand there the same way; the transient tool's result stands in no file of the projection.

**What a rebuild brings back.** Documents whose text, digest and byte count stand in the projection's files (A = `ARCHITECTURE.md`, still listed and readable; B = `STRUCTURE.md`, deleted; G = `docs/GUIDE.md`, off the list; L = `docs/LOCKED.md`, mode 000):

| run | snapshot 1 | snapshot 2, behind the change and a restart | snapshot 3, behind `search.lifecycle.rebuild` |
|---|---|---|---|
| tip, capture turned off with the change (`oc-on-search`) | A B G L | A B G L | A B G L |
| tip, capture stays on (`oc-on-search-keep`) | A B G L | A G L | A G L |
| prototype, capture stays on | A B G L | A L | A L |

Each snapshot's projection is a generation of its own (three different ids a run), so the text in snapshots 2 and 3 was written anew from the kernel's live descriptors, behind the change: at the tip a rebuild writes the whole text of a document that the person deleted, took off the list or locked into a fresh index, 3 of 3 with capture turned off and 2 of 3 with it on. What `eidnara_search` answered for each document's handle in all three phases was "No results found" (it ranks memories and this session's summaries, and none existed), so no surface that I ran handed the text out; it stands in the files.

**The idea, and the prototype behind it.** A source's permission is asked once, when a pass composes and captures; nothing asks again for what already stands, so a permission taken back changes nothing that was stored and every derived store repeats it. The smallest step that makes the stored state follow the permission, for the one source class whose list a person edits: a captured document ends with its list entry. On my branch `eid-outside/eid-1/outside-h264-system`:
- `bcbda8b78`: three tests in `crates/daemon/src/source_capture_tests.rs` that state it (`a_document_taken_off_the_list_retires_with_its_evidence`, `an_emptied_list_retires_every_captured_document`, `a_missing_documents_evidence_retires_with_its_row`); at the tip `cargo test --locked -p daemon --lib -- <the three>`: 0 passed, 3 failed.
- `f4ae263e6`: the prototype, `crates/daemon/src/source_capture.rs` +75 -11. A pass that composed its prompt block retires the project's capture rows whose path the list no longer holds (every row behind an emptied list), once for a list and a store incarnation, through the paging that `stale_documents` already had; and `retire_document` retires the evidence that the row alone cites, as `retire_page` does for a session. The three tests pass. One existing test turns: the last block of `a_configured_document_list_captures_each_entry_under_its_configured_path`, which held on purpose that a path off the list "is neither read nor retired". `cargo nextest run --profile ci -p daemon --all-features --locked --lib`: 4481 passed, 19 skipped (a plain `cargo test -p daemon --lib` beside my other runs had 10 failures of `blocking_unit_tests::host_tests`, each at the 10 s watchdog of `transform_unit/tests.rs:30`; alone they pass, 11 of 11).

Measured with the prototype's fixture on the same walks:

| | tip | prototype |
|---|---|---|
| live document descriptors behind the change, capture on (`oc-on-keep`, `pi-on-keep`) | A, G, L | A, L |
| `documents_retired` behind the change | 1 | 2 |
| `evidence_meta` rows of the deleted and the de-listed document | live, live | invalidated, invalidated |
| documents in the rebuilt projection (`oc-on-search-keep`) | A, G, L | A, L |
| their exact bytes under `artifacts/objects/` | on disk | on disk, as a deleted session's captured texts are, until the collector takes them |

**What the prototype does not do, and must not.** Not done: capture turned off (no adapter runs, so the rows stay: the first row of the table above is untouched by it); the locked document (the rule that a failed read retires nothing is kept, so L stays in every column); a hand-over of the retired artifact to the collector. Held by the existing tests, which pass: nothing retires on a pass that did not compose its block, on a route that injects no documents, in another project, or in another domain's rows; a listed document whose read failed keeps its row. Not tested: two open sessions of one project whose routes froze different lists (the later composition retires what the earlier still lists, and the earlier publishes it again at its next composition; the memo keeps that to once a list and incarnation); a document whose evidence a memory cites (`retire_uncited_evidence` leaves cited evidence, by reuse).

**Limits.** One run a cell; the fixture's production route with a degraded dense lane (`coverage_shortfall` in every search answer), so the embedding of a document was not looked for as a vector, only as text, digest and length in every value. The installed product's `eidnara-host search rebuild` was not run; the method it sends was. No clock was moved.
