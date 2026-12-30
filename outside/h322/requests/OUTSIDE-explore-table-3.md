OUTSIDE explore: the bytes that stayed, table part 3 of 3 (the control, what a kill leaves, the requests, and each place by whose word it is persistent)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h322, the final run of 425 cells on `f06f3cc99`; the run, the kills and the search are described in `OUTSIDE-explore-table-1.md`, and the statement by place in parts 1 and 2.

## 3. The control of the search: where each form is found when no tool is listed, and what the rig planted

Arm U runs the same day with an empty list, so every result is kept as the product keeps any result. A cell names the forms of the listed-in-other-arms tool `probe` that at least one search of the arm found in that place (`#` the SHA-256 of a result, `~` another encoding of a word: `newline` the two halves with the line break between them, `escaped` with `\n`, `space` with a space).

| harness | place | forms found (searches that found any / searches) |
| --- | --- | --- |
| pi | eidnara-kernel-store | l# lm (8 / 8) |
| pi | eidnara-memory-store | la le lj lk lm lp lq ls lt l~newline l~space (8 / 8) |
| pi | eidnara-artifacts | la le lj lk lm lp lq ls lt l~newline l~space (8 / 8) |
| pi | harness-store | la ld le lj lk lm lp lq ls lt l~escaped l~space (8 / 8) |
| oc | eidnara-kernel-store | l# lm (8 / 8) |
| oc | eidnara-memory-store | la le lj lk lm lp lq ls lt l~newline l~space (8 / 8) |
| oc | eidnara-artifacts | la le lj lk lm lp lq ls lt l~newline l~space (8 / 8) |
| oc | harness-store | la le lj lk lm lp lq ls lt l~escaped l~space (8 / 8) |
| oc | harness-other | la (6 / 8) |

What the rig planted, in every arm: one line in the plugin's log and one in the daemon's kept log (`xp`, the split `xs` `xt`, the JSON `xj`), and one row made and deleted again in a SQLite file in rollback mode and in one in write-ahead mode (`xm`, never in a live row).

| harness | planted line found in the plugin's log | in the daemon's log | deleted row found in the two files' bytes | deleted row found in a live cell |
| --- | --- | --- | --- | --- |
| pi | 1336 / 1341 | 1336 / 1341 | 1336 / 1341 | 0 / 1341 |
| oc | 782 / 782 | 782 / 782 | 782 / 782 | 0 / 782 |

## 4. What a kill leaves beside the stores

Files of the data root, the logs and the temporary directory that a search behind a kill listed and that the end of no day without a kill holds (the run's own names taken out). The last column counts the ends of days with a kill that still held such a file.

| harness | file | searches at a kill that listed it (of) | largest bytes of one | ends of days with a kill that still listed it (of) | days' own searches behind a kill that listed it |
| --- | --- | --- | --- | --- | --- |
| pi | `<data root>/eidnara/context/kernel/artifacts/tmp/.artifact-<hex>-<hex>.tmp` | 68 (277) | 10079 | 0 (250) | 0 |
| pi | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db` | 20 (277) | 929792 | 0 (250) | 0 |
| pi | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db-wal` | 20 (277) | 4124152 | 0 (250) | 0 |
| pi | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db-shm` | 20 (277) | 32768 | 0 (250) | 0 |
| pi | `<data root>/eidnara/run/.host-lifecycle.json.<n>.<hex>.tmp` | 0 (277) | 250 | 6 (250) | 16 |
| pi | `<data root>/eidnara/run/.connection.json.<n>.<hex>.tmp` | 0 (277) | 713 | 6 (250) | 15 |
| oc | `<data root>/eidnara/context/kernel/artifacts/tmp/.artifact-<hex>-<hex>.tmp` | 28 (146) | 10083 | 0 (141) | 0 |
| oc | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db` | 5 (146) | 868352 | 0 (141) | 0 |
| oc | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db-wal` | 5 (146) | 4095336 | 0 (141) | 0 |
| oc | `<data root>/eidnara/context/.inspect-<hex>-<n>-<hex>/store.db-shm` | 5 (146) | 32768 | 0 (141) | 0 |
| oc | `<data root>/eidnara/run/.host-lifecycle.json.<n>.<hex>.tmp` | 0 (146) | 250 | 2 (141) | 5 |
| oc | `<data root>/eidnara/run/.connection.json.<n>.<hex>.tmp` | 0 (146) | 712 | 1 (141) | 2 |

## 5. For how long a listed result goes to the model, and what Eidnara's own block and summarizer were given

The requests are those that the recording provider saw from the session's harness. `lp` is the long word of a listed result; `<session-history>` is Eidnara's block of summaries in a request.

| harness | arm | cells | requests a day (median) | first and last request that held `lp` (median) | requests that held `lp` (median) | requests that held an answer's `la` (median) | requests with `<session-history>` (median), its longest (chars, max) | requests whose `<session-history>` held a listed-only form (sum over cells) | the daemon's summarizer: requests (median); cells in which it was shown a listed-only form by the search before the edit, and by the end |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| pi | L, no kill | 5 | 43 | 1 and 34 | 18 | 25 | 43, 1981 | 0 in 5 cells | 14; before the edit 0, by the end 0, of 5 |
| pi | L, with a kill | 195 | 43 | 1 and 34 | 18 | 25 | 42, 2270 | 0 in 195 cells | 14; before the edit 0, by the end 0, of 195 |
| pi | Lw, no kill | 2 | 43 | 1 and 37 | 24 | 31 | 43, 50780 | 0 in 2 cells | 9; before the edit 0, by the end 0, of 2 |
| pi | Lw, with a kill | 18 | 43 | 1 and 37 | 24 | 31 | 43, 51023 | 0 in 18 cells | 9; before the edit 0, by the end 0, of 18 |
| pi | H, no kill | 7 | 59 | 1 and 58 | 57 | 57 | 39, 17 | 0 in 7 cells | 0; before the edit 0, by the end 0, of 7 |
| pi | H, with a kill | 37 | 59 | 1 and 58 | 57 | 57 | 37, 17 | 0 in 37 cells | 0; before the edit 0, by the end 0, of 37 |
| pi | U, no kill | 2 | 43 | 1 and 37 | 25 | 25 | 43, 1713 | 6 in 2 cells | 14; before the edit 2, by the end 2, of 2 |
| oc | L, no kill | 10 | 45 | 2 and 37 | 22 | 27 | 44, 8622 | 0 in 10 cells | 17; before the edit 0, by the end 10, of 10 |
| oc | L, with a kill | 103 | 45 | 2 and 37 | 22 | 27 | 44, 8622 | 0 in 103 cells | 17; before the edit 0, by the end 103, of 103 |
| oc | Lw, no kill | 2 | 45 | 2 and 38 | 25 | 35 | 44, 50999 | 0 in 2 cells | 10; before the edit 0, by the end 2, of 2 |
| oc | Lw, with a kill | 10 | 45 | 2 and 38 | 26 | 35 | 44, 50999 | 3 in 10 cells | 10; before the edit 0, by the end 10, of 10 |
| oc | H, no kill | 4 | 45 | 2 and 44 | 43 | 43 | 44, 6043 | 0 in 4 cells | 0; before the edit 0, by the end 0, of 4 |
| oc | H, with a kill | 28 | 45 | 2 and 44 | 43 | 43 | 44, 6043 | 0 in 28 cells | 0; before the edit 0, by the end 0, of 28 |
| oc | U, no kill | 2 | 45 | 2 and 39 | 26 | 26 | 44, 8622 | 4 in 2 cells | 18; before the edit 2, by the end 2, of 2 |

## 6. Each place: whether a listed result stands there, in which form, for how long, by which act, and by whose word it is persistent

The source's words are O3.3 ("transient-only content stays with the host and is absent from persistent prompts, outputs, logs, capture, summaries, embeddings and replay") and the module's own (`crates/daemon/src/transient.rs`: the result "goes to the model in the request that carries it, and its text and its digest go into no row, summary, source unit or failure record").

| place (in the cell; in an install) | a listed result there | form | from when, for how long | the act that put it there | the source's word | a person's word |
| --- | --- | --- | --- | --- | --- | --- |
| the provider's request bodies, as the recording provider saw them | yes, in every cell | every form, as JSON text (the split word with `\n`) | from the request behind the tool's end to the last request before a fold takes the turn out: Pi 18 of a day's 43 requests (the 1st to the 34th), OpenCode 22 of 45; with the harness folding 57 of 59 and 43 of 45 | the turn, and every later turn that still shows it | not persistent: the request that carries it | sent to the provider 18 to 57 times |
| Eidnara's own block in a request (`<session-history>`, 42 to 44 requests a day, up to 51,023 characters) | no, before the edit: 0 requests in the 421 cells with a listed tool; behind OpenCode's own summary 3 requests of one cell | every form | the requests behind the last fold | OpenCode's summary, then Eidnara's fold of it (#2361's road) | a persistent prompt: must be absent | the same |
| the harness's session store: Pi `~/.pi/agent/sessions/<dir>/<time>_<id>.jsonl`, 2 files behind the fork | yes | every form and Pi's `details`, JSON-escaped | from the tool's end; nothing in the day removes it | the tool's result itself; the fork copies it | "stays with the host" | persistent: a plain file in the home directory |
| OpenCode `~/.local/share/opencode/opencode.db` and its `-wal`: `part.data` 40 rows, `event.data` 160 rows | yes | every form | the same | the result, the fork's copy, and OpenCode's rows of events | the host's | persistent |
| OpenCode's own log `opencode/log/opencode.log` | no (the title's `la`, an answer's word) | | | | the host's | |
| kernel store `<data>/eidnara/context/kernel/kernel.sqlite`, `-wal` | no, before the edit (0 of 1,243 searches); behind it the SHA-256 of each kept result | digest | from the turn off the list; stays when the tool is listed again | the list's edit (h298's road) | persistent: must be absent | persistent |
| memory store `<data>/eidnara/context/store.db`, `-wal` | no, before the edit; behind it in OpenCode's summaries and tag rows | every form | as above | the list's edit; OpenCode's own summary | persistent: must be absent | persistent |
| artifact objects `.../kernel/artifacts/objects/<2>/<62>` | no, before the edit; behind it the whole 274 bytes of each kept result | every form, the line break as written | as above | the list's edit | capture: must be absent | persistent |
| files that a kill alone leaves (section 4): `artifacts/tmp/.artifact-*.tmp`, `.inspect-*/store.db*`, `run/.connection.json.<pid>.<hex>.tmp`, `run/.host-lifecycle.json.<pid>.<hex>.tmp` | no, in none of 423 kills | | to the next start (the first two); to a start 600 s later (the last two, `STALE_TEMP_AFTER`, `crates/host-runtime/src/instance.rs:23`) | the kill | not named | a copy of the whole memory store (up to 0.93 MB and a 4.1 MB log here) stands in `.inspect-*` until the daemon starts again |
| the daemon's log (every lifetime's, kept by the rig; in an install `~/.local/share/.eidnara-coordination/eidnara.log`) | no: no word of the day at all | | | | logs: absent | |
| the plugin's log (`$TMPDIR/eidnara-<uid>/<harness>/eidnara.log`; here `EIDNARA_LOG_PATH`) | no: no word of the day at all | | | | logs: absent | |
| the temporary directory: OpenCode plugin's `eidnara-capture-<6>/` (`opencode.json` with the capture agent's prompt, 11,418 bytes, and an empty `.git`) | no | | one more at each start of `opencode serve` that a signal ends (4 a day, 5 with a kill): the plugin removes them at `exit` alone (`process.once("exit", …)`, `packages/opencode-plugin/src/hooks/context/memory-capture-native.ts:72`) | the server's start | a temporary file | stays until the temporary directory is cleaned |
| the project's directory and its `.eidnara/` | no: Eidnara wrote nothing there | | | | | |
| `/tmp`, `/dev/shm`, `/run/user/<uid>`, `/var/tmp`, the login's home, outside the cells | no file of any cell (`find -newer`: 2 files of the host's own) | | | | | the transport's rings are `memfd_create` objects with no name on a file system (`crates/shm-transport/src/backend/sys.rs:28`) |
| core files and crash records | none made: SIGKILL makes none, and `ulimit -c` is 0 here | | | | | not measured: a crash by another signal on a host that keeps cores. The daemon lowers the core limit only for a model-execution child between fork and exec (`crates/host-runtime/src/model_execution/subprocess.rs:512`) |

**The repeated words**, for the record of what a person would find: the turn's answer (`la`) stands in `memory_capture_jobs.text`, `history_segments` and `tags.source_bytes` of the memory store and in artifact objects from its turn on; a later answer's quote (`lq`) likewise; the explicit memory write (`lm`) in `decisions.decision_payload` of the kernel store; the search's query (`lk`) in the tag row and the artifact of the call's arguments. The daemon's summarizer was shown them (14 to 17 requests a day) and no listed-only form.

**What one column does not show.** `history_summarizer_pending_publications.payload` is the one column the memory store deflates (`compress_bytes`, `crates/memory-store/src/lib.rs:20023`); the search inflates live cells and cannot see through deflate in a write-ahead log or a freed page. No row of that table existed at any of the 2,123 searches, and the reviewer's handoff that writes it was off.

## 7. The control at the kill itself: the unlisted tool's result in the same files at the same instants

Every cell also holds three results of an unlisted tool, made between the listed ones. In the searches at a kill before the list's edit (264 in Pi, 137 in OpenCode; arms L, Lw and H), the files that are in flight at a kill held that unlisted result (a word of it, or its SHA-256) as follows, and a listed result in none:

| file of the data root | Pi: searches that held an unlisted result (of 264) | a listed one | OpenCode: an unlisted result (of 137) | a listed one |
| --- | --- | --- | --- | --- |
| `kernel.sqlite-wal` | 176 | 0 | 102 | 0 |
| `store.db-wal` | 118 | 0 | 63 | 0 |
| `kernel.sqlite` | 58 | 0 | 36 | 0 |
| `store.db` | 92 | 0 | 47 | 0 |
| `artifacts/objects/*` | 176 | 0 | 102 | 0 |
| `artifacts/tmp/.artifact-*.tmp` | 4 | 0 | 0 | 0 |
| `.inspect-*/store.db*` | 18 | 0 | 5 | 0 |

So the search does see what the daemon was writing when it died, in the log frames, the temporary artifact files and the inspection copies, and what it saw there was the kept tool's alone.
