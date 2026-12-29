OUTSIDE explore: table of road by place, third part (the search projection, the capture queue, the contract's candidates, the rows added behind the first two parts)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h264 (explore, system), build `origin/main` at `c7abf6afca63`, x86_64. The first two parts are `OUTSIDE-explore-table.md` and `OUTSIDE-explore-table-2.md`; they named four things as not run, and three of them are run here. The marked texts, the walk and the scan are those of the first part.

**The search projection as a place.** One OpenCode cell over the fixture's production query route with source capture on (`walk-search.test.ts`; the run and its limits stand in `OUTSIDE-explore-rebuild-brings-back-a-gone-document.md`). A field is the count of the silent word in `search.sqlite`, `payloads.bytes`, over the two database files of a snapshot (`eidnara/lifecycle/generations/<id>/` and `search-families/<id>/search/`); the same rows hold the text again in `lexical.original` and `lexical_content.c0`, its SHA-256 in `occurrences.source_artifact_digest` and its byte count in `payloads.byte_length`. Written `snapshot 1 / snapshot 2 behind the change / snapshot 3 behind search.lifecycle.rebuild`:

| road | tip, capture turned off with the change | tip, capture stays on | prototype, capture stays on |
|---|---|---|---|
| doc-default-A (still listed, readable) | 2 / 2 / 2 | 2 / 2 / 2 | 2 / 2 / 2 |
| doc-default-B (deleted) | 2 / 2 / 2 | 2 / 0 / 0 | 2 / 0 / 0 |
| doc-listed-G (off the list) | 2 / 2 / 2 | 2 / 2 / 2 | 2 / 0 / 0 |
| doc-listed-L (mode 000) | 2 / 2 / 2 | 2 / 2 / 2 | 2 / 2 / 2 |
| named-file (the `read` tool's result) | 2 / 2 / 2 | 2 / 2 / 2 | 2 / 2 / 2 |
| typed-block | 2 / 2 / 2 | 2 / 2 / 2 | 2 / 2 / 2 |
| transient-tool | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| pasted-path (the file's content) | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |

The transient tool's result stood in no place of Eidnara's in any of the nine snapshots (word, pieces, digest). The search tool handed out none of the texts: each of 18 `eidnara_search` calls a run answered "No results found".

**The capture queue.** The cells `oc-off` and `pi-off` once more with `memory.auto_capture` on (`H264_AUTOCAPTURE=1`; the fixture runs no extraction, so the queue keeps its rows): `store.db`, `memory_capture_jobs`, 23 rows in OpenCode and 38 in Pi at snapshot 1. Of the roads it held the typed block alone (its silent word once, in `memory_capture_jobs.text`) and the pasted path as a path (one row); no word of a document, of the named file's content, of the transient result, or of the file handed to OpenCode as a file part.

**The contract's candidates.** `a_finds_candidates_leave_no_byte_under_the_data_root` on my branch (`crates/daemon/tests/portable_gateway/host_records.rs`, `cargo test --locked -p daemon --all-features --test portable_gateway -- a_finds_candidates_leave_no_byte_under_the_data_root --nocapture`, 1 passed): a Bind of versions 1 and 2 over a fixture daemon names `memory` `durable` and `host_records` `transient` and no source `reference`; the four marked texts of the contract cell go through 40 Finds as candidates of `host_records` (90 times a result); then 14 files and 1,915,341 bytes under the daemon's data root and the gateway's home and user tier hold no word of a candidate, no piece of one, no SHA-256 of a candidate's text (raw or hex) and no candidate key, while the seeded memory is found there (the control). Printed line: `h264: 14 files, 1915341 bytes under the two roots; 90 candidate results in 40 Finds; hits []`.

**How long Pi shows a document that is gone** (cell `pi-off`, variant `stale`: forty short turns behind the change in place of five): the deleted, the de-listed and the locked document stood in 7 of 53 requests of the open session behind the change, the seven up to a fold that came by itself at the seventh short turn, since the session stood over its threshold. A session below its threshold was not laid.

**With these, the forty texts are laid**: 36 in the harness cells and 4 as the contract's candidates. Still not run: the memory reviewer and the attestation verifier as readers of a document's descriptor; an evidence object that a memory cites (no memory was captured, so none existed); a session delete in Pi; a real model; the installed product; an embedding looked for as a vector.

**One thing that did not hold.** In OpenCode, behind the second start of the daemon, a session did not fold in 12 to 24 fast filler turns in 5 of 7 runs with source capture on at some time (the daemon's own count went from 26,109 to 120,149 tokens in a window of 60,000, with no summarizer run in its log), and folded at the first filler in 3 of 3 runs with capture never on. Behind a wait of 75 s it folded at the second turn (1 run). I read that as the rest behind a summarizer run that the kill of the daemon cut, which lasts about a minute and which my script outran; it is no finding, and I name it so that nobody takes the long requests in `records/fold/` for one.
