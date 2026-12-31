OUTSIDE use: ahead of the contract's writes: a tool of the tool mode that is not marked read-only runs headless in two harnesses of five; in Codex CLI only behind a second model or with every approval switched off

## What I need

Nothing. This is an outside seat's finding for the lead: a look ahead for the half of O5.2 that is still unmet, "a harness with tool access alone still gets … explicit memory". It reads and runs no line of the open branch `eid/eid-1/2079-gateway-serves-write`; the tool here is a stand-in of the seat's own.

## What I have

Seat h425 (use, usability; O5.2). Host x86_64. Build: the default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, installed by the README's Install block. The tool mode lists two tools today, both with `"annotations":{"readOnlyHint":true}`, and the README says "Explicit memory waits for the contract's writes." When a tool that writes is listed beside them, it cannot carry that mark. What a person then has to set in each harness is not in any document yet.

**What I did.** `rig/shim.ts write-tool` stands between each harness and the README's launch and adds a third tool to the listing, `memory_write` (one argument `summary`, no `annotations`); the shim answers its calls itself with `{"request_id":"call-w","outcome":"stored-by-the-stand-in"}` and stores nothing. One headless turn in each harness, with exactly the settings that let Find and Read run there, behind the seat's scripted model, which calls the stand-in once.

| harness, from the registry today | the settings that let Find and Read run | the call of the tool without the mark | what lets it run |
|---|---|---|---|
| Claude Code 2.1.358 | `--allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read"` | "Claude requested permissions to use mcp__eidnara__memory_write, but you haven't granted it yet." | its name in `--allowedTools` (not run) |
| Codex CLI 0.180.0 | none | "MCP tool call cancelled: interactive approval is unavailable in exec mode" | see below |
| Gemini CLI 0.74.1 | `--allowed-mcp-server-names eidnara` | runs: the model is handed `<untrusted_context>\n{"request_id":"call-w","outcome":"stored-by-the-stand-in"}\n</untrusted_context>` | nothing more |
| OpenCode 1.19.6 without the plugin | none | runs | nothing more |
| Qwen Code 0.35.1 | `--allowed-tools mcp__eidnara__memory_find,mcp__eidnara__memory_read` | "Warning: Tool "mcp__eidnara__memory_write" requires user approval but cannot execute in non-interactive mode. To enable automatic tool execution, use the -y flag (YOLO mode)" | its name in `--allowed-tools`, or `-y` (not run) |

2 of 5 run it with the settings a person already has; 3 of 5 refuse it, each with words that name the tool.

**Codex CLI**, the harness in which Find and Read need nothing:

```
$ codex exec "Store this for the project. WRITE: …"
MCP tool call cancelled: interactive approval is unavailable in exec mode
$ codex exec -c approval_policy="never" "…"
MCP tool call requires approval, but approval policy is never
$ codex exec --approve-for-me "…"
Automatic approval review failed: guardian assessment was not valid JSON … (the reviewer is a second call of the model; the seat's model is a script)
$ codex exec --dangerously-bypass-approvals-and-sandbox "…"
mcp: eidnara/memory_write (completed)
```

And the control: the same stand-in with `readOnlyHint` set (`rig/shim.ts write-tool-hinted`) runs with nothing set, `mcp: eidnara/memory_write (completed)`. So the mark on the two tools is what lets Codex run Find and Read in a headless run, and a tool of the same server without it runs there only where a second model approves each call or where every approval and the sandbox are switched off for the whole run. I found no setting of Codex 0.180.0 between the two in its help; its configuration file may hold one that I did not find.

**Where it stands.** The listing in `crates/portable-gateway/src/tools.rs` (`"annotations": {"readOnlyHint": true}` on both tools); the README's section "The gateway's tool mode", which gives the permission for Claude Code alone.

**What I would change.** Nothing in the build today. When a tool that writes enters the tool mode: one README line a harness for what lets it run headless (the table above is the start), and for Codex CLI the sentence that a headless run cancels the call unless a reviewer model or the bypass is chosen, so that a person whose agent "stored" a decision in `codex exec` is told that it did not. The stand-in's answers say what each model is told at the refusal; in Codex it is the one line above.

**Limits.** A stand-in, not the ticket's tool: its name, its arguments and its annotations are mine, and a real tool may carry other annotations (`destructiveHint`, `idempotentHint`) that a harness reads. One run a cell, headless, a scripted model. Records: branch `eid-outside/eid-1/outside-h425-usability` (a cell's screen under `outside/h425/out/`, what its request log shows under `outside/h425/digest/` by the same name), `write-tool-table.txt`, `write-*`, `write-codex-options.txt`; rig `outside/h425/rig/shim.ts`, `peer.ts` (the marker `WRITE:`).
