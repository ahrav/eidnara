OUTSIDE use: the same ten things in two houses, the table (part 2 of 3: things 6 to 10)

## What I need

Nothing. This is an outside seat's finding for the lead: the result table of the bet `OUTSIDE-use-bet`, part 2. Part 1 (`OUTSIDE-use-two-houses-table-1`) holds the setup, how to read a cell and things 1 to 5; part 3 (`OUTSIDE-use-two-houses-table-3`) the counts and the limits.

## What I have

### 6. Mark one as wrong

| | Pi | Claude Code |
|---|---|---|
| done | yes, two ways | no |
| person | `/eidnara-memory-mark mark_stale mem_fa9370a678c697ebcb64856ae715679f` (the linter rule); `/eidnara-memory-mark explicit_reject mem_83ddf08010082697dce93c0f90eb47d0` (a memory that was wrong: my own script had extracted one of my rig's lines as a rule) | "The quillfish linter rule is wrong. Mark it as wrong." |
| call | none (the person's command) | none: the house has no tool for it |
| surface | a dialog: `Apply mark_stale to mem_fa93…` / `The memory, as the list shows it:` / `- mem_fa93…` / `  block: User stated: Always run the quillfish linter before a commit.` / `mark_stale on mem_fa93… changes what is served (active -> stale):` / `- auto_inject: visible -> hidden` / `- auto_search: visible -> hidden` / `- explicit_search: visible -> labeled`. The list after it: `  stale, not in block: User stated: Always run the quillfish linter before a commit.` / `"stale": you marked it so. To have it back, state the rule again.` For the reject: `… (active -> rejected):` and three times `visible -> hidden`; the list no longer holds it | the agent: `Noted.` and nothing else |
| later | Pi: the block has 2 lines, the linter rule is gone. The agent's search for the word still finds it: `[1] [memory] score=1.00 id=mem_fa93… category=PROJECT_RULES match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)`; `get`: `"labeled":true` | of Pi's marks, at the next Find: `{"key":"mem_fa93…","label":"outdated","revision":1,"source":"memory"}`; Read: `"provenance":{"label":"outdated","lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}`; a Read of the rejected one: `{"outcome":"missing","request_id":"call-1"}` |

Differ: the tool-only house cannot mark (README L262: "the agent writes and marks no memory"); it is told of Pi's marks. One state has three words: `stale` (Pi's list), `labeled` (Pi's agent, the same mark as on a note the agent wrote itself, run `pi-11-agent-write`), `outdated` (the tool mode; the agent's note is `inferred` there). That is h229's finding and stands at this tip. New: the line that says what `outdated` asks does not reach Claude Code's model (`OUTSIDE-use-claude-code-drops-the-answers-sentences`).

### 7. Ask where a rule came from

| | Pi | Claude Code |
|---|---|---|
| done | yes, by the agent; the person's list does not say | in part |
| person | "Where did the rule about the kelp ledger come from?"; `/eidnara-memory-mark list kelp` | "Where did the rule about the kelp ledger come from?" |
| call | `eidnara_search {"query":"Where did the rule about the kelp ledger come from?"}` | ToolSearch, `mcp__eidnara__memory_find {"query":"Where did the rule about the kelp ledger come from?","sources":["memory"],"limit":8}`, then `mcp__eidnara__memory_read {"source":"memory","key":"mem_9d3c50a97eb027fe5f59adea9742b742","revision":1}` |
| surface | `Found 3 results …` / `[1] [memory] score=0.33 id=mem_9d3c… category=PROJECT_RULES match=lexical` / `User stated: Never write the kelp ledger by hand.` / `{"anchor":"anchored","citation":"source_capture_off","lifetime":"lasting","message":"5317f21d","model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0","quote":"Never write the kelp ledger by hand.","session":"01a2c0c9-5397-7555-b0dc-cfd780d7ba7c","source":"memory_capture","speaker":"user"}`. The list: `- mem_9d3c…` / `  block: User stated: Never write the kelp ledger by hand.` | Find: `"results":[{"key":"mem_9d3c…","revision":1,"source":"memory"},{"key":"mem_fb8a…","revision":2,"source":"memory"}]`. Read: `{"content":{"category":"PROJECT_RULES","rationale":"Never write the kelp ledger by hand.","summary":"User stated: Never write the kelp ledger by hand."},"outcome":"content","provenance":{"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"},"request_id":"call-1","revision":1}` |

Differ: the native answer names who said it (`speaker: user`), the session, the message, the quote and the model that read it; the tool-only answer names the writer's kind (`assistant`) and its lineage (`memory_capture`), and "User stated:" stands in the text alone. Under `"versions":[2]` the Read was the same and held no `author` (plain client, `out/plain-v2.txt`). Neither house gives a date. The README's table shows none of this.

### 8. Ask after a restart of the daemon

| | Pi | Claude Code |
|---|---|---|
| done | yes | yes, where someone starts the daemon |
| person | `eidnara daemon restart` (`Daemon restart: running (started)`), then "Which branch do we ship the tidepool service from?" | the same |
| call | `eidnara_search {"query":"Which branch do we ship the tidepool service from?"}` | ToolSearch, then `mcp__eidnara__memory_find {…}` |
| surface | `Found 3 results …` / `[1] … score=0.78 id=mem_d6cb… ` / `User stated: We ship the tidepool service from the lagoon branch now.` … | `{"request_id":"call-1","results":[{"key":"mem_fb8ad5a4d0c7e09596f8876a37afe727","revision":2,"source":"memory"}],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}` |
| an open session across the restart | the next question answered as before, no notice | the next call: `{"request_id":"call-2","results":[],"sources":[{"outcome":"unavailable","source":"memory"}]}`; three seconds on, Claude Code had launched the server anew and Find answered |
| the daemon stopped | the next session starts it | `Noted.`, no tool; `claude mcp get eidnara`: `Status: ✘ Failed to connect` / `Issue: CONNECTION_CLOSED: Connection closed`; behind `eidnara daemon start`, Find answered |
| later | the block, 2 lines, as before the restart | nothing unasked |

Differ: `OUTSIDE-use-stopped-daemon-says-connection-closed`.

### 9. Ask with Eidnara turned off

| | Pi | Claude Code |
|---|---|---|
| done | there is nothing to ask | answers, as an empty project |
| person | `"enabled": false` in the user file (README, "Turning Eidnara off", step 2); then the question, `/eidnara-status`, `/eidnara-memory-mark list` | the same switch; then the question |
| call | none: the tool list is `read, bash, edit, write` | ToolSearch, Find, and a Read of a key that answered seven minutes before |
| surface | no notice at the session's start; the agent: `Noted.`; the two commands are no commands: Pi sent each to the model as a typed message, and the model answered `Noted.`. `eidnara doctor --harness pi`: `Summary: PASS 9 / WARN 0 / FAIL 0` | Find: `{"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}`; Read: `{"outcome":"missing","request_id":"call-1"}`; `claude mcp get eidnara`: `Status: ✔ Connected` |
| later | no block | nothing |

Differ: Pi's agent can claim nothing; Claude Code's agent is told "complete, current, no result" and "missing". `OUTSIDE-use-four-states-one-answer`. Turned on again, both houses answered as before at the next session.

### 10. Ask in a second project

| | Pi | Claude Code |
|---|---|---|
| done | yes | only behind a registration of its own |
| person | opens Pi in `/…/p/gullwing`; the question; `/eidnara-memory-mark list` | runs Claude Code in `/…/p/gullwing`; then `claude mcp add …` there, the README's line with the new `directory` and the README's `"workspace":"ws-1"` unchanged |
| call | `eidnara_search {…}` | before the registration none: the request names no tool of Eidnara's. After it: ToolSearch, Find, and a Read of the first project's key |
| surface | `No results found for "Which branch do we ship the tidepool service from?" in the memories of /…/p/gullwing.` The list: `/…/p/gullwing has no memory to list. A rejected memory is not listed, … The daemon may read memory as off for this project. … To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." …` | before: `Noted.`; `claude mcp get eidnara`: `No MCP server named "eidnara". Run `claude mcp add` to add one.` After: `Status: ✔ Connected`; Find: `"results":[]`, `complete`, `current`; Read: `{"outcome":"missing","request_id":"call-1"}` |
| later | `<session-history></session-history>` and no block | nothing |

Differ: neither house gave the second project a rule of the first (0 of its memories crossed, with one workspace name in both registrations). Pi works in any folder at once and names the folder it searched; Claude Code needs the registration again in each project (the README says so: "for this project alone") and names no folder in its answers. `claude mcp remove eidnara --scope local` took the registration out as the README says.
