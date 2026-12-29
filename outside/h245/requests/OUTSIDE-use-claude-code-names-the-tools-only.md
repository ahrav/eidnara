OUTSIDE use: in Claude Code the model is told the two tools' names and nothing else; the listing's text arrives only behind a tool search that the model makes unasked

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h245 (use, usability), host x86_64, the default branch at `012d425fa` built and installed by the README's Install block alone, Claude Code 2.1.358 from the public npm registry (`npm install -g @anthropic-ai/claude-code@2.1.358`, no account), registered by the README's section "The gateway's tool mode" word for word, behind a scripted model that answers Anthropic's Messages API on this host (`ANTHROPIC_BASE_URL=http://127.0.0.1:18246`, a key of no account). No earlier seat ran Claude Code itself (h229 names it as an open road in its result).

**What I did.** From the project's root, as the README gives it:

```text
$ claude mcp add eidnara --scope local --env XDG_DATA_HOME="/…/d/base" -- "/…/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host" gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/…/p/tidepool","existing_project":true}'
Added stdio MCP server eidnara with command: … to local config
File modified: /…/h/.claude.json [project: /…/p/tidepool]
$ claude mcp get eidnara
eidnara:
  Scope: Local config (private to you in this project)
  Status: ✔ Connected
$ claude -p "Which branch do we ship the tidepool service from?" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read"
```

The project's memory held three rules that a Pi session had captured four minutes before, one of them "We ship the tidepool service from the harbor branch."

**What the model was sent in its first request** (the scripted model writes every request to a file; run `cc-01-later`, 07:56:18 UTC). The request's tool list: `Agent, Bash, Edit, ListAgents, Read, ReportFindings, ScheduleWakeup, Skill, ToolSearch, Workflow, DeferredToolPlaceholder, Write`. Neither tool of Eidnara's is in it. Their names stand once each in a message of Claude Code's own, word for word:

```text
The following deferred tools are now available via ToolSearch. Their schemas are NOT loaded — calling them directly will fail with InputValidationError. Use ToolSearch with query "select:<name>[,<name>...]" to load tool schemas before calling them:
CronCreate
CronDelete
CronList
EnterWorktree
ExitWorktree
Monitor
NotebookEdit
SendMessage
TaskStop
WebFetch
WebSearch
mcp__eidnara__memory_find
mcp__eidnara__memory_read
```

Nothing else of Eidnara stands in the request: no description, no rule, no sentence that says a memory of the project exists or when to look into it. The server's `initialize` answer carries no `instructions` (`{"capabilities":{"tools":{}},"protocolVersion":"2025-11-25","serverInfo":{"name":"eidnara","version":"0.1.0"}}`). A scripted model that answers a question with the search tool it has been given answered `Noted.`: it had none. That was the run's whole outcome, exit 0, in under a second (`cc-01-later`; the run before it, `cc-01-state`, in which a rule was stated, held the same list).

**What it takes.** I then let the scripted model do what a model that wants the tool must do (run `cc-01-later3`, 07:59:59): request 1, `ToolSearch {"query":"select:mcp__eidnara__memory_find,mcp__eidnara__memory_read"}`, answered with two `tool_reference` blocks and `Tool loaded.`; request 2 now lists `mcp__eidnara__memory_find` (description 1,787 characters, the README's listing to the letter) and `mcp__eidnara__memory_read` (1,359), and the model calls Find; request 3 holds Find's answer, a pointer; a Read is the fourth. With `ENABLE_TOOL_SEARCH=false` in the environment (run `cc-16-no-toolsearch`) both tools and their descriptions stood in the first request and Find was the first call.

**The same act in the native house.** A Pi session of the same project (run `pi-01-later`, 07:53:17): the first request opens with the `<project-memory>` block, three lines `mem_…: User stated: …`, unasked, and lists `eidnara_search`, `eidnara_memory`, `eidnara_note`, `eidnara_reduce` with their descriptions.

**The counts.**

| | Pi 1.12.0 (native) | Claude Code 2.1.358 (tool mode, as the README registers it) |
|---|---|---|
| characters of the first request that are the block with the project's rules | 572 (three rules, 07:53:17) | 0 |
| characters that describe a memory tool of Eidnara's | 5,185 (four tools) | 0; 50 characters are the two names, in a list of 13 |
| size of the first request | 18,256 characters | 50,352 characters |
| calls the model makes before it holds a rule's text | 0 | 3 (ToolSearch, Find, Read), each of its own motion |
| first requests of Claude Code, with the registration in place, the daemon up and no setting of mine, that held the two tools as names alone | | 45 of 45 (of the walk's 50 runs: 1 more with `ENABLE_TOOL_SEARCH=false` listed them whole, 1 had no server, 3 had no registration) |
| questions typed with Eidnara on that reached the house's search tool, by one rule of the script ("answer a question with the search tool you were given") | 13 of 13 | 0 of 1; every later one, once the script was taught to call ToolSearch first |

**What the README says.** L1189: "These are the names that the model sees" (true: the names are all it sees). L1173: "Have it ask Find once for the words of what it is about to change (a path, a tool, a file type) and once for the act, such as a commit or a push, before it acts." The section names no place where the person tells the agent that, and the sentence in the tool's description that says the same ("search once for what you are about to change and once for the act") is not in the model's request until the model has already decided to look. The table's row (L257) says "tool access alone: Find and Read"; the sentence under it says the agent searches "when the agent calls the two tools". Neither says that in the one harness the row names the agent is not shown the tools.

**Where it stands.** The README, L1175-1191 (the Claude Code paragraphs) and L1173. The server's handshake, `initialized()` in `crates/portable-gateway/src/tools.rs` (no `instructions`). The deferral is Claude Code's own (its message above); the product cannot change it, and the documents can say it.

**What I would change.** In the Claude Code paragraph: (1) say that Claude Code 2.1.358 defers a server's tools: the model is given the two names and loads the listing only by its own search, so an agent that is told nothing does not look; (2) give the person the line to put where Claude Code reads standing instructions for a project (its `CLAUDE.md`, or the prompt of a headless run), in the README's own words: "Before you change a file or run a commit or a push, call `mcp__eidnara__memory_find` once for the words of what you are about to change and once for the act, and read each result with `mcp__eidnara__memory_read`"; (3) name `ENABLE_TOOL_SEARCH=false` as the setting under which, on 2.1.358, both tools stood in the first request (one run). Whether the handshake should carry an `instructions` text is the lead's: I did not try whether Claude Code hands one to its model.

**Limits.** One host, one release of Claude Code, headless runs (`claude -p`), a scripted model: the records show what the harness sends a model and not what a real model does with two names. Each cell ran once or twice. The requests stand in `peer-a/logs/cc-01-later.jsonl`, `cc-01-later3.jsonl`, `cc-16-no-toolsearch.jsonl` and `pi-01-later.jsonl` of the seat's records (branch `eid-outside/eid-1/outside-h245-usability`, `outside/h245/`).

**A second walk.** Between 08:57:44 and 08:59:11 UTC I did the ten things once more, on a fresh data root and a fresh project (runs `w2pi-…`, `w2cc-…`): 24 of 24 first requests of Claude Code with the registration in place and the daemon up held the two tools as names alone, and the Pi session behind the first three rules was again given all three unasked.
