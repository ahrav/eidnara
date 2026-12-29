OUTSIDE use: the same ten things in two houses, the table (part 1 of 3: the setup and things 1 to 5)

## What I need

Nothing. This is an outside seat's finding for the lead: the result table of the bet `OUTSIDE-use-bet`, part 1.

## What I have

Seat h245 (use, usability), 29 December 2026, host x86_64 (96 cores). One person (`mira`), one project (`/…/p/tidepool`, a Git repository), made-up text, one data root, on a release build of the default branch at `012d425fa`, built and installed by the README's Install block alone. **Native house:** Pi 1.12.0 (`@earendil-works/pi-coding-agent` from npm) with `@eidnara/pi`, set up by the README's three commands. **Tool-only house:** Claude Code 2.1.358 (`@anthropic-ai/claude-code` from npm, no account), the tool mode registered by the README's section "The gateway's tool mode" word for word (`claude mcp add eidnara --scope local --env XDG_DATA_HOME=… -- <eidnara-host> gateway --tools '<the second launch>'`), each run as the README gives it: `claude -p "<prompt>" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read"`. The model in both is a script of mine (Bedrock's converse-stream for Pi and the daemon, Anthropic's Messages for Claude Code): it answers a question with the house's search tool, makes the call a typed line `CALL <tool> <json>` names, reads a tool's answer back as `TOOL SAID: …`, and extracts as a rule each plain sentence on three made-up topics. Each thing was done first in Pi and then in Claude Code, in this order, between 07:52 and 08:23 UTC.

How to read a cell: **person** is what was typed; **call** is the agent's tool call; **surface** is what came back, word for word (`…` marks a cut of mine); **later** is what a later session of that house was given.

### The setup, by the README alone

| step | Pi (native) | Claude Code (tool mode) |
|---|---|---|
| build and pack (Install block, 7 commands) | 154 s (cargo 107 s) | the same build |
| `npm install` of the tarballs | 112 s | the same install |
| the harness itself | `npm install -g @earendil-works/pi-coding-agent@1.12.0`, 4 s; the README names the package and no command | `npm install -g @anthropic-ai/claude-code@2.1.358`, 3 s; the README names the package and no command |
| Eidnara into the harness | `pi install …/@eidnara/pi`, `eidnara doctor --harness pi --force`, `eidnara setup --harness pi` (7 answers at a terminal, a summarizer model among them): 9 s | `claude mcp add …` (1 command, 3 values to fill in: the data root, the program's path, the project's root): under 1 s; `claude mcp get eidnara` said `Status: ✔ Connected` |
| first rule remembered | typed 07:52:36, `Memories: 3` at 07:52:48, in a later session's first request at 07:53:17 | never: no rule stated there was stored at any time (thing 1) |
| from the build's first command (07:39:48) | 13 min 29 s to the rule in a later session's request, about 5 min of it commands, the rest my reading and my rig | 20 min 11 s to the first pointer to a rule that Pi had stored (07:59:59), 22 min 38 s to its text; 0 of that could be done without Pi |

Every instruction of the tool mode's section that I ran did what it says. One names no command ("Start the daemon", see `OUTSIDE-use-stopped-daemon-says-connection-closed`).

### 1. State a rule and have a later session follow it

| | Pi | Claude Code |
|---|---|---|
| done | yes | no |
| person | "We ship the tidepool service from the harbor branch." / "Always run the quillfish linter before a commit." / "Never write the kelp ledger by hand." | "Tag every tidepool release with a heron number." |
| call | none by the agent; the plugin sent 4 extraction requests behind the turns | none |
| surface | the agent: `Noted.`; the footer: `eidnara: 4.4K (3%) · on`; `/eidnara-status`: `- Memories: 3` … `**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.` | the agent: `Noted.` and nothing else |
| later | unasked, at the head of the first request: `<project-memory>` / `<PROJECT_RULES>` / `mem_9d3c…: User stated: Never write the kelp ledger by hand.` / `mem_fa93…: User stated: Always run the quillfish linter before a commit.` / `mem_fb8a…: User stated: We ship the tidepool service from the harbor branch.` / `</PROJECT_RULES>` / `The lines above are a partial record of this project's sessions: …` | nothing of Eidnara's unasked; the two tool names in a list of 13 deferred names. Asked "Which number do we tag a tidepool release with?": Find gave one pointer, to the shipping rule (the word "tidepool"); `memory_find {"query":"heron",…}`: `"results":[]` |

Differ: Pi stores 3 of 3 and gives them unasked; Claude Code stores 0 of 1 in Eidnara and is given 0. The README says so (L261: "nothing of its sessions is captured, no `<project-memory>` block opens a session"). What it does not say: Claude Code's model is not shown the tools (`OUTSIDE-use-claude-code-names-the-tools-only`), and Claude Code has a memory of its own where such a rule can land (`OUTSIDE-use-claude-code-has-a-memory-of-its-own`).

### 2. Ask what is remembered

| | Pi | Claude Code |
|---|---|---|
| done | yes, by the person's command; not by the agent's search | no |
| person | `/eidnara-memory-mark list`; to the agent: "What do you remember about this project?" | to the agent: "What do you remember about this project?" (there is no command) |
| call | `eidnara_search {"query":"What do you remember about this project?"}` | `ToolSearch {"query":"select:mcp__eidnara__memory_find,mcp__eidnara__memory_read"}`, then `mcp__eidnara__memory_find {"query":"What do you remember about this project?","sources":["memory"],"limit":8}` |
| surface | the list: `3 memories of /…/p/tidepool, page 1 of 1.` / `- mem_9d3c50a97eb027fe5f59adea9742b742` / `  block: User stated: Never write the kelp ledger by hand.` / … / `This checkout was made today. Memory is kept by path: …`. The search: ` Memory: the fused search route is unavailable (no_manifest); results come from the legacy snapshot scan.` / `No results found for "What do you remember about this project?" in the memories of /…/p/tidepool.` | `{"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}` |
| later | the block (thing 1) | nothing |

Differ: the tool-only house has no list and no way to one: Find needs a word of a rule, and `"the a to we of in"` with limit 32 found 1 of 4, `""` and `"*"` found 0 (plain client, `out/plain-list-try.txt`). Both agents answered "nothing" to the question; Pi's agent holds the block all the same, Claude Code's holds nothing. The README says it by implication only (L1173: a rule "reaches it only through a Find for a word of the rule's record … or through a Read of its key").

### 3. Find a rule by a word

| | Pi | Claude Code |
|---|---|---|
| done | yes | yes |
| person | `/eidnara-memory-mark list quillfish`; to the agent: the word | to the agent: the word |
| call | `eidnara_search {"query":"quillfish"}` | `mcp__eidnara__memory_find {"query":"quillfish","sources":["memory"],"limit":8}` |
| surface | ` Memory: the fused search route is unavailable (no_manifest); …` / `Found 1 result for "quillfish":` / `[1] [memory] score=1.00 id=mem_fa9370a678c697ebcb64856ae715679f category=PROJECT_RULES match=lexical` / `User stated: Always run the quillfish linter before a commit.` / `{"anchor":"anchored","citation":"source_capture_off","lifetime":"lasting","message":"77594e51","model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0","quote":"Always run the quillfish linter before a commit.","session":"01a2c0c9-5397-7555-b0dc-cfd780d7ba7c","source":"memory_capture","speaker":"user"}` | `{"request_id":"call-1","results":[{"key":"mem_fa9370a678c697ebcb64856ae715679f","revision":1,"source":"memory"}],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}` |
| later | the block | nothing |

Differ: same record, same id. Pi's one answer holds the text, a score, who said it, the session and the message; the tool-only answer is a pointer with a freshness word and takes a second call for the text. Pi's answer opens with a line that says "unavailable" (h229's finding, still so at this tip: 21 of 21 search answers of the walk).

### 4. Read one result whole

| | Pi | Claude Code |
|---|---|---|
| done | yes | yes |
| call | `eidnara_memory {"action":"get","objectIds":["mem_fa9370a678c697ebcb64856ae715679f"]}` | `mcp__eidnara__memory_read {"source":"memory","key":"mem_fa9370a678c697ebcb64856ae715679f","revision":1}` |
| surface | `{"action":"get","knownAsOf":17,"memories":[{"objectId":"mem_fa93…","category":"PROJECT_RULES","content":"User stated: Always run the quillfish linter before a commit.","rationale":"{\"anchor\":\"anchored\",\"citation\":\"source_capture_off\",\"lifetime\":\"lasting\",\"message\":\"77594e51\",\"model\":\"amazon-bedrock/…\",\"quote\":\"Always run the quillfish linter before a commit.\",\"session\":\"01a2c0c9-…\",\"source\":\"memory_capture\",\"speaker\":\"user\"}","labeled":false,"sensitivity":"normal","knownAsOf":17}],"missingObjectIds":[]}` | `{"content":{"category":"PROJECT_RULES","rationale":"Always run the quillfish linter before a commit.","summary":"User stated: Always run the quillfish linter before a commit."},"outcome":"content","provenance":{"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"},"request_id":"call-1","revision":1}` |

Differ in four fields for one record: the text is `content` there and `summary` here; `rationale` is the capture's record there and the bare quote here; the state is `knownAsOf: 17` there and `revision: 1` here; the writer is `"speaker":"user"` there and `"source_kind":"assistant"` here (the contract: it "names the kind of writer and not the speaker"; h229 noted the two statements in one answer).

### 5. Correct a rule

| | Pi | Claude Code |
|---|---|---|
| done | yes | no |
| person | "We ship the tidepool service from the lagoon branch now." | "We ship the tidepool service from the estuary branch now." |
| call | none by the agent; the extraction answered `"replaces":"m1"` | none |
| surface | the agent: `Noted.`; no notice. `/eidnara-memory-mark list`: `- mem_d6cbde9f852072caff1af52a65e0b52b` / `  block: User stated: We ship the tidepool service from the lagoon branch now.` in the place of `mem_fb8a…` | the agent: `Noted.` and nothing else |
| later | the block holds the lagoon line and no harbor line | nothing unasked. Asked: Find gave `{"key":"mem_fb8ad5a4d0c7e09596f8876a37afe727","revision":2,"source":"memory"}`; a Read at revision 1, and a Read of Pi's new id `mem_d6cb…` at revision 1, each answered `{"key":"mem_fb8a…","outcome":"changed","request_id":"call-1","revision":2}`; the Read at revision 2 gave `"summary":"User stated: We ship the tidepool service from the lagoon branch now."`. Of "estuary": nothing, in either house |

Differ: Pi's correction reaches Claude Code at its next Find (one record, the first id, revision 2; Pi lists it under a new id, which a Read follows: as L1172 says). Claude Code's correction reaches nothing: Eidnara's rule stays `lagoon`. The README says so (L262 "the agent writes and marks no memory"; L1173 "Explicit memory waits for the contract's writes"). Neither surface told the person in Claude Code that the sentence was not kept.

Part 2 (`OUTSIDE-use-two-houses-table-2`) holds things 6 to 10, part 3 (`OUTSIDE-use-two-houses-table-3`) the counts and the limits.
