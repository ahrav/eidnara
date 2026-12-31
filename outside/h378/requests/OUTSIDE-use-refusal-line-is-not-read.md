OUTSIDE use: the line a person types when they refuse a tool call is read as a tool's error alone, though the README says that a typed answer counts as their words

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

**Read with `OUTSIDE-use-the-record-knew` (added 00:30 UTC on 31 December):** D35 of `docs/DECISIONS.md` names what is left of this as a known limit ("The text a user writes when they reject a permission in a subagent reaches no event and stays out"). **Corrected 00:17 UTC on 31 December by `OUTSIDE-use-refusal-line-correction`.** The drawn terminal of OpenCode 1.19.6 takes no typed line behind `Reject` in a session of the person's own: the question closes, and a line typed next is an ordinary message, which memory reads. It takes the line for a subagent's refused call. So what follows holds for a subagent's call at the terminal (as far as memory goes, 1 run) and for a client that sends a line with the refusal, and not for the person's own session at the terminal; the sentence below about what OpenCode asks behind `Reject` was read from the binary's strings and is wrong for that session.

Seat h378 (use, usability; O5.3). Build: `origin/main` at `7230f256684e4a1f01f15a846439f82458538857`, made and installed by the README's Install steps, OpenCode 1.19.6, x86_64, the campaign's scripted provider (no request left the machine for a model).

**The sentence of the documents, and the place where a person's reading of it parts from the build.** README lines 14-15: "In OpenCode, an answer that you type when the agent asks you something and a comment that you write on a line count as your words too; an option that you choose does not." OpenCode puts a second question to a person on the agent's behalf: "Permission required", with `Allow once`, `Allow always` and `Reject`; behind `Reject` it asks "Reject permission" / "Tell OpenCode what to do differently" and takes a typed line (the three strings stand in the binary of OpenCode 1.19.6 that the worker holds; I did not draw the terminal, I answered as its clients do, `POST /permission/<id>/reply` with `{"reply":"reject","message":"..."}`). That line is the most direct instruction a person gives an agent in OpenCode: it says what to do in place of the refused call. The build reads it for memory nowhere, and gives it to a fold as the output of a failed tool call. The README names the `question` tool nowhere in lines 14-15, so nothing tells the person that one answer box counts and the other does not.

**The walk** (`walk/walk-d.ts`; `"permission": {"bash": "ask"}` in the person's `opencode.json`, every setting of Eidnara at its default but the summarizer's model):

1. the person types `Always run the quokka-1001 suite before a commit.` as a message of its own (the control);
2. "Go on with cell d1: tidy the project."; the agent calls `bash` with `rm -f package-lock.json`; OpenCode asks (`shown.json`: `"permission":"bash","patterns":["rm -f package-lock.json"]`); the person refuses and types `Always keep the platypus-1014 lockfile.`
3. a second call, allowed once; six short turns; `/eidnara-wrapup 2`; then a new session of the same project.

**What I saw, word for word.** The tool part in OpenCode's session (`session-messages.json`), status `error`:

    The user rejected permission to use this specific tool call with the following feedback: Always keep the platypus-1014 lockfile.

The requests of the reader of memory (`capture-requests.txt`), the one of that turn:

    "messages":[{"id":"source_1","role":"assistant","text":"Noted."}]

and the one ahead of it holds the typed message and the prompt of the turn. The typed line of the refusal is in none of them. The fold's transcript (`summarizer-lines.txt`):

    [3] U: «s3»Always run the quokka-1001 suite before a commit.
    [6-7] A: «s6»TC: Remove the lockfile; error; bytes=128; output="The user rejected permission to use this specific tool call with the following feedback: Always keep the platypus-1014 lockfile." / «s7»Noted.

**The counts** (`table.json`; the same in 2 of 2 runs, `records/walk-d`, `records/walk-d-run2`):

| the person's line | occurrences in the requests of the reader of memory | `/eidnara-memory-mark list` | block of the next session | block of the same session behind the fold |
|---|---|---|---|---|
| `quokka-1001`, typed as a message | 3 | 1 | 1 | 1 |
| `platypus-1014`, typed at the refused permission | 0 | 0 | 0 | 0 |

So the next session knows nothing of the rule, and the same session keeps it behind a fold only as far as a summarizer repeats the output of a failed call (its prompt: "`output`, `head`, and `tail` are text the tool printed [...] do not copy them verbatim"). By the request `OUTSIDE-use-answer-dropped-as-tool-output` the agent can also drop that result with `eidnara_reduce`; I did not run that for this cell.

**For the statement.** A user instruction stays distinct from untrusted tool output: here the instruction is a tool's error text and nothing else, on every road of the product. It is the opposite fault to keeping a tool's text as the user's: the user's text is kept as a tool's, and so not kept.

**Where in the code.** `openCodeQuestionAnswers` in `packages/opencode-plugin/src/shared/memory-capture.ts` reads a completed part of the tool `question` alone; `docs/host-wire-protocol.md` (the section on what memory capture is offered): "Reasoning, tool output, and synthetic summaries are excluded, except the typed answers of OpenCode's `question` tool and the comment of an OpenCode line-comment part."

**What I would change.** Either read the feedback of a refused permission as the user's words, by the same means as a typed answer (the part's error text has one fixed form in OpenCode 1.19.6, `The user rejected permission to use this specific tool call with the following feedback: ` and then the line; where a plugin or the host's cap changed it, offer nothing, as the rule for `question` has it), and give it the user's tag in the fold's transcript; or say in README line 14 which question is meant: "an answer that you type into the `question` tool's box", and that a line typed at a refused permission is not read for memory: type it as a message of its own.

**Limits.** Scripted provider: what a model does with the refusal's text in its own turn is not shown, and it does see that text in the turn. OpenCode alone; Pi has no such dialog of its own. The terminal's words for the refusal were read from the binary's strings and not from a drawn screen. The rig and the records stand on `eid-outside/eid-1/outside-h378-usability` under `outside/h378/`.

**Added 00:00 UTC on 31 December: what the first of the two changes would cost, and the walk at the newer tip.** OpenCode's part for a refused permission holds the sentence and nothing that says where it came from (`records/walk-d/session-messages.json`: `"state":{"status":"error","input":{...},"error":"The user rejected permission to use this specific tool call with the following feedback: Always keep the platypus-1014 lockfile.","time":{...}}`). A tool of a plugin or of a tool server that fails with the same sentence makes the same part. So reading the feedback as the user's words would rest on a text's form alone, where the `question` tool's answers rest on the tool's name and its `metadata.answers`: it would open the other direction of the statement (a tool's text kept as a user's instruction). That speaks for the second change, the README's sentence, unless OpenCode marks the part. The walk at `origin/main` `f33db02f65` (the tip of 23:51 UTC) shows the same figures: 0 in the requests of the reader of memory, 0 in the list, 0 in the next block (`records/tip2-walk-d`); and with fourteen turns the agent's `eidnara_reduce` dropped the line at turn 9 in 3 of 3 runs (`walk-g-long`, `tip2-walk-g-long`, `proto-walk-g-long`).
