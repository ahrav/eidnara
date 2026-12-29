OUTSIDE explore: the one run that shows the tool-only harness's cell of the support table ends with status 1 at the tip on this host, behind a Find and a Read that went through (3 of 3 runs)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h290 (explore, system), build of the default branch's tip `64398ec5b` on x86_64 (`uname -m`, 96 processors), Node 24.24.0, Bun 1.3.14; the payload built by the README's steps (`bun run inputs:fetch`, `bun run payload:release`), the reference client built with `cargo build --locked -p portable-conformance --example reference_client`.

**Why I ran it.** For each cell of the support table I looked for the test or run of the repository that a reader can repeat. The third harness (`packages/e2e-tests/harnesses/claude-code.json`: tool access "yes", the other three "no") has one: its file says "No test starts this harness", the README says "run once, headless, on `2.1.358`", and `packages/e2e-tests/scripts/run-tool-only-harness.ts` is that run.

**The run.**

    EIDNARA_E2E_PAYLOAD_DIR=$PWD/packages/host-linux-x64-gnu TMPDIR=<dir> bun packages/e2e-tests/scripts/run-tool-only-harness.ts

What it printed, three times out of three (the script as it stands once, and twice my copy of it that also prints the log):

    build: payload-manifest digest e98cb93c1372c926b9a9d1fa7da15bd608dcfdf366f9bc7c09caef9ea22f07da (SHA-256 without the final newline)
    harness: 2.1.358 (Claude Code)
    servers at the first event: [{"name":"eidnara","status":"connected","source":"local"}]
    call: ToolSearch {"query":"select:mcp__eidnara__memory_find,mcp__eidnara__memory_read"}
    call: mcp__eidnara__memory_find {"query":"echo","sources":["memory"],"limit":5}
    call: mcp__eidnara__memory_read {"source":"memory","key":"mem_29006d9b69e1edd339ee40d459c1fe0b","revision":1}
    error: the tool server logged no revision of the client's
          at offeredRevision (packages/e2e-tests/scripts/run-tool-only-harness.ts:297:19)
    exit=1

So the cell's "yes" holds here: the harness loaded the two tools, called Find and then Read with the Find's key, and both were answered. The run then fails on its last line, which reads the protocol revision out of the harness's own log of the tool server's standard error. A copy of the script that prints that log (`packages/e2e-tests/outside-h290/tool-only-look.ts` on my branch, 5 added lines) shows one file, `.cache/claude-cli-nodejs/<project>/mcp-logs-eidnara/<time>.jsonl`, 3,157 bytes, with one line of the server's standard error in it, the launch's:

    {"error":"Server stderr: {\"event\":\"answered\",\"request_id\":\"launch\",\"outcome\":\"bound\",...,\"version\":1}\n","event":"server_stderr",...}
    {"debug":"Successfully connected (transport: stdio) in 12ms",...}
    {"debug":"Connection established with capabilities: {...\"negotiatedProtocolVersion\":\"2025-11-25\"}",...}
    {"debug":"Calling MCP tool: memory_find",...}
    {"debug":"Tool 'memory_find' completed successfully in 5ms",...}
    {"debug":"Calling MCP tool: memory_read",...}
    {"debug":"Tool 'memory_read' completed successfully in 2ms",...}

The tool mode's own `{"event":"initialize","offered":...}` line (`crates/portable-gateway/src/tools.rs`) is not in it: on this host the harness kept the server's standard error up to the connection, which stood after 12 ms, and none behind it. The revision that the script wants stands two lines further down, in the harness's own words (`negotiatedProtocolVersion`).

**What the run does not show.** Whether the script passes on a slower host, where the `initialize` line may arrive ahead of the harness's "connected"; I have this host alone. Nothing here is a fault of the tool mode.

**What I would change.** Read the revision from the harness's `negotiatedProtocolVersion` line, or from the tool mode's own log kept by a wrapper, in place of a line whose arrival in the harness's log is a race; and have the run's last check fail no run whose two answers were right. Until then the cell's one repeatable run is red on a fast host, and my table 3 names it so.
