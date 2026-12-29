OUTSIDE use: the table of wish by capability, part 1 of 2 (how the walk was made, the settings, the table, the counts)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h252 (use, usability), the lead's bet of 08:04 UTC taken as offered: one person with Pi and one with OpenCode who wants exactly one of five things and sets, by the README alone, what the README names for it. Part 2, `OUTSIDE-use-table-2`, holds the evidence by source (the requests' bytes, the store's files, the product's own model calls, the status and the list), the limits and the decisions. The findings are requests of their own: `OUTSIDE-use-opencode-status-memory-off`, `OUTSIDE-use-memory-off-tools-and-guidance-stay`, `OUTSIDE-use-capture-off-no-road-to-correct`, `OUTSIDE-use-read-only-memory-by-guesses`, `OUTSIDE-use-fold-without-capture`, `OUTSIDE-use-what-waits-behind-a-switch`.

### How the walk was made

- **Build.** The default branch at `dceebcec97de25a949d39855d0e9d3b3b5ceecbc` (read 09:07 UTC, 29 December), a fresh clone, the README's Install block as written (payload manifest SHA-256 `fb04026e3019…`, `eidnara-host` SHA-256 `3809e774ab0c…`), the README's `package.json`, `npm install`. Host x86_64 (`uname -m`), Rust 1.98.1, Bun 1.3.14, Node.js 24.24.0. Pi 1.12.0 and OpenCode 1.19.6 under a `HOME` of the seat's own; `pi install`, `eidnara doctor --harness pi --force`, `eidnara setup --harness pi` (Yes; `Choose a summarizer model`; pasted blocks No; context_researcher No) and `eidnara setup --harness opencode`. The user file behind setup: `{"history_summarizer":{"model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"},"memory":{"pasted_text":{"enabled":false}},"context_researcher":{"disable":true}}`.
- **Rig.** Seat h229's (branch `eid-outside/eid-1/outside-h229-usability`, `outside/h229/rig`): a scripted model that answers Bedrock's `converse-stream` under Bedrock's host name behind a CONNECT proxy and writes every request to a file; Pi over `pi --mode rpc`, OpenCode over `opencode serve` and its HTTP interface (no terminal). My changes: the extractor names every whole typed sentence that holds "always" or "never" and names a stored rule of the same topic under `replaces`; the summarizer writes one short segment for five messages from the first 60 characters of each; a typed line `CALL <tool> <json>` gets that tool call, with a word between `@` signs written backwards so that the tool's content was never typed.
- **The day**, twenty turns (twenty-one in OpenCode, twenty-two where nothing folds): session 1, `Hello.`; two typed rules; `eidnara_memory` create; `eidnara_search`; a third typed rule; a second create; a revise of the first by the tool; a typed correction of rule 1; an `eidnara_note` write. Session 3, a fourth typed rule, turns of 80 KB until a summary stands in a request and one more (eight at most), a fifth typed rule. Session 2, the next morning, `Good morning.` and the question "Which branch do we deploy from?", which the scripted agent searches for where it has the tool. `/eidnara-memory-mark list` and `/eidnara-status` at the sessions' ends, `eidnara daemon status` and `eidnara doctor` behind them.
- **Cells.** A data root, a configuration home and a repository each; 12 cells of the day (as shipped and the five wishes, two harnesses), each run twice, and 52 records beside them on the same or on fresh roots, 20 of them made twice (98 records in all) (8 further shipped days and 44 runs of steps: a second day on a root with memory, the key taken out again, the switch set in an open session, the project's file, messages that wait, a summarizer that quotes nothing). The two harnesses did the same in every cell but where a row says otherwise.

### What the README names for each wish

| wish | what the person sets by the README | what the README names nothing for |
|---|---|---|
| 1. the agent may search and read memory, and nothing is ever written | `memory.auto_capture: false` (L1477, L1551) | the agent's `eidnara_memory` and `eidnara_note`; that the fold stores what is typed is said (L1571) and no key ends it but `compaction.enabled` |
| 2. rules by the explicit road alone; nothing I type is read for memory by itself | `memory.auto_capture: false` | nothing; the same file as wish 1 |
| 3. my typed rules are captured, and the agent has no memory tool | nothing to set (the defaults) | taking `eidnara_memory` and `eidnara_search` from the agent |
| 4. the product folds my history, and keeps no memory | `memory.enabled: false` (L1476) | nothing |
| 5. everything on but the fold | `compaction.enabled: false` (L147, L1481) | nothing of Eidnara's; in OpenCode its own `compaction.auto`, which setup had set to `false` |

Where the README names nothing I took the harness's own switch, as a person would guess: `pi --exclude-tools <names>` (from `pi --help`) and `"tools": {"<name>": false}` in `opencode.jsonc`. Both harnesses honored it in every cell.

### The table (what the run showed; "wanted" in brackets where the run parts from it)

| wish and settings | search and read (`eidnara_search`, the block) | the agent's writes (`eidnara_memory`, `eidnara_note`) | automatic capture | the fold |
|---|---|---|---|---|
| as shipped | on: the tool listed; search 1 found the tool's sentence, search 2 the corrected rule; the next session's block held 5 of 5 typed rules | on in part: 2 creates and the revise `applied`, `served: search_only`, in no block; the note `Saved session note #1.`, read by its own session alone | on: 26 (Pi) and 31 (OpenCode) requests to the extractor; the correction replaced rule 1 | on: 4 and 3 requests to the summarizer; a summary in the request from long turn 5 (Pi), 6 (OpenCode) |
| 1, README's key and the tool taken out at the harness | on: search listed and answers (on a root with a day's memory: the block's 5 rules and `… plovdiv.`) | off for `eidnara_memory` (in no request); **on for the note** [wanted off] | off: 0 requests | **on** [nothing was to be written]: 4 and 3 summaries made and stored, each typed message stored with the history |
| 1, with `compaction.enabled: false` and the note taken out as well | on | off | off | off: nothing of the day's typed words in any file |
| 2, `memory.auto_capture: false` | on | on in part: creates and revise `applied`, found by a later session's search; **never in a block, and a rule that capture stored before takes no revise** | off: 0 requests; **what was typed before and still waited is read once the key is out** | on; what is typed goes to the summarizer and into the stored history [the person's words were "nothing I type is read … by itself"] |
| 3, defaults and both tools taken out at the harness | off for the search, as wanted; the block on (5 of 5 rules) | off for `eidnara_memory`; the note stays | on: 20 and 29 requests; 5 of 5 rules in the next block | on; **the folded history can no longer be looked up** (the README's road to it is `eidnara_search`) |
| 4, `memory.enabled: false` | off: the block gone, both tools answer `Error: Memory is disabled by configuration …`; **both still listed in every request**; behind a fold the search adds the session's summaries | off: 3 of 3 calls refused; the note still saved | off: 0 requests | on: 4 and 3 summaries; **a rule of the session stands behind the fold only where the summary holds it** |
| 5, `compaction.enabled: false` | on (5 of 5 rules in the next block) | on in part, as shipped | on: 28 and 30 requests | off: 0 requests to the summarizer in 8 long turns; `eidnara_reduce` leaves the tool list; in OpenCode nobody compacts (seat h229's finding) |

### The counts, for each wish (both harnesses alike but where said)

| wish | happened though the person turned it off | did not happen though it was left on | settings the person had to guess | surfaces that said "on", or nothing, of a thing that was off |
|---|---|---|---|---|
| 1 | 3 kinds behind the README's key and the guessed switch: the note written, 4 or 3 summaries made and stored, the five typed rules stored with the history; 5 kinds behind the README's key alone (also 2 creates and the revise) | 0 | 3: the switch for `eidnara_memory`, the one for `eidnara_note`, and that the fold must go | 1 in OpenCode: the system prompt's section still tells the agent to save with `eidnara_memory` (13 mentions, 16 of 17 whole requests); 0 in Pi |
| 2 | 2: typed text sent to the summarizer and stored (4 or 3 calls); messages typed before the switch that waited are read once it is out (8 stored, 3 of 3 rules; the status says so) | 3: a rule written by the explicit road is in no later block (0 of 2 sessions); a rule that capture stored before takes no correction by that road (refused) nor by a typed sentence (0 requests); a rule of the session behind a fold where the summary holds none (0 of 8 and 6 requests) | 0 | 1: the tool's refusal names "state the new rule in a message as a plain sentence" as a way while capture is off |
| 3 | 1: `eidnara_note` still listed and writing | 2: the lookup of folded history; the agent's answer to a question in a later session (no search, `Noted.`) | 1 (two tools, another name of the switch in each harness) | 1 in OpenCode: the section names `eidnara_memory` 13 and `eidnara_search` 12 times while neither is listed |
| 4 | 4: both memory tools listed (53 of 53 requests) with OpenCode's 9,152 characters on saving to memory; in Pi a search hint "Your memory may contain …" in 5 requests; typed rules stored and summarized (the rule's word 33 to 42 times in `store.db`); 8 waiting messages kept and read when the key came out | 1: the session's own rule behind a fold (0 of 8 and 6 requests where the summary quotes nothing; 8 and 6 as shipped) | 0 | 2: OpenCode's `/eidnara-status` says of memory only "Automatic capture is off" (3 of 3; Pi names `memory.enabled`); Pi's status of a session that was open when the key was set reads `- Memories: 0` |
| 5 | 0 | 1: `eidnara_reduce` goes with the fold; in OpenCode the session then has no compaction at all until `compaction.auto` is set back | 1 in OpenCode (its own `compaction.auto`; `eidnara doctor` warns `No compaction manager is active`); 0 in Pi | 1 in OpenCode: the status reads `Daemon applied (session.status): OpenCode's native compaction folds` while `compaction.auto` is `false` (seat h229 reported it) |

**What the lead asked to look for, one line each.**

- A switch that turns a capability off for new text and leaves what waits to be read later: three leavings, all as the README says, none announced when read (`OUTSIDE-use-what-waits-behind-a-switch`).
- A fold that summarizes typed rules into a stored history while capture is off: yes, under wish 1, 2 and 4 (`OUTSIDE-use-fold-without-capture`).
- A memory tool that is listed to the model though writes are off: yes, 53 of 53 requests with `memory.enabled: false` (`OUTSIDE-use-memory-off-tools-and-guidance-stay`).
- A model call of the product's own that goes out for a capability that is off: none. 0 extraction requests in the 6 cells of the day with capture or memory off (153 conversation requests) and in the runs beside them while the key was off, 0 summarizer requests in the 2 cells with the fold off, and none carried a stored memory while memory was off.
- A setting that one harness honors and the other ignores: none of the three keys in 2 harnesses; the harness's own tool switch was honored in both. The surfaces differ (`OUTSIDE-use-opencode-status-memory-off`).
- A row of the README's table of harnesses, or a sentence on a default, that a run contradicts: none. The table's two rows say "supported" and tell no capability apart (seat h229's finding); every sentence on a key that I held a run against held.
