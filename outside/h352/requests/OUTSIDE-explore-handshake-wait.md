OUTSIDE explore: Claude Code waits about two seconds for a server's handshake, and a selection read inside it runs under the calls' deadline of up to five

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h352 (explore, system), for the source's statement O5.2; the time that a selection in the handshake may take, beside `OUTSIDE-explore-opening-selection`. Host x86_64, Claude Code 2.1.358 headless with a scripted model and with its own wait for a server (no `CLAUDE_CODE_MCP_STARTUP_WAIT_MS`). One run a cell.

**What the client does.** A server of mine that is no product code held its answer to `initialize` back by a set time (`rig/stub-mcp.ts` with `STUB_DELAY_MS`, 1,000 characters of numbered `instructions`, one tool), and I read the run's one model request (`rig/cc-run-default-wait.sh`, cells `stub-delay-<ms>` in `peer-logs.tar.gz`):

| the handshake answered behind | the run took | numbered lines of `instructions` in the request | the tool named in the request | the header `# MCP Server Instructions` |
|---|---|---|---|---|
| 0 ms | 0.24 s | 26 | yes | present |
| 1,000 ms | 1.20 s | 26 | yes | present |
| 1,500 ms | 1.74 s | 26 | yes | present |
| 1,900 ms | 2.15 s | 26 | yes | present |
| 2,100 ms | 2.15 s | 0 | no | absent |
| 2,500 ms | 2.14 s | 0 | no | absent |
| 4,000 ms | 2.14 s | 0 | no | absent |
| 8,000 ms | 2.15 s | 0 | no | absent |

So a headless run waits about two seconds, as the README says of a server that is slow to come up, and a handshake that answers behind that leaves the run's first turn with neither the text nor the tools. Whatever a server does inside `initialize` is paid out of that wait, the launch's Bind and the process's start with it.

**What the prototype does inside it.** It reads the selection under the deadline of the launch's calls (`gateway.opening(&handle, launch.deadline_ms)` in `serve_tools`, `crates/portable-gateway/src/tools.rs` at `ee9dbb005`), which is 5,000 ms where the launch names none. On this host the selection took 13 ms at 42 rules, 40 ms at 242 and 130 ms at 1,002 (median of 40, the same build twice within 2.4 percent), and the launch about 6 ms, so the runs here stood far inside the wait. But the time grows with the rows of the surface, since the prototype reads the surface's whole first page (at this slope, about 0.12 ms a row, the page's bound of 8,192 rows would be about a second; that figure is the slope carried on and no run), and a daemon that answers slowly would hold the handshake for up to five seconds: the run would then lose the two tools as well, which the tip's handshake of 0.12 ms never does.

What the code does at a deadline, by a run (`rig/plain.sh` with `EXTRA="--deadline-ms <ms>"`, store of 1,002 rules, the log's `initialize` line):

| `--deadline-ms` | the log's `opening` | the handshake |
|---|---|---|
| 1 | `{"chars":305,"selected":null,"shown":0}` | the guidance alone |
| 50 | `{"chars":305,"selected":null,"shown":0}` | the guidance alone |
| 100 | `{"chars":305,"selected":null,"shown":0}` | the guidance alone |
| 130 | `{"chars":305,"selected":0,"shown":0}` | the guidance alone |
| 200 | `{"chars":4032,"selected":64,"shown":23}` | 23 rules |

So a selection that outlasts its time falls back to the guidance, and the server answers. (At 130 the page was read and the read of the heads was not; the log then says `0` where `null` would be the true word, a fault of the prototype's.) A Find of the same launch under `--deadline-ms 1` answered `{"results":[],"sources":[{"outcome":"unavailable","source":"memory"}]}`, as the contract has it.

**What I would change, if the selection lands.** Give the selection a bound of its own, well under the smallest wait of a host (a few hundred milliseconds), apart from the deadline of a call, and answer the guidance alone behind it; and read no more of the store than the text can hold (the third point of `OUTSIDE-explore-opening-selection`: a route of the daemon that answers the block's lines within a bound).

**Limits.** One client release, headless, one run a cell, so the wait is known to lie between 1,900 and 2,100 ms and no closer. No daemon was slowed in these runs: the five seconds were read from the code and the default (a run has shown them since: `OUTSIDE-explore-handshake-stalled-daemon`). OpenCode's and Pi's waits were not measured.
