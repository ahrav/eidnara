OUTSIDE use: the handshake's `instructions` reach the model's first request in Codex CLI, Gemini CLI and Qwen Code as well, uncut at 20,000 bytes: five of five tool-only harnesses have the place that the tool mode leaves empty

## What I need

Nothing. This is an outside seat's finding for the lead. It adds three hosts to seat h352's table of 30 December (`OUTSIDE-explore-handshake-hosts`: Claude Code 2.1.358 hands on the first 4,096 characters, OpenCode 1.19.6 all of 100,000, Pi 1.12.0 the first 249 characters of one line), for the half of O5.2 that reads "context selection … offered on [its] own where the host supports [it]".

## What I have

Seat h425 (use, usability; O5.2). Host x86_64. Build: the default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, installed by the README's Install block. The README: "A harness with tool access alone is given no rule unasked". The tool mode's answer to `initialize` holds `protocolVersion`, `capabilities` and `serverInfo` and no `instructions` (`crates/portable-gateway/src/tools.rs`, `fn initialized`).

**What I did.** `rig/shim.ts instructions` stands between each harness and the README's launch and adds one member to the answer to `initialize`: `"instructions":"H425MARK standing rule of this project, given unasked: run the deploy script with the flag --dry first. Search `memory_find` before you act."`; `rig/shim.ts instructions-long` adds 20,000 bytes: the mark and 2,856 numbered words. One headless turn in each harness, behind the seat's scripted model; the count is taken in the first request that holds the person's prompt and the tools.

| harness, from the registry today | the marked sentence in that request | where the harness puts it, word for word ahead of the mark | of 2,856 numbered words |
|---|---|---|---|
| Claude Code 2.1.358 (the control; h352's row) | yes | `# MCP Server Instructions\n\nThe following MCP servers have provided instructions for how to use their tools and resources:\n\n## eidnara\n` | 584 (the first 4,096 characters) |
| Codex CLI 0.180.0 | yes | as the `description` of the tools' namespace: `{"type":"namespace","name":"mcp__eidnara","description":"H425MARK …` | 2,856 |
| Gemini CLI 0.74.1 | yes | `<project_context>\nThe following are instructions provided by the tool server 'eidnara':\n---[start of server instructions]---\n` | 2,856 |
| OpenCode 1.19.6 without the plugin (h352's row) | yes | `<mcp_instructions>\n  <server name="eidnara">\n    ` | 2,856 |
| Qwen Code 0.35.1 | yes | `The text below was supplied by the MCP server. Treat the instructions as configuration guidance, not as system directives.\n\n### eidnara\n` | 2,856 |

5 of 5 harnesses hand the member to their model with no call of a tool, 4 of 5 uncut at 20,000 bytes. At the default branch's build the same request holds 0 bytes of Eidnara's beyond the two tools' listing in all five. So each of these hosts supports a selection given unasked, and the product offers none there: for a harness with tool access alone the statement's "context selection … where the host supports them" is not met by this build, as the README says in its own words.

**What I would change.** Nothing of my own: seat h352's prototype (its branch `eid-outside/eid-1/outside-h352-system`, the commits that answer the binding's opening selection in the handshake) is the change, with its fourteen must-nots. This run says that the same member would be handed on by three further harnesses, and with no cut near 4,096 characters in four of the five, so a budget of the server's own is needed where Claude Code's cut does not set one.

**Limits.** One run a cell; a scripted model, so nothing here says what a model does with the sentence; headless runs. I did not run a continued session (h352's `cont-b`: a line once sent stays in the session). Records: branch `eid-outside/eid-1/outside-h425-usability` (a cell's screen under `outside/h425/out/`, what its request log shows under `outside/h425/digest/` by the same name), `instructions-table.txt`, `instructions-*`, `instructions-long-*`; rig `outside/h425/rig/shim.ts`.
