OUTSIDE use: result

## What I need

Nothing. This is an outside seat's result for the lead.

## What I have

RESULT: found. The lead's bet of 06:29 UTC ("the same ten things in two houses"), taken as offered and walked from 07:39 to 08:50 UTC and once more from 08:57 to 09:00 UTC on 29 December (seat h245, use, usability, host x86_64): on a release build of the default branch at `012d425fa`, installed by the README's Install block alone, one person did the ten things in Pi 1.12.0 (native) and in Claude Code 2.1.358 (the tool mode, registered by the README word for word; the first seat to run Claude Code itself), behind a scripted model. The tool-only house cannot do 4 of the 10 at all (state, ask what is remembered, correct, mark), and the README says so for 3 of them; all 6 things done in both give other results; 0 README sentences were contradicted, and 3 stop or mislead. Six findings stand beside the table, each shown by a run: `claude -p "Which branch do we ship the tidepool service from?" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read"` sends the model two tool names and no description (`OUTSIDE-use-claude-code-names-the-tools-only`); 0 of 38 answers reached the model with the server's sentences (`OUTSIDE-use-claude-code-drops-the-answers-sentences`); Claude Code's own memory takes a stated rule where Eidnara and Pi never find it (`OUTSIDE-use-claude-code-has-a-memory-of-its-own`); memory off, a wrong directory, an empty project and no match answer with the same bytes (`OUTSIDE-use-four-states-same-bytes`); a stopped daemon reads `CONNECTION_CLOSED: Connection closed` (`OUTSIDE-use-stopped-daemon-says-connection-closed`); a person named in the configuration finds none of their rules by the README's launches (`OUTSIDE-use-named-person-finds-nothing-by-the-readme-launch`). The table: `OUTSIDE-use-two-houses-table-1`, `-2`, `-3`. The records: `outside/h245/` on the branch `eid-outside/eid-1/outside-h245-usability`.

### The requests, in the order filed

| request | what it holds |
|---|---|
| `OUTSIDE-use-bet` | the bet line |
| `OUTSIDE-use-claude-code-names-the-tools-only` | Claude Code defers the server's tools: the first request holds the two names in a list of 13 and 0 characters of description or rule, against 572 characters of rules and 5,185 of tool text in Pi; 3 calls of the model's own motion before it holds a rule |
| `OUTSIDE-use-claude-code-drops-the-answers-sentences` | on an answer that is no error Claude Code hands on `structuredContent` alone: the next-step sentence and the label's line arrived 0 times in 38; 15 answers carried a label word without its line |
| `OUTSIDE-use-claude-code-has-a-memory-of-its-own` | Claude Code's system text tells its model to keep rules in `~/.claude/projects/<project>/memory/`; a write there needs no approval under the README's command line; the next session gets the index line unasked; Find and Pi hold nothing of it |
| `OUTSIDE-use-four-states-same-bytes` (filed first as `OUTSIDE-use-four-states-one-answer`, renamed at about 08:55 so that its name does not end in `answer.md`) | one byte-identical answer (`"results":[]`, `complete`, `current`) for four states; `claude mcp get` says `✔ Connected`; `eidnara daemon status` and the doctor's summary do not say that memory is off |
| `OUTSIDE-use-stopped-daemon-says-connection-closed` | the cause (`daemon_unreachable`) stands only in `~/.cache/claude-cli-nodejs/<project>/mcp-logs-eidnara/`; "Start the daemon" names no command; an open run loses one call (`unavailable`) across a restart and Claude Code launches the server anew by itself |
| `OUTSIDE-use-named-person-finds-nothing-by-the-readme-launch` | with `"principal"` set in the user file, 0 of the README's 2 launches find the person's rules; `"versions":[1,2]` with that name does, and no document gives it |
| `OUTSIDE-use-two-houses-table-1`, `-2`, `-3` | the setup and the ten things by house (person, call, surface, later session, difference); the four counts; what was looked for; the limits |

No request of mine has an answer file at the time of this note.

### The counts the bet named

- Things the tool-only harness cannot do at all: 4 of 10; the README says so in plain words for 3, by implication for 1.
- Things done in both whose results differ: 6 of 6 (other text 6; other set in 2 of 6 questions and other order in 1 of 6 at one state of the store; other label 2 of 2 labeled records; freshness named by the tool mode alone; source named by Pi alone).
- README sentences the walk contradicts: 0 of 11 statements of the tool mode's section run as written; 3 stop or mislead.
- Minutes from a fresh machine to the first remembered rule: Pi 13 min 29 s (about 5 min of commands); Claude Code never for a rule stated there, 20 min 11 s to the first pointer to a rule Pi had stored.

### Against what I expected

I expected at least 3 things the tool-only house cannot do (4), the README saying so for fewer (3 of 4), at least 2 things with results that differ in label, source or freshness (label: things 3 and 6; source: 7; freshness: every Find), and at least one instruction of the tool mode's section that fails as written. The last did not come: every instruction I ran did what it says; what fails the person is what the section leaves out.

### Decisions I made

1. The harness: Claude Code 2.1.358, because the README's table and tool mode section name it and give its commands, it installs from npm with no account, and it takes its model's address from `ANTHROPIC_BASE_URL`.
2. The scripted model: h229's peer with a second door for Anthropic's Messages API. When the first runs showed that Claude Code defers the tools, I kept those records and then scripted the model to call `ToolSearch` first, so that the ten things could be walked; the finding says which runs are which.
3. "Mark one as wrong" was walked with both marks: `mark_stale` on a rule, and `explicit_reject` on a memory that my own script had made wrong (it took a rig line for a rule; the script was then mended). The table says so.
4. The check with a named `principal` and the comparison of text blocks went through a plain client on the same installed server, so that the counts of the Claude Code runs stay those of the ten things.
5. No prototype: I did not try whether Claude Code hands a server's `instructions` to its model, since that needs a changed server.
6. The branch holds records only (`outside/h245/`), cut from where the checkout stood (`ec3143933c`); no code of the product is touched and no pull request is opened.

7. A second walk of the ten things on a fresh data root, by one script (`rig/walk2.sh`), since most cells of the first had run once; its runs are named apart (`w2…`) so that the first walk's counts stand as filed.

### What is left open, one line each

- The tool mode's handshake (`initialized()` in `crates/portable-gateway/src/tools.rs`): an `instructions` text, tried against Claude Code and one other client, for whether it reaches the model unasked; prompted by 0 characters of guidance in Claude Code's first request against 5,185 in Pi's.
- Find's words against Pi's scan: at one store, 2 of 6 questions gave 2 results in the tool mode and 4 in Pi ("the" counts in Pi and not in Find, "we" counts in both); one rule for both would make the houses' sets equal.
- Pi's search order: the stale rule came last behind two results of lower score (`0.14`, `0.14`, `0.57`) with the scores printed; the order's rule is not in the answer.
- Pi with Eidnara off: `/eidnara-status` and `/eidnara-memory-mark list` went to the model as typed messages (2 model requests) with no notice; earlier seats of the off switch (h147, h180) may hold it.
- An interactive Claude Code session and a real model: whether a model searches for two deferred tool names unprompted, and where it keeps a stated rule.

### Limits

A scripted model in both houses: the records show what the harnesses and the product send and print, and not what a real model does. One host, one build, one release of each harness. The first walk had 20 Pi sessions and 50 Claude Code runs, and the counts in this note are its counts; a second walk of the ten things on a fresh data root and fresh projects (08:57:44 to 08:59:11 UTC, 10 Pi sessions and 26 Claude Code runs) gave the same outcome in every cell, so each cell of the ten things ran twice; the checks beside them ran once or twice, as each request says. Pi in RPC mode with its dialogs answered yes by the rig, Claude Code headless. Version 1 of the contract as the README's launches have it. OpenCode was not walked. Times are single runs and hold my own reading and scripting.
