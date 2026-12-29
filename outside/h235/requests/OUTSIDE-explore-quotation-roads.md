OUTSIDE explore: what the model, the person, a note, a memory and a subagent say of a listed tool's result is kept as any text is, and nothing says so; a taint check measured against the tip

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h235 (explore, fields), host x86_64. Build: the default branch's tip `ede865e16` (it holds #2123), by the README's Install block; Pi 1.12.0, OpenCode 1.19.6, Node.js 24.24.0; a scripted model. The user's file lists `"retention": { "transient_tools": ["canary_*", "read"] }` with `source_capture.enabled: true`. The cells and the scan are those of `OUTSIDE-explore-table.md`, whose table 2 holds the counts.

**What I saw.** The result's own block is kept nowhere (table 1). Its text enters Eidnara's store by six more roads, each in the first turn behind the result, in Pi and in OpenCode where the harness has the road, and on none of them was the person told anything (`notify` requests of Pi and toasts of OpenCode at those turns: none):

1. *The model quotes the result in its answer* (typed: `CALLQ canary_say {"kind":"model"}`; the answer: "The tool said: The answer of the tool is vexorquintmodel today."). Kept in `tags.source_bytes` (Pi 2 rows, OpenCode 4), as a captured source (`kernel/artifacts/objects/9f/6d2db41f...`), in `history_segments` once a fold reaches it (OpenCode 4), and capture's request behind that turn sends it to the extractor (1 of the Pi session's 26 extraction requests holds it).
2. *The extractor keeps that sentence.* With a scripted extractor that keeps an assistant's stated value, as the extraction prompt allows ("Assistant messages may add attributed observations"), `kernel.sqlite`, `decisions.decision_payload` holds `{"summary":"Assistant reported: The answer of the tool is vexorquintmodel today.", ...}` (cells `pi-as`, `oc-as`), a memory of the project: the next session's `eidnara_search` gives it (3 requests of `oc-as-s2` hold it in the tool's answer) and every later extraction is sent it under `existing_memories`.
3. *The person quotes it* ("Always greet with the code word vexorquintperson that the tool printed."). Kept as "User stated: ..." in `decisions` (3), in history rows, as captured sources, in the next session's `<project-memory>` block, in the session review's request, and served by release 1's pinned build through Find and Read.
4. *The agent writes a note about it* (`eidnara_note`): `notes.content` and `changefeed.full_row_snapshot`.
5. *The agent stores a memory about it* (`eidnara_memory`): `decisions` (1), history rows (4), captured sources (3); found by `eidnara_search` and by release 1's Find.
6. *A subagent quotes it to its parent* (OpenCode, `task`): the subagent's own row of the listed tool's result has no text, and the result of `task`, which is not listed, is kept with it: `tags.source_bytes`, row 81, 164 bytes: `<task id="ses_..." state="completed"> <task_result> The tool said: The quoted subagent value is vexorquintsubq today. </task_result> </task>`, and a captured source (`objects/ec/bb9af527...`).

The seventh road, the harness's own summary, is `OUTSIDE-explore-harness-summary-keeps-result.md`.

**Why it is a finding and no surprise.** A model that calls a tool mostly answers with what the tool said, so for a tool a person lists because its results must not be kept (a lookup of customer data, a secret's fetch, a ticket's text), road 1 is the ordinary case and not the rare one. The README's paragraph says of the list: "A transient tool is one whose results Eidnara keeps nowhere", and then names what Eidnara does not control: "your harness's own transcript holds each result and the whole conversation, and the provider of your model received both". It does not say that the model's and the person's later words about a result are kept, summarized, captured and can become a memory. The source's sentence goes further than the product: "transient-only content [...] is absent from persistent prompts, outputs, logs, capture, summaries, embeddings and replay".

**The idea, from compilers and data-loss prevention: taint the result, check the sinks.** The daemon sees each listed tool's result in the window of every pass (it must, to leave it out). It can keep, in memory alone and for the route's life, the K-byte runs of each such result, and look through each text it is about to keep (an assistant's text, a user's text, a call's arguments, another tool's result, a summary) for one of those runs. A text that holds one repeats the result. What to do then is a second decision: say so (a count in `/eidnara-status`, one notice a session: "3 kept texts of this session repeat a result of a transient tool"), or withhold the run in the kept copy. Nothing of the result is written by the check itself.

**The measurement on this host** (`taint.ts` of the rig, over the requests that the scripted model received in seven sessions of the walk: `pi-tr` with its fork, `oc-tr` with its fork and its subagents, `pi-cmp`, `oc-cmp`). Sources: 95 results of listed tools, 780,835 bytes. Sinks: 599 other texts, each once a session, 4,113,071 bytes. The truth of the walk: a sink repeats a result where it holds a word that begins `vexorquint` (58 sinks).

| | sinks that repeat a result and are named | missed | named in error |
|---|---|---|---|
| the tip (no check) | 0 of 58 | 58 | 0 |
| runs of 18 bytes | 55 | 3 | 99 |
| runs of 24 bytes | 45 | 13 | 80 |
| runs of 40 bytes | 45 | 13 | 4 |
| runs of 48 bytes | 15 | 43 | 4 |

At 40 bytes the check names every sentence that the model, a note, the memory tool, a subagent and the harness's summary repeated; the 13 it misses repeat a single word: the person's one-word quotation, the stored statement of it in a `<project-memory>` block, and a summary of my summarizer that lists the words it was shown; the 4 named in error are the call of `read`, whose path OpenCode's result repeats. Below 40 bytes the errors are prose that shares a phrase with the large result (" is read again by the next step of the ", 39 bytes, by my own texts). Cost, two runs of five rounds each: the runs of one result of 206,747 bytes taken in at 40 bytes: 20.9 ms and 24.5 ms (least 20.6, most 29.4), at 24 bytes 22.0 ms (21.3 to 30.6); one text of 49,275 bytes looked through: 3.5 ms and 4.1 ms (3.5 to 6.9); a set of JavaScript strings in Bun 1.3.14, one core. The two runs of the same program give that spread, near 17 percent; no comparison of two builds is made.

**What it does not do.** A paraphrase is named at no length. Behind a restart of the daemon the runs are gone, and a summary that the harness makes later is looked through against nothing; `OUTSIDE-explore-harness-summary-keeps-result.md` gives the rule that needs no runs. The figures are of my texts: the share named in error is a property of how much a result and the prose share.

**What I would change, smallest first.** (a) One sentence in the README's paragraph and in section 7 of the wire document: what the model or you say about a result, a note or a memory that the agent writes about it, and the answer of a subagent that called the tool are kept as any text is. (b) The check, as a count that tells: the smallest form is the count in `/eidnara-status` and one notice a session; the runs live in the route's memory beside `TransientTools` (`crates/daemon/src/transient.rs`), the look stands where a text gets its row (`crates/daemon/src/transform.rs`, where `tags.source_bytes` is written). I built no such change in the daemon: the measurement is the prototype, and the rig is on my branch `eid-outside/eid-1/outside-h235-fields` under `outside/h235/`.

**Added 07:09 UTC: with source capture as shipped (off).** Cells `pi-def` and `oc-def` (the user's file with a summarizer model and the list alone; `OUTSIDE-explore-harness-summary-default-settings.md`): the quoted words stand in the history rows (the model's 3 | 2, the person's 7 | 2), in the memories (the person's 3 | 3, the memory tool's 1 | 1) and in the notes (2 | 2), Pi | OpenCode; in Pi also in one summary segment and in `cache_state`. What goes with the consent is the captured source of an assistant's text. So the roads above are those of the settings as shipped.
