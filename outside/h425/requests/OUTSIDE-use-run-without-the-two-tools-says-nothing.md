OUTSIDE use: a launch that cannot bind, or that comes up after 2 seconds, leaves a Codex CLI run without the two tools and without a word; Gemini CLI says that something failed and not what

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h425 (use, usability; O5.2, "a harness with tool access alone still gets retrieval"). Host x86_64. Build: the default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, installed by the README's Install block. Harnesses from the registry today, neither named by the README: Codex CLI 0.180.0 and Gemini CLI 0.74.1, behind a scripted model of the seat's own that writes each request to a file. The README's launch that maps the checkout `alpha`, registered by each harness's own command.

**What the README gives.** For Claude Code: "Where the server cannot bind, the run goes on without the two tools, and `claude mcp get eidnara` shows the failure. The cause stands in the launch's own line on standard error, `daemon_unreachable` where no daemon runs under `<data root>`. A headless run waits only briefly for a server that is slow to come up … `CLAUDE_CODE_MCP_STARTUP_WAIT_MS` lengthens that wait". For every harness, under "Start": "A launch that cannot bind serves no call and ends with status 3 … and its log on standard error names the refusal's word." A person in another harness has the second sentence alone, and neither harness here shows the launch's standard error.

**Codex CLI 0.180.0, the daemon stopped** (`eidnara daemon stop`, then the run):

```
$ codex exec "Before you change the deploy script, look up what the project memory holds. ASK:zorvex"
…
codex
NO_FIND_TOOL tools=16 eidnara_tools=none
$ echo $?
0
$ codex exec --json "…"
{"type":"thread.started",…}
{"type":"item.completed","item":{"id":"item_0","type":"error","message":"Model metadata for `scripted` not found. …","severity":"warning"}}
{"type":"turn.started"}
{"type":"item.completed","item":{"id":"item_1","type":"agent_message","text":"NO_FIND_TOOL tools=16 eidnara_tools=none"}}
{"type":"turn.completed",…}
$ codex mcp list
Name     Command …  Status   Auth
eidnara  …          enabled  Unsupported
```

The model's request held 16 tools and neither of Eidnara's (`NO_FIND_TOOL` is the scripted model's own line for that). Of the failed launch: 0 lines in the run's output, 0 events under `--json`, `enabled` in `codex mcp list`; `codex mcp get eidnara` prints the registration and no state of a connection, with the daemon up or down; `grep -r -l daemon_unreachable ~/.codex` names no file. The words `Auth: Unsupported` stand in the same table for a server that works.

**Codex CLI 0.180.0, a launch that is slow to come up** (`rig/launch-slow.sh` sleeps before it starts the launch, as a store that is still starting would hold it; the daemon runs):

| the launch is up after | the first request's tools | wall time of `codex exec` |
|---|---|---|
| about 10 ms (the launch as it is) | the two tools; Find and Read answered | 0.4 s (0.38 to 0.43 over three runs) |
| 1 s | the two tools; Find and Read answered, 3 of 3 runs | 1.3 s |
| 2 s | 16 tools, neither of Eidnara's; no word, 3 of 3 runs | 1.5 to 1.7 s |
| 3 s | 16 tools, neither of Eidnara's; no word, 3 of 3 runs | 1.5 to 1.6 s |
| 6 s | 16 tools, neither of Eidnara's; no word | 1.5 s |

**What does help in Codex**, found in its configuration and in no line of the README: `required = true` under `[mcp_servers.eidnara]` in `~/.codex/config.toml`.

```
$ codex exec "…"        (required = true; the launch names a data root with no daemon)
ERROR codex_core::session: Failed to create session: required MCP servers failed to initialize: eidnara: handshaking with MCP server failed: connection closed: initialize response: connection closed: initialize response
Error: thread/start: thread/start failed: error creating thread: Fatal error: Failed to initialize session: required MCP servers failed to initialize: eidnara: … (code -32603)
$ echo $?
1
$ codex exec "…"        (required = true; the launch up after 6 s)
mcp: eidnara/memory_find (completed)
mcp: eidnara/memory_read (completed)          wall 6.3 s
```

With it the run waits for the server and ends with the server's name where the launch cannot bind. The cause (`daemon_unreachable`) still stands nowhere.

**Gemini CLI 0.74.1.** The daemon stopped:

```
$ GEMINI_CLI_TRUST_WORKSPACE=true gemini --allowed-mcp-server-names eidnara -p "…"
MCP issues detected. Run /mcp list for status.
NO_FIND_TOOL tools=8 eidnara_tools=none
$ GEMINI_CLI_TRUST_WORKSPACE=true gemini mcp list
✗ eidnara: <eidnara-host> gateway --tools {…} (stdio) - Disconnected
```

It says that something failed; the cause stands nowhere, and `/mcp list` is a command of its interactive screen. A launch that came up after 6 s was waited for (7.5 s wall, the two tools in the first request). And with the daemon up, Gemini's default headless run gives the model none of the two tools and says nothing, while `gemini mcp list` reads `✓ … Connected`:

```
$ GEMINI_CLI_TRUST_WORKSPACE=true gemini -p "… ASK:zorvex"
NO_FIND_TOOL tools=8 eidnara_tools=none            (exit 0)
```

The two tools reach the model with `--allowed-mcp-server-names eidnara`, with `--yolo`, or where the server was added with `--trust`; with the README's names given to Gemini's `--allowed-tools` ("mcp__eidnara__memory_find,mcp__eidnara__memory_read") they do not, since Gemini's names are `mcp_eidnara_memory_find` and `mcp_eidnara_memory_read`.

**What works in every harness: the launch by hand.** With standard input closed it says in one line whether it binds:

```
$ "<eidnara-host>" gateway --tools '<bind>' < /dev/null; echo $?
{"event":"answered","request_id":"launch","outcome":"bound",…,"mapped":true,"data_root":"<data root>",…}
{"event":"input_ended"}
0
$ (the daemon stopped)
{"event":"answered","outcome":"daemon_unreachable","cause":"discovery_failed",…}
3
```

"Before the first launch" says "the check is the launch, which ends with status 3 and names the refusal's word on standard error where it cannot bind". It does not say that a launch which binds then waits on standard input with one line printed, nor to close the input; a person who runs it at a terminal sees one line and a program that seems to hang.

**A change that I tried and that did not help.** `rig/refuse-in-handshake.sh` plays a launch that answers the client's `initialize` with a protocol error whose message names the word ("eidnara: the launch could not bind (daemon_unreachable): … run `eidnara daemon start` …") before it ends with status 3. Codex's run printed 0 words of it; Gemini printed "MCP issues detected. Run /mcp list for status." and `Disconnected`, as before. 0 of 2 harnesses show the message, so a refusal inside the handshake would not reach the person in either.

**Where it stands.** The README's section "The gateway's tool mode" ("Before the first launch", "Start", "In Claude Code"); the launch's refusal in `crates/portable-gateway/src/tools.rs` and `serve.rs` (status 3 and the line on standard error).

**What I would change.** In the README, under "Start": that a harness may show nothing of a launch that cannot bind and may begin without the two tools while a launch is still coming up, and that the check in every harness is the launch by hand with its input closed, with the two lines above. Beside "In Claude Code", one line each for what was seen: Codex CLI, `required = true` in the server's table makes the run wait and end with the server's name; Gemini CLI, the server needs `--trust` at `gemini mcp add` or `--allowed-mcp-server-names eidnara` at a headless run, and its names are `mcp_eidnara_memory_find` and `mcp_eidnara_memory_read`.

**Limits.** Headless runs alone (`codex exec`, `gemini -p`); one scripted model; each cell once, but for Codex's slow start at 1, 2 and 3 s, three runs each (the threshold lies between 1 s and 2 s on this host). I did not look at either harness's interactive screen, where Codex may show a failed server. Records: branch `eid-outside/eid-1/outside-h425-usability` (a cell's screen under `outside/h425/out/`, what its request log shows under `outside/h425/digest/` by the same name), `outside/h425/out/codex-8-*` to `codex-10-*`, `codex-18-*` to `codex-20-*`, `codex-26-slow-start-repeats.txt`, `gemini-7-*` to `gemini-12-*`, `gemini-17-*`, `gemini-18-*`, `gemini-23-*` to `gemini-25-*`, `launch-by-hand.txt`; rig `outside/h425/rig/launch-slow.sh`, `refuse-in-handshake.sh`.
