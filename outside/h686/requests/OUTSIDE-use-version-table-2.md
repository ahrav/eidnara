OUTSIDE use: version table, part 2 of 2 (the rows of OpenCode and of Claude Code; the sentences beside the table; what no test drives; what was not run; limits)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h686 (use, usability), for the source's statement O6.5. Part 1 (`OUTSIDE-use-version-table-1`) says how the runs were made and holds the row of Pi. Build of the tip `3bd90f28e8`; a scripted model; records `~/research/outside/h686/out/<cell>.json` and the branch `eid-outside/eid-1/outside-h686-usability`, `outside/h686/`.

### The row of OpenCode

| # | Clause of the page | The run | What I saw | Held |
|---|---|---|---|---|
| O1 | "OpenCode 1.19.6" | the day on 1.19.6, twice (`oc-1.19.6`, `-r2`) | doctor "Summary: PASS 11 / WARN 0 / FAIL 0"; setup exit 0; the plugin loaded in all three sessions | held |
| O1a | the edge below: OpenCode 1.19.5 (the registry holds none above 1.19.6) | doctor and setup on 1.19.5; the day behind a yes, twice | doctor: "FAIL OpenCode 1.19.5 is not OpenCode 1.19.6, the release the daemon's harness closure pins; the daemon runs OpenCode model calls only with that release's binary. Install opencode-ai@1.19.6 with npm, and open OpenCode again."; setup the same and "Continue with setup anyway?", No marked; Enter: "Setup cancelled: install opencode-ai@1.19.6 and try again.", no `opencode.jsonc` written | the edge is named on two surfaces and the marked answer is safe. Behind a yes: finding `OUTSIDE-use-opencode-1195-yes-no-fold-no-compaction` |
| O2 | Package: "`@eidnara/opencode`" | `eidnara setup --harness opencode` | "OpenCode config is in place: …/opencode/opencode.jsonc", "TUI sidebar plugin added to tui.jsonc"; the tools of O3 stand in every request | held |
| O3 | Tool access: "yes: `eidnara_search`, `eidnara_memory`, `eidnara_note`, and `eidnara_reduce` where `compaction.enabled` is on and a summarizer model is named and not turned off, or with `compaction.edits`" | every request of the day; one call of each | each of 31 requests offers the four, among 15 tools (`todowrite` there is OpenCode's own, as the cell implies by leaving it out); the calls answered as in Pi | held on 1.19.6; the same on 1.19.5 behind a yes |
| O4 | Memory writes: "yes: through the plugin's own tool; a later session gets such a memory by a search or by its id …" | as P10 | create `"outcome":"applied"`; the later session finds it by the search and gets it by its id; it is not in the block | held on 1.19.6; the same on 1.19.5 |
| O5 | Automatic capture: "yes: what you and the agent say waits in Eidnara's store from the first message … and is read into memory once a summarizer model is named at `eidnara setup`; on by default" | the day | 31 `memory_capture` calls through `opencode/1.19.6`; 57 and 22 rows `stored`; the blocks of the later sessions 586 and 806 bytes with the typed rules | held under `opencode serve`. Under `opencode run` another seat's page says otherwise; not run here |
| O6 | History editing: "yes: once a summarizer model is named at `eidnara setup`, or with `compaction.edits`; on by default" | the day | setup: "Fold authority: Eidnara folds", "OpenCode compaction.auto=false and compaction.prune=false"; 3 `history_summarizer` calls through the daemon's `opencode/1.19.6`; a summary in the request of long turn 6; 3 rows in `history_segments` | held on 1.19.6. On 1.19.5 behind a yes: 0 summaries and OpenCode's own compaction off; at the model's window 9 of 9 messages refused and `/compact` refused (O1a's finding) |

### The row of Claude Code

| # | Clause of the page | The run | What I saw | Held |
|---|---|---|---|---|
| C1 | "Claude Code (`@anthropic-ai/claude-code`); run headless on `2.1.358`" | the repository's own script, `EIDNARA_E2E_PAYLOAD_DIR=packages/host-linux-x64-gnu bun packages/e2e-tests/scripts/run-tool-only-harness.ts`, once | "harness: 2.1.358 (Claude Code)", "servers at the first event: [{\"name\":\"eidnara\",\"status\":\"connected\",\"source\":\"local\"}]", "yes: the harness's results are the case's", "yes: the reference client gave the same answers", exit 0 | held |
| C1a | the edge below: 2.1.357 and 2.1.350 (the registry holds none above 2.1.358) | a copy of that script with the release set by a variable, once each; the copy is removed | "harness: 2.1.357 (Claude Code)" and "harness: 2.1.350 (Claude Code)", the same three calls and answers, exit 0 each | the two releases behind the edge do what 2.1.358 does; nothing of the product names the release |
| C2 | Package: "none: the tool mode of `eidnara-host`" | the script registers the server by the README's own line `claude mcp add eidnara …` | the server is `connected` at the first event | held |
| C3 | Tool access: "yes: Find and Read through the tool mode; release 2.1.358 names the two tools to its model and loads their listing on the model's own search" | the same three runs | the scripted model's calls in order: `ToolSearch {"query":"select:mcp__eidnara__memory_find,mcp__eidnara__memory_read"}`, `mcp__eidnara__memory_find {"query":"echo","sources":["memory"],"limit":5}`, `mcp__eidnara__memory_read {… "revision":1}`; the find's result and the read's content equal the case's (`round-trip.json`) | held on 2.1.358; the same on 2.1.357 and 2.1.350. In all three runs the script also prints "the harness's log holds no `initialize` line of the tool server's" and passes |
| C4 | Memory writes: "yes: through the tool mode's `memory_write`, where the launch's Bind offers version 2 and lists `write` and `memory` …" with its counts of outside runs | not run | | not run by this seat (the seats h507 and h509 ran it) |
| C5, C6 | Automatic capture and history editing: "no: the tool mode serves tool access alone" | not run | | not run by this seat (the seat h319 ran it) |

### Sentences beside the table that speak of one harness or one release

| # | Sentence of the page | The run | What I saw | Held |
|---|---|---|---|---|
| S1 | "In OpenCode the summaries stand in Eidnara's store alone, and in Pi in its session file too, once Pi has committed the compaction that holds them" (below the table) | the long session's file of Pi 1.12.0; the stores | Pi: the session file holds 2 compaction entries and the script's summary mark 4 times; the store holds 5 rows in `history_segments`. OpenCode 1.19.6: 3 rows in Eidnara's `history_segments` | held for Pi; OpenCode's own database was not read |
| S2 | "The plugins and the `eidnara` command require Node.js 24.15 or newer" | every cell under 24.24.0; Pi 1.12.0 under 26.15.1, twice | under 26.15.1 `pi install`, doctor (exit 0), setup (exit 0) and three sessions ran; tool access, memory writes and capture as under 24.24.0 in all figures; history editing as P3 and P12 | held at the two Node.js releases this worker holds. 24.15.0 and the first below it: not run, no Node.js release may be loaded here |
| S3 | "The native payload targets Linux x64 with glibc 2.28 or newer and kernel 4.18 or newer" | this host | glibc 2.34, kernel 6.12.120: the daemon's three readiness checks `ready` in every cell | held where I stood; no edge run |
| S4 | Install: "The daemon makes its own Pi model calls with a verified copy of Pi 1.10.0, 1.11.0 or 1.12.0 and of Node.js 24.24.0, and not with the Pi that you type into. A session on a Pi of one of these releases, under that Node.js, brings the daemon both." | P3 | the daemon's calls carry the session's release; under 26.15.1 the same Pi brings none | held |
| S5 | Install: "After a no, or where the fetch fails, the daemon folds no history of Pi sessions and sorts no memories of them until it has a copy. All else works." | P3, P4, P12 | no fold and no sorting: held. "All else works": tools, writes, capture and the block work; Pi's own compaction at its threshold is cancelled four times a long session and one request is refused by the provider | the first sentence held; "All else works" not, in 6 of 6 long sessions (5 cells, one of them twice) |
| S6 | Install: "An OpenCode of another release … gives the daemon no copy. … Without a copy the sessions keep their memory, but no history is folded for them. `eidnara doctor --harness opencode` names another release by its version" | O1a, O6 | doctor names 1.19.5; the memory of session 1 reaches session 3; 0 summaries | held; what goes beside it is O1a's finding |
| S7 | "When the daemon has no copy of the pinned release of your harness and gets none from your installation, it makes no model calls for that harness: it folds no history and sorts no memories. The OpenCode TUI and Pi say so once, with the steps; a headless run writes it to the plugin log alone." (README line 1138) | Pi's terminal on 1.9.1 (`rig/tui.sh`); the RPC days | the terminal, at the first request: "Warning: For its model calls, Eidnara's daemon runs Pi 1.10.0, 1.11.0 or 1.12.0 under Node.js 24.24.0 alone and has no copy, so it cannot fold history or sort memories for this session. … Run `eidnara setup --harness pi`, which can fetch both. Then start again." In the RPC mode the line stands in the plugin's log and came as no notice | held at Pi's terminal and, in a later walk, at OpenCode's, where it came once, 25 seconds into the session (`OUTSIDE-use-terminal-walks`) |
| S8 | `/eidnara-status` on a release without a copy: "It can lack a verified copy of Pi, or a slow disk kept it from verifying one in time. Eidnara tries again by itself. If this stays, install the release of Pi that Eidnara's README names, and open Pi again." | the status in the long sessions; `pi-1.9.1-slow`, eleven minutes | the daemon's status holds `harness_unavailable` throughout; 7 tries failed in seven minutes; the README's table names the person's own release (P1) | the advice points at a table that names the release in hand; the doctor's line has the three releases and the Node.js, this one has neither (in the finding of P12) |

### What the page calls supported and no test of the repository drives

- N1. Pi 1.8.0, 1.9.0, 1.9.1, 1.11.0 and 1.12.0: five of the six releases of "Pi 1.8.0 or a later 1.x". `.github/workflows/ci.yml` installs 1.10.0 alone (line 1326), and `packages/e2e-tests/harnesses/pi.json`, from which the cells are printed, is of 1.10.0. The days above are, as far as I can see, the only runs of the four capabilities on those five; two a release.
- N2. A Node.js above 24.24.0, which "24.15 or newer" admits: the workflow names `node-version: 24` and `24.24.0`. One cell here ran 26.15.1.
- N3. A claimed release without the daemon's copy and with a model named, past Pi's own threshold (P12). The hook's own comment names the case ("Pi's compaction is then that session's only recovery"); the run shows it cancelled.

### What works and the page does not say

- W1. Pi 1.7.0, behind setup's yes, does what 1.8.0 does in 18 of 19 figures, and behind setup's no it still loads (P1a).
- W2. Claude Code 2.1.357 and 2.1.350 find and read through the tool mode as 2.1.358 does (C1a).
- W3. OpenCode 1.19.5 serves three of the four cells as 1.19.6 does (O3 to O5).
- W4. Under Node.js 26.15.1 three of the four cells of Pi hold (S2).

### Not run, and why

- The yes at setup's fetch, and history editing and sorting behind it on Pi 1.8.0, 1.9.0, 1.9.1 and under another Node.js: the lead's ruling (`OUTSIDE-use-ruling-fetch-yes.answer.md`): a yes loads a Node.js release.
- A release above the row's: the registry held no Pi above 1.12.0, no OpenCode above 1.19.6 and no Claude Code above 2.1.358 at 07:00 UTC on 2 January.
- Node.js 24.15.0 and below; an OpenCode "that a distribution built"; glibc and kernel at their floors.
- The modes a cell passes over: Pi's print and JSON modes and `opencode run`. My bet named one mode a harness; each harness's own terminal was walked once, for the long session alone (`OUTSIDE-use-terminal-walks`).
- The switches inside each cell (`compaction.enabled`, `history_summarizer.disable`, `memory.enabled`, `memory.auto_capture`, the harness's own tool switch), the bound of capture's queue, a second extension with a tool `todowrite`, `memory_write` through Claude Code: the seats h229, h252, h319, h507 and h509 walked them on one release each; I walked the releases.

### Decisions that changed what the bet delivers

1. The target is the version column, since the seats before me walked the switches on Pi 1.12.0 and OpenCode 1.19.6 and the column's second sentence is newer than their runs.
2. The fetch was answered no in every cell (the bound, then the ruling), so the rows behind it say "not run".
3. The rig of the seats h229 to h319 was taken and its scripted model moved from Bun's `node:https` to Node.js with `node:http2` and HTTP/1.1 allowed: under Bun the first connection of the daemon's own Pi was hung up, and the daemon's runs have Pi's retry off, so no fold came in three trials on 1.12.0. That was the rig's fault; those three trials and one of OpenCode are set aside and named in the result.
4. Every day was run a second time, so that a difference between two cells can be told from the host's spread (none but 3 bytes).
5. The tarballs were packed into the scratch directory and not into `dist-tarballs` of the clone, and the copy of the repository's script for Claude Code's two older releases was removed after its runs, so the checkout holds nothing outside a commit.
6. Three runs beside the bet's axis were made because the first results asked for them: Pi 1.9.1 with no model named (the contrast of P12), OpenCode 1.19.6 with a summarizer that answers no summary (named in O1a's finding, for the lead to deal), and the eleven minutes of S8.

### Limits

A scripted model: the records show what the product does with what a model answers, not what a real model answers, and the model's window is a bound in bytes of my script. One host, one day of the calendar, two runs a day's cell and one or two a long session. Pi in its RPC mode and OpenCode as a server; two looks at Pi's terminal and one walk of the long session at each harness's own terminal. The counts of model calls are those that reached the script; a call that a harness made and lost is not among them. Nothing here measures time or benefit.
