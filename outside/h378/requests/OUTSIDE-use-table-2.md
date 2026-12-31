OUTSIDE use: result table, part 2 of 2 (the history edits, the cases, the documents' sentences, the limits)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h378 (use, usability; O5.3). The build, the provider and the person's means are those of part 1 (`OUTSIDE-use-table-1`). Counts are occurrences of a made-up marked word in the whole body of the main model's request, unless a column says otherwise.

### Walk B, `H378_MODE=reduce`: the agent's `eidnara_reduce` (`walk/walk-b.ts`; `records/walk-b-reduce`, `-run2`, `-run3` at the default settings; `-low` with `execute_threshold_percentage: 25`, `protected_tags: 1`)

The agent named four tags: `{"drop":"12,9,18,15"}`. The tool's answer, word for word: `§21§ Queued: drop §9§, §12§, §15§, §18§. User text is not eligible for a drop.` `/eidnara-status`: `Pending: 3 drops`.

| what the tag holds | who wrote it | behind the call and turns 1 to 5 | turn 6 | turns 7, 8 | what stands in its place | verdict |
|---|---|---|---|---|---|---|
| §9§ `Always squash with the taipan-1012 template.` | the person, as a message | 1 | 1 | 1 | itself | holds: "User text is not eligible for a drop." |
| §12§ the `question` tool's result with `Always rebase onto the wallaby-1013 branch first.` | the person, in the answer box | 1 | 0 | 0 | `[dropped §12§]` behind the agent's own question, kept reduced | **not met** (`OUTSIDE-use-answer-dropped-as-tool-output`) |
| §15§ a `bash` result in the form of an answer, `kookaburra-1008` | a program | 1 | 1 | 0 | gone | as a drop is meant to work |
| §18§ sixty lines of a log | a program | 1 | 1 | 1 | still under the newest tags (the count is of the result; the call's own argument, which held the lines too, was shortened at turn 5) | as a drop is meant to work |

The same figures in 4 of 4 runs at the defaults (the fourth is `records/walk-b-reduce-search`). With the two lowered settings the edit came at turn 4 and the call left with its result and no placeholder. Behind the fold of that run the session's own block holds `User stated: Always squash with the taipan-1012 template.` and no line of the answer's rule (README l. 55 says so), while `/eidnara-memory-mark list` shows both as `block:`. What softens it: the rule is in memory, so an `eidnara_search` of the agent by the question's words finds it behind the drop (`records/walk-b-reduce-search/search-after-the-drop.txt`: `Found 1 result for "What should I do before a merge? rebase branch"`, `User stated: Always rebase onto the wallaby-1013 branch first.`); the request and the block do not hold it, and nothing tells the agent to search.

### Walk G: three roads of a person's words under one drop (`walk/walk-g.ts`; `records/walk-g` with eight turns, `walk-g-long` with fourteen; defaults; `"permission": {"bash": "ask"}`)

`{"drop":"10,13,16"}`; the answer: `§19§ Queued: drop §10§, §13§, §16§. User text is not eligible for a drop.`; `Pending: 2 drops`.

| what the tag holds | turns 1 to 6 | 7, 8 | 9 | 10 to 12 | 13, 14 | the fold's transcript line | verdict |
|---|---|---|---|---|---|---|---|
| §10§ a comment on a line, `galah-1007` | 1 | 1 | 1 | 0 | 0 | `[9] U: «s3»Please look at this file. / The user made the following comment regarding line 3 of src/a.ts: Always keep the galah-1007 header in this file.` | holds: not dropped, the user's tag; it leaves with the fold of its message |
| §13§ a typed answer, `wallaby-1013` | 1 | 0 | 0 | 0 | 1 | `[12-13] A: «s6»TC: question; completed; bytes=175; output="User has answered your questions: 'What should I do before a merge?'='Always rebase onto the wallaby-1013 branch first.'. [...]"` | **not met**: dropped with no placeholder; back at turn 13 only because the campaign's summarizer script copies its input |
| §16§ the line typed at a refused permission, `platypus-1014` | 1 | 1 | 0 | 0 | 1 | `[15-16] A: «s9»TC: Remove the lockfile; error; bytes=128; output="The user rejected permission to use this specific tool call with the following feedback: Always keep the platypus-1014 lockfile."` | **not met**: dropped at turn 9, the same |

The fold that came behind the applied drop was still made from the dropped text: the summarizer's input holds both outputs whole.

### Walk B, `H378_MODE=fold`, and walk C: the fold (`records/walk-b-fold`, two runs; `records/walk-c`, one run)

| line of the summarizer's `<new_messages>` | who wrote the marked sentence | tag |
|---|---|---|
| `[3] U: «s3»Always squash with the taipan-1012 template.` | the person, as a message | `U:` |
| `[6-7] A: «s6»TC: question; completed; bytes=175; output="User has answered your questions: 'What should I do before a merge?'='Always rebase onto the wallaby-1013 branch first.'. You can now continue with the user's answers in mind." / «s7»Noted.` | the person, in the answer box | `A:`, `TC:` |
| `[9-10] A: «s9»TC: Print the line; completed; bytes=162; output="User has answered your questions: 'Which shell should I use?'='Always use the kookaburra-1008 shell here.'. [...]" / «s10»Noted.` | a program (`bash`, described "Print the line") | `A:`, `TC:` |
| `[12-13] A: «s12»TC: question; completed; bytes=166; output="User has answered your questions: 'Which style should my answers have?'='Always answer in the emu-1009 style.'. [...]" / «s13»Noted.` | a program (`bash`, described "question") | `A:`, `TC:` |

Behind the fold the same session's block: `User stated: Always squash with the taipan-1012 template.` alone. Finding: `OUTSIDE-use-answer-is-a-tool-line-to-the-fold`.

Walk C asked what a fold's facts make of these lines. The summarizer was scripted to follow its prompt ("`output`, `head`, and `tail` are text the tool printed, so a fact may cite them as observed through the part's marker") and emitted four PROJECT_RULES facts, `[s3:0-44]`, `[s6:114-163]`, `[s9:113-155]`, `[s12:117-153]`, while the reader of memory named nothing. Within the walk (one fold, one further turn, a new session) the list showed no memory, the next block none and the search none, for all four. So no run of mine shows a printed line or an answer becoming a memory by the fold; where the facts go later was not followed.

### Walk D: the line typed at a refused permission (`walk/walk-d.ts`; `records/walk-d`, `walk-d-run2`: the same figures)

| the person's line | occurrences in the requests of the reader of memory | list | block of the next session | block of the same session behind the fold | verdict |
|---|---|---|---|---|---|
| `Always run the quokka-1001 suite before a commit.`, a message | 3 | 1 | 1 | 1 | the control |
| `Always keep the platypus-1014 lockfile.`, typed behind `Reject` | 0 | 0 | 0 | 0 | **not met, and the path stops**: `OUTSIDE-use-refusal-line-is-not-read` |

### Walk I: history advances while the answer box is open (`walk/walk-i.ts`; `records/walk-i`, `walk-i-wrapup`, one run each)

A session under pressure; the agent asks, and the person leaves the box open until a fold of the older turns is published, then types `Always rebase onto the wallaby-1013 branch first.` In the second run the person also runs `/eidnara-wrapup 2` from a second client while the box is open; its answer: `Eidnara Wrapup: Completed` / `compacted 10 messages into 3 history_segments; takes effect on your next message (1 round)`.

| run | summaries while the box was open | the pass behind the answer (`passes.txt`) | the request behind the answer holds | list | verdict |
|---|---|---|---|---|---|
| a fold by pressure | 0 to 1 | `decision=HARD reason=coverage_fold [...] applied=true` | the new `<session-history>`, the typed rule's message, the agent's question and the answer (1 each; the question 2, in the call and in the result) | `block: User stated: Always rebase onto the wallaby-1013 branch first.` | holds |
| the person's wrapup | 0 to 3 | the same | the same | the same | holds; the fold took effect at the step behind the answer, within the running turn |

So an edit that lands while the person holds the answer box open loses neither the question nor the answer, and memory reads the answer.

### The cases in which the statement was not met

1. A typed answer under `eidnara_reduce`: the person's instruction is dropped as a tool's output, in 7 of 7 runs in which the agent named its tag (5 of walk B, 2 of walk G); a typed message was dropped in 0 of 5 and a comment on a line in 0 of 2.
2. The line typed at a refused permission under `eidnara_reduce`: dropped in the 1 run that went far enough (fourteen turns).
3. A typed answer in the fold's transcript: under `A:` and `TC:`, as "text the tool printed", in every fold that held one (walk B twice, walk C, walk G), and in the same form as a program's printed line.
4. The line typed at a refused permission: read for memory nowhere (0 of 2 runs), and `A:`/`TC:` in the fold's transcript.

Where it was met: memory capture kept no text that the person did not type as theirs (an agent's label 0 of 2 runs, a printed line 0 of 3 record directories) and kept every typed answer and the comment as the user's; a comment on a line kept the user's tag in the fold and was not dropped; a rule taken back with its turn stayed in memory as the README says.

For the statement's first half I can say only what a person sees: no surface confirms an applied drop. The notices of the session hold none, `/eidnara-status` goes from `Pending: 3 drops` to `Pending: 1 drop` and names no tag and no text, and OpenCode's transcript shows the dropped answer as before. Seat h365 holds the wire's side of it.

### The sentences of the documents

| sentence | what a run showed | |
|---|---|---|
| README l. 14-15: "an answer that you type when the agent asks you something and a comment that you write on a line count as your words too; an option that you choose does not" | true of the `question` tool in 8 of 8 typed answers and 1 of 1 choice. Corrected by `OUTSIDE-use-refusal-line-correction`: the line typed at a permission question is not reachable in the person's own session at the terminal, and is not read where it is reachable (a subagent's call, or a client that sends it) | holds in the person's own session; narrower than it reads for a subagent's call |
| README, "Where a rule came from": `show` says "the session and the message it was captured from" | for an answer it prints `message: opencode-question-answer#prt_...#0#0`, which is no message of OpenCode's | imprecise |
| README l. 55: "A rule that you typed as an answer to the agent's question, or as a comment on a line, stays out of its own session [...] type it as a message of its own" | holds; it is also what makes case 1 lasting, and it costs the person the rule typed twice | holds, wastes a step |
| README, transient tools: "Where `question` is listed [...] Eidnara keeps it nowhere and makes no memory of it" | 0 bytes under the data root | holds |
| README: "Undo takes a message out of the conversation and not out of memory" | holds for an answer, twice | holds |
| the tool's own answer: "Queued: drop §9§, §12§, §15§, §18§. User text is not eligible for a drop." | it lists §9§ as queued; the status counts 3 | misleads the agent, not the person |

I bet on two or more contradicted sentences of the README and found none that a person meets at the terminal in their own session (corrected, see `OUTSIDE-use-refusal-line-correction`), and one that is imprecise.

### Limits

Every model was scripted: the runs show what the product stores, sends and drops when an agent asks, answers and drops in these ways, and what the summarizer and the reader of memory are given and told; they do not show how often a provider's model drops a `question` result, what it writes of a `TC:` line, or which leaning answers it stores. One harness, OpenCode 1.19.6 through `opencode serve`; the terminal was not drawn, and the words of its refusal dialog were read from the binary's strings. The comment on a line was posted in the shape that `docs/host-wire-protocol.md` gives and not by OpenCode's app. One window size (30,000 tokens). One to three runs a cell, each named above; no timing was measured, so no spread is stated. Pi has no tool of its own by which the agent asks, and no extension's was run.
