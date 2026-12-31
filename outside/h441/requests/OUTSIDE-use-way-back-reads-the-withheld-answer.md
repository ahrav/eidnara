OUTSIDE use: on the README's way back to the release, an answer that the newer build kept out is read, summarized and stored once the person goes on with the session

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h441 (use, usability), for the source's statement O3.3. Host x86_64 (`uname -m`). Run of 31 December, 13:43 to 13:55 UTC. origin/main `a90cd67be2` installed by the README's steps, then the release `eidnara-2026.12.29` (`64398ec5b`) put back into the same install directory by the README's way back ("To go back to an earlier release, do the same steps with its packages", line 646). Person `q` in Pi 1.10.0 (RPC mode), person `r` in OpenCode 1.19.6 (`opencode serve`), each with `"retention": { "transient_tools": ["bash"] }` in their own file all along; a scripted model. The rows are part 2 of `OUTSIDE-use-table-2-update-and-way-back.md`.

**On the tip** (`rig/steps441/wb-tip.*.json`, 13:43 UTC): a short session in which the listed shell prints `zqqwbb` (Pi) or `zqrwbb` (OpenCode) and the model's first answer is "The tool printed this:  zqqwbb". Under the data root: 0 files, 0 rows; requests of Eidnara's own models: 0 (`run/wayback/q-wb-tip.scan`, `r-wb-tip.scan`). The tip keeps the answer out, as its README says.

**The way back**, by the steps: harnesses closed, `eidnara daemon stop`, the release's five tarballs in the place of the tip's, `rm -rf node_modules package-lock.json; npm install` (`payload-manifest.json`: `5c330759...` again), `eidnara daemon stop`, the harness's steps. For `r` I put the copy of `eidnara/context` back that the README has a person keep ahead of an update; for `q` I left the store as the tip had left it. The release opened that store without a word (`/eidnara-status`: "Memories: 2, 1+ by search alone"; the README's "the earlier build refuses the store that the later one left" did not happen between these two builds). Lines of the way back's output that hold "transient", "retention" or "withh": 0 (`wb-q-doctor-force.txt`, `wb-q-setup.typescript`, `wb-r-setup.typescript`, the three sessions).

**Going on with the session on the release.**

- Two typed lines in Pi (`q-wb-rel1.out`): the release's first capture request, at 13:51:57, begins `"messages":[{"id":"source_1","role":"assistant","text":"The tool printed this:  zqqwbb"},{"id":"source_2","role":"assistant","text":"Understood."},{"id":"source_3","role":"user","text":"Back on t...` So the answer that the tip had kept from every model of Eidnara's goes to the capture model with the first line the person types on the earlier build. Rows by then: 0; `memory_capture` requests with the word: 1 (`q-wb-rel1.scan`).
- 24 more lines and `/eidnara-wrapup` ("compacted 38 messages into 8 history_segments; takes effect on your next message (1 round)", `q-wb-rel2.out`): the word stands in 1 file and 4 rows in Pi (`cache_state.core_state`, `history_segments.content`, `.p1`, `.p2`) and in 1 file and 5 rows in OpenCode (the same and `tags.source_bytes`), and in 1 `history_summarizer` and 1 `memory_capture` request of each (`q-wb-rel2.scan`, `r-wb-rel2.scan`).

**What the README says of the way back** (lines 646 to 664). It warns of what "it does not know": what was said while `memory.auto_capture` was off ("in Pi any reply of the assistant that is still in the context window, however old"), a dropped message above 16 KiB, the review, `history_summarizer.disable`, a project's `memory.auto_capture`, a project's `false` for the review, a masked secret, a session deleted in OpenCode: eight things, each with what to do first. The list is not among them (0 lines of 646 to 664 hold "transient" or "retention"). The cure it gives for the first of them fits this one too: "begin a new session in its place".

**For O3.3.** Content that was transient under the build that made it becomes a persistent summary, a persistent prompt and a capture request on a path that the documents describe step by step, with the person's file unchanged and no report. The earlier build cannot refuse what it does not know; the later build's README can say it.

**What I would change.** One clause in that paragraph, in its own form: "Releases up to `eidnara-2026.12.29` keep the model's answer to a listed tool's result as any text: once you go on with a session there, such a release reads the answers that are still in the conversation for memory and puts them into its next summary. Begin a new session in its place." I tried it: the reading came with the first typed line, the summary with the next fold, and a new session holds none of it by construction. I put it into no commit, since tickets in work edit the README.

**Limits.** One run a harness, one host, a scripted model and summarizer; the session was short, so the answer stood in the conversation when the person went back; a session folded on the tip first would carry "[answer withheld; bytes=30]" in the summary's place, which I did not run.

**Records.** `~/research/outside/h441/run/wayback/` (`wb-*`, `q-wb-*`, `r-wb-*`).

**Added 14:24 UTC: where the clause belongs.** I read the release's page at 14:17 UTC (`~/research/outside/h441/run/release-page-body.md`). Each release's page has a section "Going back", and the page of `eidnara-2026.12.29` already speaks of the list there, for the step one further back: "If you set `retention.transient_tools`, take the whole `retention` block out of your file first: the older plugins refuse to start over it, and the older daemon keeps the results of those tools like any other." (I ran the first half: on `eidnara-2026.12.28.4` both plugins answer "Eidnara is off: Unknown Eidnara configuration key "retention" ...", cases `psa`, `osa`.) So the page of the next release, under "Going back to `eidnara-2026.12.29`", is the first place for the clause above, and the README's paragraph the second. No such page exists yet, so this finding is material for it.
