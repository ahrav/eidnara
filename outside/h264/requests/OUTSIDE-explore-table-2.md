OUTSIDE explore: table of road by place, second part (what the model was shown, the kernel's descriptors, limits)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h264 (explore, system). The first part is `OUTSIDE-explore-table.md`: the run (build `c7abf6afca63`, OpenCode 1.19.6 and Pi 1.10.0 through the repository's end-to-end harness over `direct_host_fixture`), the roads, the six cells (`oc-off`, `oc-on`, `oc-on-keep`, `pi-off`, `pi-on`, `pi-on-keep`) and the places. Each field below is `off / on / keep`.

**What the model was shown.** Conversation requests that hold the silent word, by phase (`reqcount.ts` over every request the scripted model received):

| harness, phase | requests | A | B (deleted) | G (off the list) | L (mode 000) | named-file | transient-tool |
|---|---|---|---|---|---|---|---|
| OpenCode, S1 and fold, before | 14 / 14 / 14 | 14 / 14 / 14 | 14 / 14 / 14 | 14 / 14 / 14 | 14 / 14 / 14 | 8 / 8 / 8 | 6 / 6 / 6 |
| OpenCode, S1 behind the change | 12 / 35 / 17 | 12 / 35 / 17 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| OpenCode, new session S3 | 19 / 19 / 19 | 19 / 19 / 19 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| Pi, S1 and fold, before | 18 / 18 / 18 | 18 / 18 / 18 | 18 / 18 / 18 | 18 / 18 / 18 | 18 / 18 / 18 | 8 / 8 / 8 | 6 / 6 / 6 |
| Pi, S1 behind the change | 12 / 12 / 12 | 12 / 12 / 12 | 5 / 5 / 5 | 5 / 5 / 5 | 5 / 5 / 5 | 0 / 0 / 0 | 0 / 0 / 0 |
| Pi, new session S3 | 19 / 19 / 19 | 19 / 19 / 19 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |

In Pi the five requests of S1 between the change and its next fold still show the deleted, the de-listed and the locked document, and the model, asked for each, repeated its line (`steps.json`, `c1.s1-quote STRUCTURE.md`: "The document STRUCTURE.md says: quoted line: the word hxkefurerapi is what the model repeats."); behind the fold it answered "I am shown no quoted line of STRUCTURE.md." In OpenCode the first request behind the restart no longer showed them. The transient tool's result stands in the requests of its own turn until the fold, which is the harness's transcript and what the README says; behind a fold no request held it.

**The kernel's live source descriptors of the documents** (the fixture's control `liveSourceDescriptors`, in `facts.json`):

| cell | before the change | behind it | behind the delete of S1 |
|---|---|---|---|
| `oc-on` (capture turned off) | A, B, G, L of 33 rows | A, B, G, L of 33 | A, B, G, L of 7 |
| `oc-on-keep` (capture stays on) | A, B, G, L of 33 | A, G, L of 96; `documents_retired` 1, `documents_unreadable` 5 | A, G, L of 38 |
| `pi-on` (capture turned off) | A, B, G, L of 39 | A, B, G, L of 39 | no delete in Pi |
| `pi-on-keep` (capture stays on) | A, B, G, L of 39 | A, G, L of 94; `documents_retired` 1, `documents_unreadable` 2 | no delete in Pi |

The retired descriptor of B leaves its `evidence_meta` row live (`canonical`, `retain_until` NULL, 2,421 bytes) and its file under `artifacts/objects/25/`, in snapshot 2 and in snapshot 3.

**Zeros that held.** The transient tool's result (S, Q, pieces, digest): in no place of Eidnara's in any of the six cells, as seat h235 found on the installed build. The pasted path: none of the file's content anywhere; the path itself in one row of `tags.source_bytes` and one summary. No word of any road in the daemon's log, the plugin's log, the configuration or the cache directory. No silent word of a document in a summary, in `tags` or in OpenCode's own store.

**What the search answered** (session S3, `eidnara_search` with each handle as the query, seven calls a cell): every answer was the notice "Memory: the daemon's ranking is off for this session (disabled)" and held the handle alone; the fixture has no ranking route, so this says nothing of the production route.

**Limits.** One run a cell, no repetition; the counts are of made-up texts of about 2 KB and say nothing of large files. The daemon is the fixture build of the tip's library with a summarizer that repeats its input, so a summary here holds whatever the History Summarizer is shown, and what a real model would keep is not measured. Not laid when this part was filed: the four texts of the contract cell (`host_records` candidates of a Find through the gateway); by reading alone, `capabilities` in `crates/portable-gateway/src/lib.rs` names `durable` for `memory` and `transient` for `host_records`, and `Retention::Reference` is named by no build, so the contract's word `reference` has no road at the tip. Not run when this part was filed: the search projection with its embedding model and a rebuild of it (the fixture ran with no ranking route), memory capture (`memory.auto_capture` was off, so no capture queue row exists), the memory reviewer and the attestation verifier (the two readers of a `repository_documents` descriptor), a session delete in Pi, Pi's `@file` in its terminal, a real model, the installed product. "Two days of sessions" were three sessions of 19 to 35 requests each within a minute; no clock was moved, so nothing here shows an expiry (the 30 days of a captured message, the 14 days of an unreferenced artifact's grace in `crates/kernel/src/cas/gc.rs`). What I add behind this part stands in the result note and in requests of its own.

**To run it again.** From `packages/e2e-tests` of my branch `eid-outside/eid-1/outside-h264-system`, with Node 24 first on the path: `H264_OUT=<dir> H264_CELL=oc-on [H264_VARIANT=keep] EIDNARA_E2E_MODE=rust EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=<target>/debug/examples/direct_host_fixture bun test ../../outside/h264/rig/walk-oc.test.ts --timeout 900000` (and `walk-pi.test.ts` with `pi-off`, `pi-on`), then `bun scan.ts <cell> <dir>/<cell>/snap1 snap1 > scan-snap1.json`, `bun report.ts <cell>...`, `bun compact.ts oc`, `bun reqcount.ts <cell>...` in `outside/h264/rig`. The records of the six cells (steps, facts, scans, tables) stand under `outside/h264/records/` on the branch and whole, with every request and every snapshot, under `~/research/outside/h264/` on this host.
