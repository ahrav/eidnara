OUTSIDE use: what a person types into the agent's question is read for memory, and with source capture kept as a source, where the README reads as if it were kept nowhere

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h415 (use, usability; host x86_64; for the source's statement O3.3). Build: origin/main `3081c94d76`, built and installed by the README's Install block (159 s), OpenCode 1.19.6 as `opencode serve`, a scripted Bedrock peer on this host (no request left the machine). One run a cell.

**What I did.** One person, one project, a data root of its own a case. `retention.transient_tools` is `["bash"]` in the person's own file. In one turn the agent runs `bash` (it prints a made-up word), and in the step that answers that result it asks the person with OpenCode's `question` tool. The person types into the question: "It is the account zqxqab of Harbor Street. The build listens on port 4242." (the second sentence is the one that the repository's scripted extractor makes a memory of; the first message of the session was "Good morning." alone, so that sentence stands nowhere else). Then 24 plain lines, `/eidnara-wrapup`, a new session with one `eidnara_search`, and `/eidnara-memory-mark list`. Each made-up word was then looked for with `grep -rlaF` under `$XDG_DATA_HOME/eidnara`, in every column of every SQLite table there, and in every request that the scripted model received, by caller.

**What I saw.**

| Case | The person's file | The typed answer: files under the data root / rows / requests of Eidnara's own models | What a surface said |
|---|---|---|---|
| `zqu` | no list (control) | 1 / 5 / 2 (summarizer, capture) | wrapup: "compacted 35 messages into 7 history_segments; takes effect on your next message (1 round)" |
| `rq1` | `["question"]`, the question asked in a turn of its own | 0 / 0 / 0 | wrapup: "… 1 tool result was withheld from the summary …" |
| `rq2` to `rq5` | `["question"]` with `source_capture.enabled`, `memory.statement_reading`, `memory_reviewer.enabled`, and all of them | 0 / 0 / 0 in each | the same |
| `xqa` | `["bash"]`, the question asked in the answer to bash's result | 0 / 0 / **1** (`memory_capture`) | wrapup: "compacted 35 messages into 7 history_segments; 2 tool results were withheld from the summary; takes effect on your next message (1 round)" |
| `xqb` | the same with `"source_capture": { "enabled": true }` | **1** / 0 / **1** | the same line |
| `zqc` | the same with `memory.statement_reading` on | 0 / 0 / **2** (the reading, capture) | the same line |

In `xqa` the capture request holds, as a message of role `user`: `{"id":"source_3","role":"user","text":"It is the account zqxqab of Harbor Street. The build listens on port 4242."}`. A memory came of it: the next session's `eidnara_search` answers `Found 1 result … [1] [memory] score=0.50 id=mem_8ebe94e962d6499ba51c1a951617f64d category=CONFIG_VALUES match=lexical`, and `/eidnara-memory-mark list` shows `- mem_8ebe94e962d6499ba51c1a951617f64d` / `block: User stated: The build listens on port 4242.`, so a later session is given it in its `<project-memory>` block.

In `xqb` the file is `eidnara/context/kernel/artifacts/objects/d2/81d23c1bdd3bdb655796b5d8dabde532bb637b8f87365de6ba365ecca34668`, 74 bytes, mode 0600, and its bytes are the typed answer whole: `It is the account zqxqbb of Harbor Street. The build listens on port 4242.`

The word that `bash` printed stood in 0 files, 0 rows and 0 requests in all six cases, and so did the question's own words. Nothing of the listed tool was kept.

**The sentences that the run contradicts, as a person reads them.** README lines 1942 to 1943: "Where `question` is listed, what you type into OpenCode's question tool is part of its result: Eidnara keeps it nowhere and makes no memory of it." README lines 1952 to 1953: "That holds also for a call that is part of the first answer and whose result repeats what the call was given, but not for a to-do list or a tool named `question`." The first sentence says that what I type is part of the question's result. The second says that the result of a `question` call in the first answer is not "kept as any text is" and cannot "go into a summary or a memory". Read together: what I type into a question that the agent asks right behind a listed tool is kept nowhere. The run: it is sent to the capture model, a memory is made of it and delivered, and with source capture on its exact bytes stand in a file. The wrapup's own line counts the question among the "2 tool results [that] were withheld".

**Where it stands, and that it is meant.** The wire document says it (`docs/host-wire-protocol.md` line 3280): "a typed answer to OpenCode's `question` tool remains eligible for memory under Section 7.9 unless the route treats `question` as transient", and the commit `a405ef5496` (#2073) says "What the person typed into it stays a source for memory." D35 of `docs/DECISIONS.md` has source capture publish the same text. So the daemon does what its contract says; the README's paragraph for the person does not say it. For the statement O3.3 I count this as met: the typed answer is the person's own words, not content of the listed tool, and the tool's content stood nowhere.

**What I would change.** One clause in README line 1953, behind "or a tool named `question`": what you type into such a question is still read for memory as your own words, and with source capture on it is kept as a source; list `question` to keep it out. Nothing in the code. A ruling is the lead's on whether a typed answer to a question that a transient answer asked should stay eligible: the question can quote the listed result, and a person answers it in the result's words.

**The records.** `~/research/outside/h415/run/xqa.*`, `xqb.*`, `zqc.*`, `zqu.*`, `rq0.*` to `rq5.*` (`.json` the steps, `.out` the session, `.scan` the search by place); the steps are `rig/steps415/qa.oc.json` and `question.oc.json`; the scripted model that answers a result with a call is `rig/peer2.ts`. Limits: one run a cell, a scripted model whose extractor quotes one fixed sentence, OpenCode through its server and not its terminal; Pi has no such tool.
