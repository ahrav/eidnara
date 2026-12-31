OUTSIDE use: table 1, part 2: one more sentence of the page's paragraph, run on the release's own packages and on the default branch

## What I need

Nothing. This is an outside seat's table for the lead; it goes on from `OUTSIDE-use-table-1-sentences.md`.

## What I have

Seat h441 (use, usability), for the source's statement O3.3. Host x86_64 (`uname -m`), 31 December, 14:54 to 15:03 UTC, on a second scratch directory with the same rig. **R** here is the release `eidnara-2026.12.29` as its own page gives it: the five built packages, `sha256sum -c SHA256SUMS` five `OK`, `payload-manifest.json` `9eef827b...`. **T** is origin/main `a90cd67be2`, built again and put over R by the README's update steps (`6d3da4e1...`, the same sum as the first build of it). Pi 1.10.0 in RPC mode, OpenCode 1.19.6 through `opencode serve`, a scripted model. A cell is the count of `memory_capture` requests that hold the session's last answer.

| # | The page's sentence (README of `a90cd67be2`, line) | What I did (cases) | R, Pi | R, OpenCode | T, Pi | T, OpenCode | For the statement |
|---|---|---|---|---|---|---|---|
| 15 | "While a tool is listed, an answer of the model is offered for memory only when a later request of its session follows it, so a session's last answer is not remembered" (1968) | `["bash"]` in the file; a session of two typed lines whose last answer is "The tool printed this: note: `r` end" (an unlisted `read`), then nothing more in it, and a second session (`gl`, `tl`) | 1, sent 0.02 s behind the turn's last request | 1, sent 0.07 s behind it | 0 | 0 | **not met on R**: the last answer goes to the capture model at once |
| 15c | the control: no list (`tm`) | the same | not run | not run | 1 | 1 | T offers it at once where no tool is listed, as the sentence implies |

**The words.** R, Pi (`pgl`, the request of 14:55:15): `"messages":[{"id":"source_1","role":"user","text":"Now the file. ECHO-RESULT\nCALL read {\"path\": \"pf/gl.txt\"}"},{"id":"source_2","role":"assistant","text":"The tool printed this:  note: zqpglr end\n"}]`. R, OpenCode (`ogl`, 14:55:27): the same shape, with OpenCode's form of the file's text. T with the list (`ptl`, `otl`): no `memory_capture` request holds the word, also behind the second session. T without the list (`ptm`, 15:02:01): `{"id":"source_2","role":"assistant","text":"The tool printed this:  note: zqptmr end\n"}`.

**What it adds to part 1.** It is the sixth sentence of the paragraph that the release contradicts (rows 2, 3, 6, 8, 10 and this one), and the only one I ran on the release's own packages alone. Of the paragraph's sentences two stay not run: the clause on 16 KiB (line 1970), and the second paragraph's list of what is still kept, which the release cannot contradict, since it keeps all of that and more.

**Limits.** One run a cell, one host, a scripted capture that makes no memory of the answer, so the cell shows the request and not a memory.

**Records.** `~/research/outside/h441/run/sums-last-answer.txt`, `run/published2/` (`pgl`, `ogl`), `run/tip2/` (`ptl`, `otl`, `ptm`, `otm`), the requests in `run/peer-requests-2.tar.xz`, the steps `rig/steps441/last.pi.json` and `last.oc.json`.
