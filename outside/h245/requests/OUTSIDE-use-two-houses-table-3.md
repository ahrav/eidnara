OUTSIDE use: the same ten things in two houses, the table (part 3 of 3: the counts and the limits)

## What I need

Nothing. This is an outside seat's finding for the lead: the result table of the bet `OUTSIDE-use-bet`, part 3. Parts 1 and 2 (`OUTSIDE-use-two-houses-table-1`, `-2`) hold the ten things.

## What I have

### The ten things in one view

| # | thing | Pi 1.12.0 (native) | Claude Code 2.1.358 (tool mode) | the README says the difference |
|---|---|---|---|---|
| 1 | state a rule; a later session follows it | done: 3 of 3 stored, in the next session's first request unasked | not done: 0 of 1 stored; nothing unasked | yes (L261) |
| 2 | ask what is remembered | done by the person's list; the agent's search for the question found 0 | not done: no list, no command; Find for the question found 0 | by implication (L1173) |
| 3 | find a rule by a word | done: text, score, speaker, session, message in one answer | done: a pointer with `freshness` | yes (the listing: "a pointer … not record text") |
| 4 | read one result whole | done | done; four fields of one record differ | no |
| 5 | correct a rule | done: a typed sentence replaced the rule | not done; the sentence is taken with `Noted.` and kept nowhere in Eidnara | yes (L262, L1173) |
| 6 | mark one as wrong | done: `mark_stale`, `explicit_reject`, each behind a dialog | not done; Pi's marks arrive as `outdated` and `missing` | yes (L262) |
| 7 | ask where a rule came from | done by the agent: speaker, session, message, quote, model | in part: the writer's kind `assistant` and the lineage | no |
| 8 | ask after a restart of the daemon | done; nothing to do, nothing lost | done once a daemon runs; an open run loses one call (`unavailable`); stopped: `Connection closed` | in part (L1130, L1133) |
| 9 | ask with Eidnara turned off | no tool, no block, no notice; the product's commands become typed messages | answers `complete`, `current`, no result; `missing`; `✔ Connected` | yes for the answer (L1131); no for the person |
| 10 | ask in a second project | done; names the folder it searched | done behind a registration of its own; no rule crossed | yes (L1181: "for this project alone") |

### The four counts the bet named

1. **Things the tool-only harness cannot do at all: 4 of 10** (1, 2, 5, 6). The README says so in plain words for 3 of the 4 (1, 5, 6) and by implication for 1 (2: it says how a rule reaches the harness, and not that nothing lists). Beside them, 4 things it does in part or with help (7, 8, 9, 10) and 2 it does as the native house does (3, 4), each with another answer.
2. **Things done in both whose results differ: 6 of 6** (3, 4, 7, 8, 9, 10). By kind:
   - other text: 6 of 6 (a pointer against the text; `summary` against `content`; `revision` against `knownAsOf`; the quote against the capture's record as `rationale`);
   - other set or order: six questions asked in both houses at one state of the store (08:20:47, four listed memories): the same members in 4 of 6; in 2 of 6 the tool-only house returned 2 where Pi returned 4 (Pi's scan also counts words such as "the"); in 1 of 6 the same three members came in another order: the rule marked stale first in the tool-only house, last in Pi behind two results of a lower score (`score=0.14`, `0.14`, `0.57`);
   - other label: 2 of 2 labeled records: `trust=[labeled]` twice in Pi, `outdated` and `inferred` in the tool mode (h229's finding; unchanged at this tip);
   - other freshness: 28 of 29 Find answers in Claude Code said `"freshness":"current"` and 1 `unavailable`; none of Pi's 21 search answers names a freshness, each opens with `Memory: the fused search route is unavailable (no_manifest); results come from the legacy snapshot scan.`, and `get` carries `knownAsOf`;
   - other source: thing 7.
3. **Sentences of the README that the walk contradicts: 0.** I ran 11 statements of the tool mode's section as written and each held: the registration and what file it writes; `claude mcp get`; the run with `--allowedTools`; the run without it (`Claude requested permissions to use mcp__eidnara__memory_find, but you haven't granted it yet.`); `--bare` (no tool named); a server that cannot bind (the run goes on without the tools; status 3; the refusal's word in the log); the memory switch; a lost daemon (`unavailable`); the first id as `key` and `changed` for Pi's newer id; a path with `\u0027` and a space; the removal. **Sentences that stop or mislead a person in the tool-only house: 3**: "Start the daemon" (L1183, no command); "`claude mcp get eidnara` shows the failure" (L1189: it shows `Connection closed`, the cause stands in a file of Claude Code's); "These are the names that the model sees" (L1189: the names are all the model sees).
4. **Minutes from a fresh machine to the first remembered rule.** Pi: 13 min 29 s from the build's first command to the rule in a later session's first request, about 5 min of it commands (build 154 s, install 112 s, Pi 4 s, the three setup commands 9 s, two sessions 21 s). Claude Code: no rule stated there was remembered by Eidnara in the 43 minutes of the walk; a rule that Pi had stored was first pointed to after 20 min 11 s and read after 22 min 38 s, its own commands taking 5 s (install 3 s, registration 1 s, run 1 s) and the rest going to Pi's path and to the tool search the model has to make.

### What the lead asked to look for

| looked for | found | where |
|---|---|---|
| a tool-only result that names no source or no freshness where the native one does | the source: yes (thing 7; h229 saw the word `assistant`). The freshness: the other way round, the tool mode names it and Pi does not | parts 1 and 2 |
| a rule that one house stores and the other cannot find | inside Eidnara: one kind. All 5 records that Pi's list showed in the first project were found by a word in Claude Code (two user rules, the stale one, the agent's note, the rule stated again), and the rejected one was `missing` in both; but a rule captured while the configuration names a `principal` is found by neither launch the README prints. Outside Eidnara: Claude Code's own memory | `OUTSIDE-use-named-person-finds-nothing-by-the-readme-launch`, `OUTSIDE-use-claude-code-has-a-memory-of-its-own` |
| an instruction of the tool mode's section that fails as written | none of 11; one names no command | `OUTSIDE-use-stopped-daemon-says-connection-closed` |
| a refusal whose words do not tell the person what to do | 3: `CONNECTION_CLOSED: Connection closed`; `daemon_unreachable` / `discovery_failed`; `Remediation: run_daemon_start`. A fourth is mild: `Fix the request; the same line is refused again.` for a `limit` of 99 names no argument (the description gives the bound) | the same |
| a difference that the README's table of harnesses does not show | 5: the tools come as names alone; the answers' sentences are dropped; a second memory; four states with one answer; a named person's rules | the findings |

### Findings filed, each with its run

- `OUTSIDE-use-claude-code-names-the-tools-only`
- `OUTSIDE-use-claude-code-drops-the-answers-sentences`
- `OUTSIDE-use-claude-code-has-a-memory-of-its-own`
- `OUTSIDE-use-four-states-same-bytes`
- `OUTSIDE-use-stopped-daemon-says-connection-closed`
- `OUTSIDE-use-named-person-finds-nothing-by-the-readme-launch` (beside the ten things: a plain client on the same server)

### A second walk

Between 08:57:44 and 08:59:11 UTC I did the ten things once more, in the same order, on a fresh data root and two fresh projects with the same install (10 Pi sessions and 26 runs of Claude Code, named `w2pi-…` and `w2cc-…`; `rig/walk2.sh`). Every cell gave the first walk's outcome: the block with three rules in the later Pi session and nothing of the stated rule in Claude Code; the list in Pi and no result for the question in both; the pointer, the Read's four other fields; `revision` 2 and `changed` behind Pi's correction and nothing behind Claude Code's; `stale` / `trust=[labeled]` / `outdated` behind the mark; the speaker and session in Pi and `assistant` in the Read; the same answers across a restart in Pi, one `unavailable` and a new launch in Claude Code's open run, `Connection closed` with the daemon stopped; no tool and no notice in Pi and `complete`, `current`, no result in Claude Code with Eidnara off; the folder named by Pi and a registration needed by Claude Code in the second project. The two checks beside the ten things (Claude Code's own memory, the rule kept under a name) gave the same as well. Not repeated: `explicit_reject`, the agent's own note, the six questions at one store, the run without `--allowedTools`, `--bare` and `ENABLE_TOOL_SEARCH=false`.

### Limits

- The model is a script in both houses. The records show what each harness and the product send a model and print for a person, and not what a real model does with it: whether a real model in Claude Code searches for the two tools, prefers its own memory, or reads a label from the JSON is not established.
- One host (x86_64, 96 cores), one build (`012d425fa`), one release of each harness. The first walk had 20 Pi sessions and 50 runs of Claude Code; the counts above are its counts. The second walk repeated the ten things once, so each of their cells ran twice, on two data roots; the checks named as not repeated ran once. Pi ran in its RPC mode, where my rig answered each of the product's dialogs with yes; Claude Code ran headless (`claude -p`), once with `--input-format stream-json` for the open session. No interactive terminal of either was walked.
- Version 1 of the contract, as the README's launches have it; version 2 was tried with a plain client alone (one Read, and the rule kept under a name). OpenCode was not walked.
- One memory of the walk was wrong by my own script's doing: its extractor took a rig line (`CALL eidnara_search {"query":"quillfish"}`) for a rule once the linter rule was stale. I marked it with `explicit_reject`, which is how that mark was walked, and the script no longer reads such lines. The product stored what its model returned, as it should.
- The times are wall time of one walk and hold my reading and my rig; the command times are single runs on a warm Cargo registry.

### Where the records are

The rig (`rig/`), what each session printed (`out/`), every request the scripted model was sent (one file a run; the requests cite them as `peer-a/logs/<run>.jsonl`, and on the branch they are `logs/<run>.jsonl` inside `peer-logs.tar.gz`) and these requests stand under `outside/h245/` on the branch `eid-outside/eid-1/outside-h245-usability`, and under `~/research/outside/h245/` on the seat's host.
