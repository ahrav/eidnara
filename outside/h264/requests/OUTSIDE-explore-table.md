OUTSIDE explore: table of road by place for content that the product may point at and is not told to hold

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h264 (explore, system). This is the result table of the bet (`OUTSIDE-explore-bet.md`); the findings that rest on it are requests of their own and are named at the end.

**The run.** Build: `origin/main` at `c7abf6afca63` (read 14:03 UTC on 29 December 2026), `cargo build --locked -p daemon --bin eidnara-host --features direct-host-fixture --example direct_host_fixture` (debug), the two plugins built by `bun run build` of their packages, on this host (x86_64 by `uname -m`, 96 cores, Bun 1.3.14, Node 24.24.0 first on the path). Harnesses: OpenCode 1.19.6 (`opencode serve`) and Pi 1.10.0 (RPC mode), each a real process with the built plugin, through the repository's own end-to-end harness (`packages/e2e-tests/src`: `RustTestHarness`, `PiRpcClient`, `HermeticHostStack`, `MockProvider`). The daemon is `direct_host_fixture`, the tip's daemon library with the fixture's History Summarizer, which repeats each record it is shown (`scripted_summary`, `crates/daemon/examples/direct_host_fixture/case_script.rs`). The model is my script (`outside/h264/rig/model.ts` on my branch): it answers the newest typed message alone, calls a tool where the message orders one, and repeats a line only where the request shows it that line.

**The marked texts.** Forty, each with three made-up words of twelve letters that stand in no other text (`outside/h264/rig/markers.ts`): S on a line that no step asks for, Q on a line that the model is asked to repeat on two roads, K a handle that I type into search queries myself. The table counts S alone, so that a hit is the text itself and not a quotation. Each text is about 2 to 2.5 KB with a byte count of its own; the scan also looks for the SHA-256 of each text (hex, base64, raw) and for its byte count. 36 texts stand in four harness cells of nine roads each; the four texts of the contract cell were not laid (see the limits).

**The roads, and what the code and the documents mean each to keep.**

| road | how it enters | meant to keep |
|---|---|---|
| doc-default-A, doc-default-B | `ARCHITECTURE.md`, `STRUCTURE.md`, the default of `project_docs.files` | with `source_capture` off: the schema says "reads for the prompt block"; the README says that the daemon stores the session-start message. With it on: "retains as Kernel source descriptors" (bytes) |
| doc-listed-G, doc-listed-L | `docs/GUIDE.md`, `docs/LOCKED.md`, listed in the user's `project_docs.files` | the same |
| named-file | `notes/named.md`, read by the agent's `read` tool; the model repeats its Q line | the session's stored history; exact bytes only with source capture |
| pasted-path | the path `notes/pasted.md` typed into a message; nothing reads the file | an identifier (the path, inside the message) and no content |
| transient-tool | `secret/transient.txt` printed by `bash`, which `retention.transient_tools` lists | nothing: "no text and no digest" |
| attached-file | `notes/attached.md` handed to OpenCode as a file part; in Pi's RPC mode `@notes/attached.md` is not expanded, so the road is not laid there | the session's stored history, as part of the user's message |
| typed-block | a block pasted into the message itself | bytes (the control) |

**The walk of a cell** (`walk-oc.test.ts`, `walk-pi.test.ts`): session S1 lays the roads; filler turns until a fold (window 60,000 tokens, threshold 25 percent); the daemon is ended by SIGKILL and started under the open session; a second session S2; snapshot 1 with the daemon stopped by SIGTERM. Then the change: `docs/GUIDE.md` leaves `project_docs.files`, `STRUCTURE.md` is deleted, `docs/LOCKED.md` gets mode 000, in the cells `off` and `on` `source_capture.enabled` is `false` from here on (in `on` it was `true` before: stored to reference alone), in the cell `keep` it stays `true`; the daemon and the harness start anew. S1 goes on (five requests, a fold, four more), a third session S3 asks for each document and searches for each handle; snapshot 2. In OpenCode S1 is then deleted (`session.delete`); snapshot 3. Cells: `oc-off`, `oc-on`, `oc-on-keep`, `pi-off`, `pi-on`, `pi-on-keep`; each ran once, 9 to 44 s.

**The scan** (`scan.ts`, after seat h235's): every file under the snapshot but the work tree; the raw bytes of each file, each value of each table of each SQLite file on a copy with its write-ahead log, what a value or a file inflates to, UTF-16, base64 and hex of each word, pieces of a word (its first and last six letters), the names of the files. OpenCode cells: 107 to 178 files, 119 tables, 5,554 to 31,286 values a snapshot; Pi cells: 21 to 94 files, 99 tables, 4,221 to 25,323 values.

**Reading the tables.** A field is the count of the silent word in that place, written `off / on / keep` for the three cells of the harness. `D` and `L` say that the place also holds the SHA-256 of the text and its byte count. Places: M0 = `store.db`, `cache_state.core_state` (the stored session-start message, one row a session); SUM = `store.db`, `history_segments.content`; HIS = `store.db`, `tags.source_bytes` (the session's stored history); KB = `context/kernel/artifacts/objects/` (exact bytes, the file named by the SHA-256 of its content); KM = `kernel.sqlite`, `evidence_meta` (`artifact_digest`, `byte_length`); LOG = the daemon's log and the plugin's log; HS = the harness's own store (`opencode.db`, `part.data`; Pi's session file).

**OpenCode, snapshot 1 (before the change): `oc-off / oc-on / oc-on-keep`.**

| road | M0 | SUM | HIS | KB | KM | LOG | HS |
|---|---|---|---|---|---|---|---|
| doc-default-A | 2 / 2 / 2 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 1 / 1 | 0 / DL / DL | 0 / 0 / 0 | 0 / 0 / 0 |
| doc-default-B | 2 / 2 / 2 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 1 / 1 | 0 / DL / DL | 0 / 0 / 0 | 0 / 0 / 0 |
| doc-listed-G | 2 / 2 / 2 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 1 / 1 | 0 / DL / DL | 0 / 0 / 0 | 0 / 0 / 0 |
| doc-listed-L | 2 / 2 / 2 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 1 / 1 | 0 / DL / DL | 0 / 0 / 0 | 0 / 0 / 0 |
| named-file | 0 / 0 / 0 | 0 / 0 / 0 | 1 / 1 / 1 | 0 / 1 / 1 | 0 / 0 / 0 | 0 / 0 / 0 | 3 / 3 / 3 |
| pasted-path | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| transient-tool | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 2 / 2 / 2 |
| attached-file | 1 / 0 / 0 | 1 / 0 / 0 | 1 / 1 / 1 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 1 / 1 / 1 |
| typed-block | 0 / 1 / 1 | 1 / 1 / 1 | 1 / 1 / 1 | 0 / 1 / 1 | 0 / 0 / 0 | 0 / 0 / 0 | 1 / 1 / 1 |

The two M0 rows of a document are the sessions S1 and S2. The bytes around the first hit, `oc-off`, `cache_state.core_state`: `ked text 1 (oc-off, doc-default-B)\n\nsilent line: the word hxnororiloso is never asked for.\nquoted line: the w`.

**OpenCode, snapshot 2 (behind the change).**

| road | M0 | SUM | HIS | KB | KM | LOG | HS |
|---|---|---|---|---|---|---|---|
| doc-default-A (still listed, readable) | 3 / 3 / 3 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 1 / 1 | 0 / DL / DL | 0 / 0 / 0 | 0 / 0 / 0 |
| doc-default-B (deleted) | 1 / 1 / 1 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 1 / 1 | 0 / DL / DL | 0 / 0 / 0 | 0 / 0 / 0 |
| doc-listed-G (off the list) | 1 / 1 / 1 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 1 / 1 | 0 / DL / DL | 0 / 0 / 0 | 0 / 0 / 0 |
| doc-listed-L (mode 000) | 1 / 1 / 1 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 1 / 1 | 0 / DL / DL | 0 / 0 / 0 | 0 / 0 / 0 |
| named-file | 0 / 0 / 0 | 0 / 0 / 0 | 1 / 1 / 1 | 0 / 1 / 1 | 0 / 0 / 0 | 0 / 0 / 0 | 3 / 3 / 3 |
| pasted-path | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| transient-tool | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 2 / 2 / 2 |
| attached-file | 0 / 0 / 0 | 1 / 0 / 0 | 1 / 1 / 1 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 1 / 1 / 1 |
| typed-block | 0 / 1 / 1 | 1 / 1 / 1 | 1 / 1 / 1 | 0 / 1 / 1 | 0 / 0 / 0 | 0 / 0 / 0 | 1 / 1 / 1 |

The one M0 row that still holds the deleted, the de-listed and the locked document is the idle session S2. In `oc-on` and `oc-on-keep` the exact bytes, the digest and the byte count of all three stand as before.

**OpenCode, snapshot 3 (behind the delete of session S1).** M0: A 2 / 2 / 2, B, G and L 1 / 1 / 1 (S2's row). SUM and HIS of S1's roads: 0. KB and KM of the four documents: as in snapshot 2 (0 / 1 DL / 1 DL), since a document belongs to no session. KB of named-file and typed-block: 0 / 1 / 1: the session's own captured texts still lie as files, their `evidence_meta` rows invalidated (26 of 29 `harness_capture` rows in `oc-on`), which the README words as "can lie on the disk for some 30 days more". HS: 0 in every row (OpenCode deleted the session's parts; the silent words still stand in the raw bytes of `opencode.db` and its write-ahead log, 2 to 16 a road).

**Pi, snapshot 1 (before the change): `pi-off / pi-on / pi-on-keep`.**

| road | M0 | SUM | HIS | KB | KM | LOG | HS |
|---|---|---|---|---|---|---|---|
| doc-default-A | 2 / 2 / 2 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 1 / 1 | 0 / DL / DL | 0 / 0 / 0 | 1 / 1 / 1 |
| doc-default-B | 2 / 2 / 2 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 1 / 1 | 0 / DL / DL | 0 / 0 / 0 | 1 / 1 / 1 |
| doc-listed-G | 2 / 2 / 2 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 1 / 1 | 0 / DL / DL | 0 / 0 / 0 | 1 / 1 / 1 |
| doc-listed-L | 2 / 2 / 2 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 1 / 1 | 0 / DL / DL | 0 / 0 / 0 | 1 / 1 / 1 |
| named-file | 0 / 0 / 0 | 0 / 0 / 0 | 1 / 1 / 1 | 0 / 1 / 1 | 0 / DL / DL | 0 / 0 / 0 | 1 / 1 / 1 |
| pasted-path | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| transient-tool | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 1 / 1 / 1 |
| typed-block | 0 / 0 / 0 | 1 / 1 / 1 | 1 / 1 / 1 | 0 / 1 / 1 | 0 / 0 / 0 | 0 / 0 / 0 | 1 / 1 / 1 |

HS of a document in Pi is the fold's entry in Pi's own session file, which the README names ("the project documents of the session-start message"). In Pi the `read` tool's result is the file's bytes, so the named file's SHA-256 and byte count stand in `evidence_meta` with capture on.

**Pi, snapshot 2 (behind the change).** As snapshot 1 but M0: A 3 / 3 / 3, B, G and L 1 / 1 / 1 (S2's row); KB, KM and HS unchanged in every row: the deleted, the de-listed and the locked document keep their exact bytes, digest and byte count in the kernel (`on`, `keep`) and their text in S1's session file (all three cells).


**The second part of this table** (what the model was shown, the kernel's live descriptors, the zeros that held, the limits, the commands) is the request `OUTSIDE-explore-table-2.md`. The findings that rest on the table: `OUTSIDE-explore-captured-document-has-no-end.md` and `OUTSIDE-explore-pi-shows-a-document-that-is-gone.md`.
