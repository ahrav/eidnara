OUTSIDE use: result table, part 2 of 2: the statement's cells by harness, the cases in which it was not met, the README's sentences, and the seat's requests

## What I need

Nothing. This is an outside seat's result table for the lead; the result note `OUTSIDE-use-result` names it. Part 1 (`OUTSIDE-use-result-table-1`) holds the walk step by step and what was built and run.

## What I have

Seat h425 (use, usability; O5.2: "automatic capture, context selection, summarization and history edits are each offered on their own where the host supports them, and a harness with tool access alone still gets retrieval and explicit memory"). The target was the second clause in harnesses that the README does not name. The harnesses: **CC** Claude Code 2.1.358 (the README's, the control), **CX** Codex CLI 0.180.0, **GM** Gemini CLI 0.74.1, **OC** OpenCode 1.19.6 without the plugin, **QW** Qwen Code 0.35.1. Build `0826bd0a30d993465cb880482994c2e49a7394cc`, host x86_64, one headless run a cell behind a scripted model.

**The statement, cell by cell, for a harness with tool access alone.**

| what the statement names | CC | CX | GM | OC | QW | where it is shown |
|---|---|---|---|---|---|---|
| retrieval: a stored record found and read through the two tools | yes | yes | yes, after five commands of the person's own finding | yes | yes, after three | part 1 |
| the retrieval is of the project the person works in, with the registration the harness's own command makes | yes (`--scope local`) | no: in a second project the first project's rule, and none of its own | no (`--scope user`); yes with a file in the checkout | no (the home's file); yes with a file in the checkout | no | `OUTSIDE-use-one-registration-every-project` |
| the model is handed what the README says a call returns (the answer, what to do next, the label's line) | the answer alone, but at a refusal | the answer alone, at a refusal too | all | all | all, the answer twice | `OUTSIDE-use-structured-answer-alone-by-harness` |
| a Read of a record of 16,000 bytes reaches the model whole | yes | no: 1,668 of 2,282 words | yes | yes | no: 278 of 2,282 words, no label | `OUTSIDE-use-long-record-read-by-harness` |
| a Read of a record of 60,000 bytes reaches the model whole | no: 278 of 8,568 words, no label | no: 1,668 words | yes | no: 0 words, no label | no: 278 words, no label | the same |
| the person is told when a run goes on without the two tools | no (the check tells) | no, and no check tells | "MCP issues detected"; nothing where the tools are withheld for want of a permission | no (the check tells) | yes, a warning | `OUTSIDE-use-run-without-the-two-tools-says-nothing` |
| explicit memory: a tool that stores, corrects or retires | none | none | none | none | none | the listing: two tools, both with `readOnlyHint`; a prompt to remember gave `NO_WRITE_TOOL … writers=none` in CX, GM and OC |
| context selection: a rule given unasked | 0 bytes | 0 bytes | 0 bytes | 0 bytes | 0 bytes | the answer to `initialize` holds no `instructions` |
| the host supports it: an `instructions` member of the handshake reaches the first request | yes, 4,096 characters | yes, 20,000 bytes uncut | yes, uncut | yes, uncut | yes, uncut | `OUTSIDE-use-handshake-instructions-in-three-more-hosts` |
| automatic capture, summarization, history edits | none (README: "the tool mode serves tool access alone") | none | none | none | none | not run: the tool mode has no part that could be switched; whether each host has a place for them (hooks) was seat h374's question for CC and is open for the others |

**The cases in which the statement was not met.**

1. Explicit memory in a harness with tool access alone: 0 of 5 harnesses. The README says so ("Explicit memory waits for the contract's writes") and sends the person to Pi or OpenCode on the same project; the open branch `eid/eid-1/2079-gateway-serves-write` is the ticket's and no target of mine.
2. Retrieval "of the project": in CX, GM, OC and QW with the registration that the harness's own command makes, a person in a second project is served the first project's rules and none of the second's, with `complete` and no word (4 of 4 harnesses; the README's rule "for this project alone" has a counterpart in none of them, nor in Copilot CLI 1.0.129 by its registration).
3. Retrieval that the person is not told is missing: CX with a launch that cannot bind or comes up after 3 s (0 words anywhere); GM's default headless run (0 of 2 tools, exit 0); OC and CC with the daemon stopped (the run says nothing; the check does).
4. Retrieval refused through no fault of the model's: GM, where the harness adds `wait_for_previous` to each tool and the tool mode refuses a call that carries it (`OUTSIDE-use-gemini-own-argument-refused`).
5. Retrieval of a long record: whole in 3 of 5 harnesses at 16,000 bytes and 1 of 5 at 60,000, the label's caution cut away in 1 and 3 of 5.
6. Context selection where the host supports it: 0 bytes in 5 of 5, each of which hands on a handshake's `instructions`.
7. A client that keeps to the offered revision: the protocol's own client library of three earlier releases ends the connection (`OUTSIDE-use-earlier-revision-answered-with-another`); no harness on this host did.

**The README's sentences.** No sentence of the README or of `docs/DECISIONS.md` was contradicted by a run: each sentence of "In Claude Code" that I ran held in Claude Code 2.1.358 (the registration, `claude mcp get`, the two names, the denial without `--allowedTools`, the run that goes on without the two tools, the file for a result over 50,000 characters, `server/discover` ahead of `initialize`). What the runs show is that the section's general bullets do not carry a person in another harness, at four places: "put the line in your own configuration of the harness" beside "for this project alone" (no such place in four harnesses); "a client decides which blocks its model is given" (two of five hand on none of the blocks, and nothing says which); "its log on standard error names the refusal's word" (one harness of five shows that line, and only in its check); and "the check is the launch" (true in all, and nothing says that a launch which binds waits on its input, so that the check is `… < /dev/null`).

**The seat's requests**, each a finding with its commands, its output word for word and its counts:

| request | in one line |
|---|---|
| `OUTSIDE-use-one-registration-every-project` | CX and GM have no registration "for this project alone"; the one their commands make serves alpha's rule in beta (1 of 1) and not beta's own (0 of 1); a wrapper of 9 lines that names the server's working directory gives 8 of 8 cells right |
| `OUTSIDE-use-codex-structured-answer-alone`, completed by `OUTSIDE-use-structured-answer-alone-by-harness` | of the Find's 387 bytes of sentences CC and CX hand their model 0, GM, OC and QW all; CX drops the refusal's sentence too; without `structuredContent` all reach the model in CC and CX |
| `OUTSIDE-use-long-record-read-by-harness` | a Read whole in 5, 3, 3 and 1 of 5 harnesses at 8,000, 16,000, 30,000 and 60,000 bytes; the label gone in 0, 1, 1 and 3 |
| `OUTSIDE-use-labels-first-run` | the labels' lines first and no `structuredContent`: the caution in the model's request in 10 of 10 cells, against 3 of 10; the second alone 5 of 10 |
| `OUTSIDE-use-gemini-own-argument-refused` | GM 0.74.1 adds `wait_for_previous` to each tool and tells its model when it MUST set it; the tool mode refuses the call, 1 of 1 through the harness and 2 of 2 asked directly |
| `OUTSIDE-use-run-without-the-two-tools-says-nothing` | CX: a launch that cannot bind or is up after 3 s leaves 0 words in the run, under `--json` and in both checks; `required = true` makes it wait and say; GM: "MCP issues detected", no cause; a refusal inside the handshake was shown by 0 of 2 |
| `OUTSIDE-use-earlier-revision-answered-with-another` | every offer is answered `2025-11-25`; the protocol's client library 1.0.4, 1.12.0 and 1.17.5 ends the connection; with the offer answered (the branch's prototype, 14 lines) 3 of 3 connect; 9 of 9 harness releases went on as it is |
| `OUTSIDE-use-handshake-instructions-in-three-more-hosts` | CX, GM and QW hand a handshake's `instructions` to the first request, 20,000 bytes uncut; with h352's two, 5 of 5 |

**What I tried that failed or that I left.** A launch that answers `initialize` with an error naming `daemon_unreachable`: shown by 0 of 2 harnesses, so no cure. Copilot CLI starts no turn without a sign-in, so it stands in part 1 by its registration alone. The README's way to explicit memory for such a person, a memory added in Pi or OpenCode on the same project, I did not walk (seats h190, h173 and h225 walked it with Claude Code; the records here were seeded). I saw only after my first request that seat h245 had found Claude Code's row of the structured answer on 29 December; the second request says so.

**Limits of the whole.** The model is a script: every cell says what a harness hands a model or tells a person, none what a real model then does. Headless runs alone; no interactive screen of any harness was seen. One run a cell; the request logs are exact, and the wall times that I state are single runs, but for the 0.4 s of Codex with the launch as it is (three runs, 0.38 to 0.43 s). One build, one host, harness releases as the registry gave them on 31 December 2026; a harness installed earlier holds older parts than the same release installed today. The scripted model's request logs hold each harness's own prompt and stay under `~/research/outside/` on this host; the branch holds what they show of Eidnara (`outside/h425/digest/`).
