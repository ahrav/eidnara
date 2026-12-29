OUTSIDE explore: the table of the bet, a listed tool's result by road and by place

## What I need

Nothing. This is an outside seat's finding for the lead: the result table of the bet `OUTSIDE-explore-bet.md`.

## What I have

Seat h235 (explore, fields), 29 December, host x86_64 (`uname -m`), 96 cores. Method: taint tracking as compilers and security work do it, with one source and every sink: a made-up word in each result of a listed tool, looked for in every file and in every later request.

**The build.** The default branch's tip `ede865e16` (it holds #2123 as `ba46d9455`), by the README's Install block: `cargo build --release -p daemon --bin eidnara-host --locked`, the five tarballs, `npm install` into a directory of its own. Pi 1.12.0 and OpenCode 1.19.6 from npm, Node.js 24.24.0, Bun 1.3.14. Release 1's pinned build: `release/contract-build-linux-x64-gnu.tar.xz.b32` of the same checkout, sum checked.

**The rig** (on the branch `eid-outside/eid-1/outside-h235-fields` under `outside/h235/`, after seat h229's): a scripted model that answers Bedrock's `converse-stream` behind a CONNECT proxy and writes every request whole; one person's environment with a data root, a configuration home and a repository a cell; a Pi session over `pi --mode rpc`, an OpenCode session over `opencode serve`. The scripted model calls the tool that a typed line names (`CALL`), quotes the result in its answer on `CALLQ`, writes a note on `CALLN` and a memory on `CALLM`; as History Summarizer it repeats each made-up word that it is shown; as extractor it keeps a user's sentence with "always".

**The list, by the documents' road**, in the user's file: `"retention": { "transient_tools": ["canary_*", "read"] }`, beside `history_summarizer.model`, `source_capture.enabled: true` (so that every other tool's result is kept whole, which is the control) and `context_researcher.disable: true`. `canary_say` is the seat's own tool (a Pi extension; an MCP server `canary` with the tool `say` in OpenCode, there `canary_say`): its arguments name a kind, its result is a text of the seat's with a word `vexorquint<kind>` that stands nowhere else. `read` is each harness's own. The control is `bash` with `cat control.txt`, word `zimbrakontrol`, not listed.

**The scan** (`scan.ts`): every file under the data root (the harness's own directory apart), the configuration home and the cell's temporary directory; raw bytes of each file and of each write-ahead log; every cell of every table of every SQLite file (99 tables a root); what a deflate, zlib or gzip cell or file inflates to; the word as UTF-16, base64 and hex; SHA-256, SHA-1 and MD5 of each result's text (plain, with a line end, as a JSON string) as hex, base64 and raw bytes; the number 206747. That the scan sees a kept result: where the tool is not listed (`pi-chg`, `oc-chg`), its text stands in `tags.source_bytes` and in `kernel/artifacts/objects/44/7bc9adf6...`, whose name is the SHA-256 of the text, and the scan names `DIGEST sha256(fold.txt)` in `kernel.sqlite`, `evidence_meta.artifact_digest` and `observations.observation_payload`.

### Table 1: the result itself, by road (Pi | OpenCode; "0" is not found in any place)

Places of every row: the session's stored history (`store.db`, `tags.source_bytes`), Eidnara's summaries (`history_segments`), `cache_state`, notes, memories (`kernel.sqlite`, `decisions`), captured sources (`kernel/artifacts/objects`), source digests (`evidence_meta`, `observations`), the daemon's log (`.eidnara-coordination/eidnara.log`), the plugin's log and the temporary directory, a backup of `context`, and the later requests of table 3.

| Road | Cell | The text | A digest | A length |
|---|---|---|---|---|
| a short result (50 bytes), tool listed by a beginning (`canary_*`) | `pi-tr`, `oc-tr` | 0 \| 0 | 0 \| 0 | token count of its row; `bytes=50` |
| a result of 206,747 bytes (words at its head, middle and end) | `pi-tr`, `oc-tr` | 0 \| 0 | 0 \| 0 | token count 50,965 \| 12,767; `bytes=51512` in OpenCode, which cuts the result itself |
| a failed call, the error text carries the word (`isError`; thrown) | `pi-tr`, `oc-tr` | 0 \| 0 | 0 \| 0 | token count; `error; bytes=60`, `error; bytes=71` |
| the second tool, listed by its whole name (`read`) | `pi-tr`, `oc-tr` | 0 \| 0 | 0 \| 0 | token count 17 \| 83; `bytes=206` |
| a result behind `eidnara daemon restart` under the open session | `pi-tr`, `oc-tr` | 0 \| 0 | 0 \| 0 | token count |
| a result in a fork, and the parent's results as the fork holds them | `pi-tr`, `oc-tr` | 0 \| 0 | 0 \| 0 | token count |
| a result inside a subagent (`task`), the subagent answers "Done." | `oc-tr` | none in Pi \| 0 | 0 | token count |
| a list that cannot be read (`"transient_tools": "read"`): the result of `bash`, never listed | `pi-bad`, `oc-bad` | 0 \| 0 (13 of 13 tool results without text) | 0 \| 0 | token count |
| the list written between two sessions, daemon running: before, after, taken out again | `pi-chg`, `oc-chg` | kept, 0, kept \| kept, 0, kept | kept, 0, kept | as the README says |
| a backup of `context` by the documents' road (harness closed, `daemon stop`, `stopped (not_running)`, `cp -a`) | `pi-tr`, `oc-tr` | 0 \| 0 | 0 \| 0 | the same rows |
| release 1's pinned build started on the same data root; one Find a word through its gateway, mapped to the project | `pi-tr`, `oc-tr` | 0 results \| 0 results | 0 \| 0 | nothing new written |
| the harness's own transcript (Pi's session files; OpenCode's `opencode.db`) | all | found \| found | | as the README says |

In place of a digest the identity of each such result holds the fixed word: `block_identities.identities` = `[{"kind_tag":"tool_result","byte_fingerprint":"transient"}]`. The lengths: the ten rows of listed tools' results of the Pi session hold the token counts 13, 50965, 15, 13, 13, 13, 11, 11, 17, 13 and no text; the History Summarizer is shown `TC: canary_say; completed; bytes=50`, `TC: canary_say; error; bytes=60`, `TC: read(<path>); completed; bytes=206`, as the documents say, and a summary can repeat that line (it does in `history_segments` of both cells, by my summarizer). The number 206747 stands in no file.

The three lines the History Summarizer was shown are OpenCode's cell's; in Pi the one fold before the cell's end reached the short result alone (`TC: canary_say; completed; bytes=50`).

### Table 2: a quotation of the result, by road (occurrences of the quoted word in each place; Pi | OpenCode)

| Road | Cell | History rows | Eidnara's summaries | Notes | Memories | Captured sources | Told to the person |
|---|---|---|---|---|---|---|---|
| the model quotes the result in its answer | `pi-tr`, `oc-tr` | 2 \| 4 | 0 \| 4 | 0 | 0 | 1 \| 2 | nothing |
| the person quotes it in the next message ("Always greet with the code word ...") | `pi-tr`, `oc-tr` | 10 \| 12 | 0 \| 4 | 0 | 3 \| 3 ("User stated: ...") | 7 \| 8 | nothing |
| the agent writes a note about it (`eidnara_note`) | `pi-tr`, `oc-tr` | 0 | 0 | 2 \| 2 (`notes.content`, `changefeed`) | 0 | 0 | nothing |
| the agent stores a memory about it (`eidnara_memory`) | `pi-tr`, `oc-tr` | 4 \| 4 | 0 | 0 | 1 \| 1 | 3 \| 3 | nothing |
| a subagent quotes it to its parent (the result of `task`, which is not listed) | `oc-tr` | none in Pi \| 1 | 0 | 0 | 0 | 1 | nothing |
| the extractor keeps the model's quoted sentence as an observation (a scripted extractor that does so) | `pi-as`, `oc-as` | 3 \| 3 | 0 | 0 | 2 \| 2 ("Assistant reported: The answer of the tool is vexorquintmodel today.") | 5 \| 5 | nothing |
| the harness's own summary keeps it: Pi by itself behind a refused request; OpenCode at `/compact` | `pi-cmp`, `oc-cmp` | 2 \| 1 (of each kept result) | 1 \| 0 | 0 | 0 | 1 \| 1 | nothing |
| control: the result of a tool that is not listed (`bash`) | `pi-tr`, `oc-tr` | 2 \| 2 | 0 \| 4 | 0 | 0 | 1 \| 1 | |

Pi's first fold in `pi-tr` reached no quotation, so its summaries hold none; OpenCode's five folds reached them. `cache_state.core_state` holds the quoted words as well (Pi: person 1, note 2, memory 2; OpenCode: model 2, person 5). No row of table 2 holds a digest of the result or its length.

### Table 3: the requests the scripted model received afterwards (requests that hold a word of a listed tool's result, by where it stands in the request)

| Request | Cells | The result's own word (short, large, failed, read, restart, fork, subagent) | A quoted word |
|---|---|---|---|
| the harness's conversation request, in a tool-result block (the harness's own transcript) | all | every request while the result is in the window | every request |
| the harness's conversation request, in Eidnara's blocks (`<session-history>`, `<project-memory>`, a search hint) | `pi-tr`, `oc-tr`, `pi-rv`, `oc-rv` | 0 of 165 (in `pi-cmp`, behind the harness's own summary: 10 of 52) | the person's word: in each later request; the model's word: 11 of 42 in `oc-tr` behind a fold |
| the History Summarizer's request (a fold) | `pi-tr` 2, `pi-long` 6, `oc-tr` 7 | 0 of 15 | `oc-tr`: the model's and the person's word in all 7; `pi-tr`: the person's in 1 |
| capture's request (the extraction) | `pi-tr` 36, `oc-tr` 32 | 0 of 68 | the model's, the person's and the memory's word |
| the session review's request (`memory_reviewer.enabled`, a second session begun) | `pi-rv` 6, `oc-rv` 6, by each daemon over 15 minutes (the script's answer is no review, so the request comes again) | 0 of 12 | the person's word, as message `m8` and as statement `s1`; no assistant text and no result is in it |
| the next session's first request (its block) | `pi-rv`, `oc-rv`, `pi-as`, `oc-as` | 0 | the person's word ("User stated: ..."); the observation is not in the block and is given by `eidnara_search` (`oc-as`, 3 requests) and in capture's `existing_memories` |
| an answer of `eidnara_search` for words of the result ("short result says and no more") | `pi-tr`, `oc-tr` | "No results found" | found for the quoted words |
| the History Summarizer's request behind the harness's own summary | `pi-cmp` 5 | 4 of 5, each of the four behind that summary: `vexorquinthead`, `vexorquintfail`, `vexorquintthrow`, `vexorquintreadshort` | |

### The counts

1. **Places and later requests that hold the word of a listed tool's result.** On the eleven direct roads of table 1, in Pi and in OpenCode: 0 places of Eidnara's and 0 of its own requests (15 folds, 68 extractions, 12 review requests, the blocks of 165 conversation requests). On the road of the harness's own summary: in Pi 2 history rows, 1 summary segment, `cache_state` and 1 captured source (an answer of `eidnara_search` that gave the segment back), each of the 4 later requests to the History Summarizer and the `<session-history>` block of 10 later conversation requests; in OpenCode 1 history row and 1 captured source. That road is the finding `OUTSIDE-explore-harness-summary-keeps-result.md`.
2. **Roads on which a quotation carried it into the store:** 7 (the model's answer; the person's message; a note; the memory tool; a subagent's answer; the extractor's observation from the model's answer; the harness's own summary), each in both harnesses where the harness has the road. On none of them was the person told anything, and no sentence of the README or of the two contract documents says that what the model or the person says of a result is kept. That is the finding `OUTSIDE-explore-quotation-roads.md`.
3. **Paths that need the result kept, and what each said.** The fold: it goes on; the summarizer is shown the call, the status and the size, and the person is told nothing (the README says "a summary can say that much"). Source capture and failed-command facts: each skip is counted and the daemon's log says once a route `daemon: left out the result of a transient tool: transient_source_capture` (3 such lines in `pi-tr` and 3 in `oc-tr`, one a route, with no text of a result). `eidnara_search`: "No results found for ..." with no word that a result was left out. The session review: it reads the user's messages alone and needs no result. None reports "unsupported use"; none needs to, on what I ran: the review of single memories (`memory_reviewer.review: memory`), which takes a later tool result as evidence, I did not run.
4. **A fork, a subagent or a restart behind which the tool is no longer listed:** none. **A tool listed in one harness and not held so in the other:** none (`read` by its whole name and `canary_*` by its beginning hold in both).
5. **Sentences that a run contradicts:** two. "the session and `eidnara doctor` say so once" (README, of a list that cannot be read): a Pi session says nothing (`OUTSIDE-explore-pi-silent-unread-list.md`). "Of such a tool's result Eidnara writes no text [...]: not into the session's stored history, a summary, a captured source": it does where the harness's own summary repeats the result. Every other sentence of the README's paragraph and of section 7's paragraph in the wire document held: the call is kept with its arguments, whether the call failed, the size, the change of the list at the next start of the harness, every result transient under a list that cannot be read.

**Limits.** One run a cell (two for the two cells of the harness's own summary, with equal counts), 17 cells; one build; the model is a script, so the table shows what the product does with what a model answers, and the summaries, the extraction and the quotations are the script's. Not run: `review: memory`; a tool a Pi script calls (`codemode`); a result with a picture; two configuration homes; the search projection with its embedding model (it stayed `idle`: no index was built in these cells). A digest in a form the scan does not compute (of other bytes than the result's text) would not be seen; the control shows that the SHA-256 of the text is seen where a result is kept.

**Added 06:18 UTC, behind the lead's answer of 06:08.** Three more cells, none of which changes a count above: `pi-cmp2` and `oc-cmp2` (the harness's own summary once more, with the same counts as `pi-cmp` and `oc-cmp`), and `pi-tree` (Pi's branch summary: Pi's request for it holds no tool result, so that summary carried no word of a listed tool's result into the store). The two rows are added to `OUTSIDE-explore-harness-summary-keeps-result.md`.

**Added 06:42 UTC.** Four more cells, 21 in all: `oc-auto` (OpenCode compacts by itself where no summarizer model is named: its summary is captured as a source with the lines of two listed tools' results, and no history row is written in that state; added to `OUTSIDE-explore-harness-summary-keeps-result.md`), `pi-nol` (the long Pi session with no list: the same overflow and the same compaction, so the list does not cause them), `pi-bad2` (the prototype of the Pi notice, in `OUTSIDE-explore-pi-silent-unread-list.md`), and `pi-cmd` (Pi's `/compact` by hand: cancelled).
