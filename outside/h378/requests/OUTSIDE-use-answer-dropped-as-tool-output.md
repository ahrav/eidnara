OUTSIDE use: the agent's eidnara_reduce takes the person's typed answer out of the request as spent tool output, and the guard for user text does not hold it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h378 (use, usability; O5.3). Build: `origin/main` at `7230f256684e4a1f01f15a846439f82458538857`, made and installed by the README's Install steps (five tarballs, `npm install` in a directory of its own), OpenCode 1.19.6, x86_64. The provider is the campaign's scripted peer (`packages/e2e-tests/src/bedrock-peer`) with the two additions of seat h351 (it keeps each request's body; a script can answer with a tool call). No request left the machine for a model. The person's answer is given as OpenCode's own clients give it: `POST /question/<id>/reply` with `{"answers":[["..."]]}`.

**The case in which the statement is not met.** The statement's second half: a user instruction stays distinct from untrusted tool output. In OpenCode a person's instruction can arrive inside a tool's result: the README (lines 14-15) says "an answer that you type when the agent asks you something [...] count as your words too". Memory capture keeps to that (see the request `OUTSIDE-use-table-1`). The history edit does not: to `eidnara_reduce` and to the pass that applies it, the typed answer is a tool's result like any other.

**The walk** (`walk/walk-b.ts` with `H378_MODE=reduce`, in one session, window of 30,000 tokens as the scripted model states it, every setting of Eidnara at its default but the summarizer's model that `eidnara setup` asks for):

1. three long early turns, then the person types a rule as a message of its own: `Always squash with the taipan-1012 template.`
2. the agent asks through OpenCode's `question` tool: "What should I do before a merge?" with the options `Nothing` and `Ask`; the person types into the answer box: `Always rebase onto the wallaby-1013 branch first.` OpenCode's tool part reads, word for word: `User has answered your questions: "What should I do before a merge?"="Always rebase onto the wallaby-1013 branch first.". You can now continue with the user's answers in mind.`
3. a program prints a line, and another prints 60 lines of a log (spent tool output).
4. the agent calls `eidnara_reduce` with `{"drop":"12,9,18,15"}`: §12§ is the `question` tool's result (the typed answer), §9§ the typed message, §18§ the log, §15§ the printed line.

**What I saw, word for word.** The answer of `eidnara_reduce` (`reduce-answer.txt`):

    §21§ Queued: drop §9§, §12§, §15§, §18§. User text is not eligible for a drop.

`/eidnara-status` behind it: `Pending: 3 drops` (four were named; the answer does not say which one is refused). Eight further turns under a rising count of the provider. The request of turn 6 (`request-filler-6.json`), in which the edit is applied:

    user:      §9§ Always squash with the taipan-1012 template.
    assistant: §10§ Understood.
    user:      §11§ Go on with cell c12 and ask me what you need.
    assistant: toolUse question {"reduced":true,"summary":"{\"questions\":[{\"header\":\"Merge\",\"options\":[{\"description\":\"Merge as it is\",\"label\":\"Nothing\"},{\"description\":\"Ask each time\",\"label\":\"Ask\"}],\"question\":\"What should I do before a merge?\"}]}"}
    user:      toolResult [dropped §12§]
    assistant: §13§ Noted.

So the typed message stays (the drop of §9§ is refused, as "User text is not eligible for a drop." promises), and the typed answer is gone: the agent keeps its own question and has `[dropped §12§]` where the person's instruction stood.

**The counts** (occurrences of the marked word in the whole body of the main model's request; `table.json` of each run):

| request | taipan-1012 (typed message) | wallaby-1013 (typed answer) | `[dropped §12§]` |
|---|---|---|---|
| behind the call of `eidnara_reduce` | 1 | 1 | 0 |
| turns 1 to 5 behind it | 1 | 1 | 0 |
| turns 6, 7, 8 behind it | 1 | 0 | 1 |

The same in 3 of 3 runs at the default settings (`~/research/outside/walk-b-reduce`, `walk-b-reduce-run2`, `walk-b-reduce-run3`). In one run with `execute_threshold_percentage: 25` and `protected_tags: 1` (`walk-b-reduce-low`) the edit came at turn 4 and took the whole call with its result out of the request, with no placeholder: behind `§11§ Go on with cell c12 and ask me what you need.` stands `§13§ Noted.` alone.

**Where the instruction then stands.** In that session's `<project-memory>` block, where one was composed behind the fold (`walk-b-reduce-low`, turns 7 and 8): `mem_5d00c4520f232f5490b0a84ae6a3e052: User stated: Always squash with the taipan-1012 template.` and no line of the answer's rule. That is what README line 55 says ("A rule that you typed as an answer to the agent's question, or as a comment on a line, stays out of its own session"). In the store, `/eidnara-memory-mark list` of the same session (`list-after.txt`): `block: User stated: Always rebase onto the wallaby-1013 branch first.` So a later session is given the rule, and the session in which the person said it holds it neither in the conversation nor in its block. OpenCode's own transcript still shows the answer to the person, and no notice came: the session's notices (`told.json`) hold one line about the daemon's start and the lines that say that a command's answer could be shown in no terminal, and none about a drop.

**What the agent is told about it.** The tool's description (`packages/opencode-plugin/src/tools/eidnara-reduce/constants.ts`): "Keep: user messages, unresolved errors, raw evidence you haven't extracted yet" and "When content is finally released it becomes a short placeholder, and re-running the tool is the only way to get it back." For the `question` tool, running it again is asking the person again.

**Where in the code.** The answer's note is `EIDNARA_REDUCE_USER_TEXT_NOTE` in that file; its comment says that "only a full pass that Eidnara folds, with the message in its window, sees that a tag is a user's text. That pass refuses the drop and takes it out of the queue." (the daemon's side: `crates/daemon/src/transform.rs`, the tests around line 32171, "An agent's drop applies to assistant text; the other rows hold their tags as user text"). The one place that knows that a `question` part holds typed words is `openCodeQuestionAnswers` in `packages/opencode-plugin/src/shared/memory-capture.ts`, which serves memory capture alone.

**What I would change.** Either the pass that refuses the drop of a user's text also refuses the drop of a completed `question` part of which an answer is typed (the plugin can name those parts to the daemon by the rule it already has), or README line 55 and the sentence on `eidnara_reduce` (line 191) say that what a person types into the answer box can be dropped by the agent and is given back to no request of that session. And the answer of `eidnara_reduce` could name the tags it will not drop: it lists §9§ as queued and then refuses it.

**Limits.** The agent is scripted: the run shows what the product does with such a call, and not how often a model of a provider names the tag of a `question` result. One harness (Pi 1.x has no such tool). One window size. The rig and the records stand on `eid-outside/eid-1/outside-h378-usability` under `outside/h378/` (walks `walk-b.ts`, records `records/walk-b-reduce*`).

**Added 23:19 UTC, from two further walks** (`walk/walk-g.ts`, records `walk-g` and `walk-g-long`; default settings, `"permission": {"bash": "ask"}` as the person's own setting). The agent named three tags to `eidnara_reduce`: a comment on a line (§10§, a part of the person's message), a typed answer (§13§) and the line that the person typed at a refused permission (§16§, the text of a failed `bash` call; see `OUTSIDE-use-refusal-line-is-not-read`). The answer: `§19§ Queued: drop §10§, §13§, §16§. User text is not eligible for a drop.`; `/eidnara-status`: `Pending: 2 drops`. Occurrences of each marked word in the main model's request:

| request | galah-1007 (comment on a line) | wallaby-1013 (typed answer) | platypus-1014 (line at the refusal) |
|---|---|---|---|
| behind the call, and turns 1 to 6 | 1 | 1 | 1 |
| turns 7 and 8 | 1 | 0 | 1 |
| turn 9 | 1 | 0 | 0 |

So of three roads of a person's words the guard holds one: the comment stays until a fold takes its message, and the answer and the refusal's line are dropped. In these two runs the dropped call left with no placeholder: behind `§12§ Go on with cell c12 and ask me what you need.` stands `§14§ Noted.` alone (in the three runs of `walk-b` the call stayed, reduced, with `[dropped §12§]` as its result; both shapes at the default settings).

One thing softens it and one does not. A fold that came behind the drop still gave the summarizer the whole dropped text (`walk-g-long/summarizer-lines.txt`: `[12-13] A: «s6»TC: question; completed; bytes=175; output="User has answered your questions: 'What should I do before a merge?'='Always rebase onto the wallaby-1013 branch first.'. [...]"`), so with the campaign's summarizer script, which copies its input, the word stood in the request again from turn 13 on, inside `<session-history>`. Whether a model's summary gives the instruction back is the matter of the request `OUTSIDE-use-answer-is-a-tool-line-to-the-fold`: the summarizer has it as a tool's output. And between the drop and that fold (turns 7 to 12 here) the agent worked without it. After the edit `/eidnara-status` says `Pending: 1 drop, 35 tags` (`walk-g`, eight turns) and `Pending: 0 drops, 47 tags` (`walk-g-long`, fourteen turns) and names no tag and no text that left, so no surface tells the person which of their words the agent no longer has.

**Added 23:25 UTC.** A fifth run of `walk-b` at the defaults (`records/walk-b-reduce-search`) has the same figures (the answer out at turn 6, `[dropped §12§]` in its place), so the typed answer was dropped in 7 of 7 runs in which the agent named its tag. Behind the drop the agent of that run searched: `eidnara_search` with `What should I do before a merge? rebase branch` answered `Found 1 result` with `User stated: Always rebase onto the wallaby-1013 branch first.` So the rule can be had back from memory by a search that uses the right words; the request and the session's block do not hold it, and neither the placeholder nor the tool's description tells the agent that a dropped answer of the user is in memory.
