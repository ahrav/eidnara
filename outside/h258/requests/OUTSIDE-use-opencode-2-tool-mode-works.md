OUTSIDE use: on OpenCode 2 the README's tool mode gives Find and Read today, through OpenCode's Code Mode; the README names Claude Code alone for it

## What I need

Nothing. This is an outside seat's finding for the lead. It is the constructive half of `OUTSIDE-use-opencode-2-loads-no-eidnara`: what a person who is on OpenCode 2 can have of their memory today, by the documents' own means.

## What I have

Seat h258 (use, ergonomics), 29 December, 13:10 to 13:14 UTC, host x86_64. Build: the default branch at `6b2eedd55f0a60c04bc155e449c62652fe15ed71`, installed by the README; the person of the main finding, on OpenCode 2.7.0, with the memory of the scripted week and of the runs on 1.x in the store. Records: `~/research/outside/out/toolmode-o-270-setup.txt`, `toolmode-o-270-runs.txt`, `toolmode-o-270-calls.txt`, `toolmode-o-270-daemon-down.txt`, `toolmode-initialize.txt`; the requests the scripted model got: `peer-logs/o/toolmode-270-*.jsonl`.

**The run.** The README's section "The gateway's tool mode" gives the launch and, for Claude Code, the registration. Taken over to OpenCode 2's own command, with the launch that reads a project's memory:

```
$ eidnara daemon start
Daemon start: running (started)
$ opencode mcp add --global eidnara --env XDG_DATA_HOME=$HOME/.local/share -- \
    $HOME/eidnara-install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host gateway --tools \
    '{"request_id":"launch","versions":[1],"workspace":"ws-shop","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"<project root>","existing_project":true}'
MCP server "eidnara" added to /…/o/.config/opencode/opencode.json
```

OpenCode 2's log at the next start: `level=INFO message="mcp connected" server=eidnara tools=2`. The scripted agent then called, each in a run of `opencode run --standalone` of its own (three of the five calls are shown):

```
⚙ execute {"code":"return await search({namespace:\"eidnara\"})"}
  {"items":[{"path":"tools.eidnara.memory_find","description":"Search only the memory of the workspace bound when this server started. …
⚙ execute {"code":"return await tools.eidnara.memory_find({query:\"zarquon07 smoke test\",sources:[\"memory\"],limit:5})"}
  {"request_id":"call-1","results":[{"key":"mem_e3f3c56a1b8aeac65d835f3bb45d3172","revision":1,"source":"memory"}],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
⚙ execute {"code":"return await tools.eidnara.memory_read({source:\"memory\",key:\"mem_e3f3c56a1b8aeac65d835f3bb45d3172\",revision:1})"}
  {"content":{"category":"PROJECT_RULES","rationale":"In this project we always run the smoke test with the zarquon07 profile before a merge.","summary":"User stated: In this project we always run the smoke test with the zarquon07 profile before a merge."},"outcome":"content","provenance":{"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"},"request_id":"call-1","revision":1}
```

So 5 of 5 calls answered (a search of the namespace, two Finds and a Read with `--auto`, one Find without it); the key is the id that the search on 1.19.6 showed for the same rule. A person on OpenCode 2 has retrieval of the rules that Pi and OpenCode 1 captured, in two commands, and nothing else of Eidnara's (no block, no capture, no fold, no mark), as the README says of a harness with tool access alone.

**Three places where it is rougher than the README's page for Claude Code.**

1. **The model is given the bare word `eidnara`.** OpenCode 2 hands a server's tools to the model through one tool of its own, `execute` ("Run JavaScript in a confined Code Mode runtime…"), and lists servers as namespaces in the system text: `- automation // Schedule recurring or one-off jobs…`, `- eidnara`, `- opencode // Tools for managing OpenCode itself…`. Eidnara's line has no description, and the string `memory_find` stands 0 times in the request (`peer-logs/o/toolmode-270-b.jsonl`). The two tool descriptions, which carry the README's own guidance ("search once for what you are about to change and once for the act, such as a commit or a push"), reach a model only behind `search({namespace:"eidnara"})`. The gateway's answer to `initialize` is `{"capabilities":{"tools":{}},"protocolVersion":"2025-11-25","serverInfo":{"name":"eidnara","version":"0.1.0"}}` (`out/toolmode-initialize.txt`): no `instructions`, and a `serverInfo` of a name and a version alone. `instructions` is the member of the protocol's `initialize` answer that a client may put before its model. I did not test whether OpenCode 2 shows it beside the namespace; the other two namespaces show that it has a place for such a line.
2. **Nothing starts the daemon.** On OpenCode 2 no plugin makes the first start, so behind a restart of the machine the person starts it by hand. With the daemon stopped (`out/toolmode-o-270-daemon-down.txt`) the call answers `Error: MCP server "eidnara" lost its connection: Connection closed: MCP server process exited with code 3: {"event":"answered","outcome":"daemon_unreachable","cause":"discovery_failed",…}. It reconnects on the next call; try again shortly.` That is a word, and it names the cause for someone who knows that `daemon_unreachable` means `eidnara daemon start`; the gateway's line does not name the command, and OpenCode's "try again shortly" sends the agent into a retry that cannot succeed. The namespace `eidnara` is still listed in that request.
3. **OpenCode 2's own listing denies the server.** `opencode mcp list` (with `--standalone` before the subcommand and behind it) prints `No MCP servers configured` while the server is in `opencode.json` under `mcp.servers` and connects with 2 tools. That is OpenCode's; a person who checks the registration as the README's page has them do for Claude Code (`claude mcp get eidnara`) reads that nothing is registered.

**The README.** Its table has one row for tool access alone: "Claude Code (`@anthropic-ai/claude-code`); run once, headless, on `2.1.358`". Its tool-mode section has "In Claude Code" and no word for another harness. For the person whom OpenCode's `/update` has taken to OpenCode 2 this section is the only part of Eidnara that still works, and nothing leads them to it.

**What I would change.**

1. README: beside the sentence on OpenCode 2 that the main finding asks for, one line that the tool mode works there, with OpenCode 2's command (`opencode mcp add --global eidnara --env XDG_DATA_HOME=… -- <eidnara-host> gateway --tools '<bind>'`), that the daemon has to be started by hand (`eidnara daemon start`), and that the model reaches the two tools through `execute`.
2. The tool mode's `initialize` answer: `instructions` of one or two sentences (the guidance that the tool descriptions already hold), so that a harness which lists servers by name has something to give its model. It is a change inside `eidnara-host gateway --tools` and touches no contract form.
3. The gateway's refusal line at a launch that finds no daemon: name `eidnara daemon start` in it, since a harness prints that line to the agent whole.

**Limits.** Three calls, one person, OpenCode 2.7.0, a scripted agent that calls what it is told to call: whether a real model finds the two tools behind the bare namespace is the open question of place 1, and this run does not answer it. Version 1 of the contract in the launch; the store's rules were captured under no `principal`.
