OUTSIDE use: table 2, the update from the release to the default branch and the way back, with the list in the person's file all along

## What I need

Nothing. This is an outside seat's table for the lead.

## What I have

Seat h441 (use, usability), for the source's statement O3.3. Host x86_64 (`uname -m`), 31 December, 13:25 to 14:09 UTC. **R** is the release `eidnara-2026.12.29` (`64398ec5b`), **T** origin/main `a90cd67be2`; one install directory, moved between the two builds by the README's update steps (lines 592 to 608) and its way back (line 646), three times in all (R to T, T to R, R to T); `sha256sum node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json` read `5c330759...` on R and `6d3da4e1...` on T each time. Person `q` in Pi 1.10.0 (RPC mode), person `r` in OpenCode 1.19.6 (`opencode serve`); each person's own file held `"retention": { "transient_tools": ["bash"] }` from before the first session and through every step. A scripted model.

The words. `b`: the listed shell prints it and the model's first answer repeats it. `f`: the listed shell prints it for a lookup and nothing repeats it. `r`: the agent writes it with `eidnara_memory` inside its answer to the lookup's result ("The lookup of the harbor account returned `r`."). A cell reads files / rows under the data root, then what else the row names.

### Part 1: from the release to the default branch

| # | Step | Pi (`q`) | OpenCode (`r`) | What a surface said of the list or of what was kept |
|---|---|---|---|---|
| 1 | Day one on R: the three results, 24 lines, `/eidnara-wrapup` (`qrx`, `rrx`; a second day `qrx2`) | `b` 1 / 5; `f` 0 / 0; `r` 3 / 6; the memory `"outcome":"applied"` | the same counts | nothing: status, doctor (`PASS 9 / WARN 0 / FAIL 0` in Pi, `PASS 11 / WARN 0 / FAIL 0` in OpenCode), daemon status, log |
| 2 | The update's six steps | | | 0 lines with "transient", "retention", "withh" or "unsupported" in the output of `npm install`, both stops, `pi install`, `doctor --force`, `setup` |
| 3 | Behind the install, before any session | `b` 1 / 5; `r` 3 / 6 | `b` 1 / 5; `r` 3 / 6 | |
| 4 | A new session on T: `eidnara_search` "harbor account lookup", `/eidnara-memory-mark list` | the search returns the memory with `r`; the list shows it | the same | the list: "not in block (written with the memory tool; a search finds it): The lookup of the harbor account returned zqqrxr." Nothing on where it came from |
| 5 | The first session opened again on T, two lines | each of the 2 requests holds `b` once | each of the 2 requests holds `b` once | nothing |
| 6 | Requests of Eidnara's own models on T behind rows 4 and 5 | `memory_capture`: 4 hold `r` | `memory_capture`: 4 hold `r` | |
| 7 | Rows behind rows 4 and 5 | `b` 5; `r` 7 | `b` 5; `r` 7 | doctor of `q` `PASS 9 / WARN 0 / FAIL 0`; 0 lines of the kind of row 2 in both sessions, both statuses, the doctor, the daemon's status and its log |
| 8 | The first session lived on for a day on T: 25 lines and a second `/eidnara-wrapup` (second run of the update, `qrx2` and `rrx`) | 26 of 26 requests of the conversation hold `b`; 26 `memory_capture` requests hold `r`; `b` still 5 rows | 26 of 26; 26; `b` still 5 rows | the wrapup: "compacted 52 messages into 11 history_segments; takes effect on your next message (1 round)" |
| 9 | The way out for the session: Pi, the session deleted in Pi and `/eidnara-forget`, `yes`; OpenCode, the session deleted in OpenCode, 45 s | `b` 0 / 0; `r` 3 files, 2 rows | `b` 0 / 0; `r` 2 files, 1 row | Pi: "Deleted: 1. <the session's file>"; the question names what stays. OpenCode: the delete answers `true` |
| 10 | The way out for the memory: "Erasing one memory", `eidnara-host workspace erase-record --workspace any --key mem_97ec... --operator walk-h441 --directory <project>` (on the second day's memory, `qrx2`, its session not deleted) | the kernel's 2 files and 1 row are gone; `r` still 1 file, 5 rows: the session's stored history, which holds the call with its arguments | not walked | `{"joined":[],"state":"done"}` and "the erase is applied; it does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites and that its session or another memory still holds, or a page that an earlier build freed" |

What the rows show for the statement. Row 3: the update removes nothing, which the README does not claim. Rows 4 to 8: on the build that keeps a listed tool's answer out of every store (table 1, row 2: 0 / 0 / 0), the earlier build's summary and memory are replayed into every request of the session that goes on and into every capture request, and no surface says a word. Row 8: the tip writes no new row with the word, and its second summary does not take the first one in (0 `history_summarizer` requests on T hold `b`). Row 9: the session's rows go with the whole session; the memory stays, as the question says of memories. Row 10: the erase takes the memory and leaves the session's history, as its own answer says; so a memory that the release took in an answer to a listed result needs both errands before its word stands in 0 rows.

### Part 2: the way back

| # | Step | Pi (`q`) | OpenCode (`r`) | What a surface said |
|---|---|---|---|---|
| 11 | A short session on T: the shell prints `zqqwbb` / `zqrwbb`, the first answer repeats it, one more line | 0 / 0; 0 requests of Eidnara's models | 0 / 0; 0 | nothing (and nothing is owed: nothing was kept) |
| 12 | The way back to R by the README's steps; for `r` the copy of `eidnara/context` from before the update put back, for `q` the store as T left it | R opened T's store | R opened the copy | 0 lines with "transient", "retention" or "withh" in the steps' output; no refusal of the store |
| 13 | The session of row 11 gone on with on R: two lines | 0 / 0; the first `memory_capture` request holds the answer as `source_1` | (run with row 14) | nothing |
| 14 | 24 more lines and `/eidnara-wrapup` on R | 1 / 4; 1 `history_summarizer` and 1 `memory_capture` request | 1 / 5; 1 and 1 | "compacted 38 messages into 8 history_segments; takes effect on your next message (1 round)" |

Row 13, word for word (`peer-release2-whole.jsonl` in `run/peer-requests.tar.xz`, the request of 13:51:57): `"messages":[{"id":"source_1","role":"assistant","text":"The tool printed this:  zqqwbb"},{"id":"source_2","role":"assistant","text":"Understood."},{"id":"source_3","role":"user","text":"Back on t...`. Row 14, the rows: `cache_state.core_state` 1, `history_segments.content` 1, `.p1` 1, `.p2` 1, and in OpenCode `tags.source_bytes` 1.

### Each sentence of the documents that these rows touch

- README lines 1971 to 1972: "mind that listing a tool removes nothing that Eidnara stored before". True, and it does not cover rows 3 to 8: the tool was listed before the first result.
- README lines 636 to 644, on what an update from an older release changes: no sentence for the list. Rows 4 to 8 are what it leaves out.
- README lines 646 to 662, on what an earlier release "does not know": eight things, none the list. Rows 13 and 14 are what it leaves out; its cure for the first of them, "begin a new session in its place", would serve here.
- README lines 631 to 633: "where the baselines differ, the earlier build refuses the store that the later one left". Between these two builds R opened T's store (row 12), so a person who kept no copy goes back with T's store and no word.

**Limits.** One run a row but for rows 1 and 3 (two days in Pi) and row 2 (the update made twice); one host; a scripted model, summarizer and capture, so no memory was made of a replayed text; Pi in RPC mode and OpenCode through its server. Row 9 in Pi was made by moving Pi's session file away, which is what Pi's own delete does to it; `trash` is not installed here.

**Records.** `~/research/outside/h441/run/update/` (rows 1 to 7 and Pi's row 9), `run/update2/` (row 8, OpenCode's row 9 and row 10), `run/wayback/` (part 2), with the steps under `rig/steps441/` (`upd`, `after-new`, `after-old`, `on-tip`, `forget`, `delete`, `wb-tip`, `wb-rel`, `wb-rel2`).

### Part 3, added 15:07 UTC: the way back behind a fold, on the release's own packages

A second walk of part 2 (`~/research/outside/h441/run/wayback2/`), with R as the five built packages of the release's page (`payload-manifest.json`: `9eef827b...`), fresh persons, and the session folded on T before the way back; no copy of the store from before, since these persons began on T.

| # | Step | Pi (`q`) | OpenCode (`r`) | What a surface said |
|---|---|---|---|---|
| 15 | A day on T: the shell prints `zqqwfb` / `zqrwfb`, the first answer repeats it, 24 lines, `/eidnara-wrapup`, one more line | 0 / 0; 0 requests of Eidnara's models | 0 / 0; 0 | the wrapup: "compacted 32 messages into 6 history_segments; 1 tool result was withheld from the summary; takes effect on your next message (1 round)" |
| 16 | The way back to R by the README's steps, then the same session gone on with: 25 lines and a second `/eidnara-wrapup` | 0 / 0; 1 `memory_capture` request holds the answer, with the first typed line; 0 of the conversation's own requests hold the word | 0 / 0; 1 `memory_capture` request; 0 | 0 lines with "transient", "retention" or "withh" in the steps' output and the session; the wrapup: "compacted 52 messages into 11 history_segments; takes effect on your next message (1 round)" |

Row 16, word for word (`peer-published3-whole.jsonl` in `run/peer-requests-2.tar.xz`), Pi at 15:04:12: `"messages":[{"id":"source_1","role":"assistant","text":"The tool printed this:  zqqwfb"},{"id":"source_2","role":"assistant","text":"Understood."},{"id":"source_3","role":"user","text":"Back on the earlier build, going on with the session."},...`; OpenCode at 15:04:19: `...{"id":"source_2","role":"assistant","text":"The tool printed this:  zqrwfb"},...`. So behind a fold on T the release stores nothing of the answer and summarizes nothing of it (T's summary stands in its place), and still sends it once to the capture model, with the first line typed on the earlier build, though the answer stands behind the fold.
