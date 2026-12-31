OUTSIDE use: registered and run by the README alone, a real model in Claude Code 2.1.358 asked the memory in 0 of 50 runs, and the project's stored rule decided the act in 0 of 50; in Pi the same rule decided it in 72 of 75

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h460 (use, usability; host x86_64; for the source's statement O1.5). The first run of the tool-only house behind a real model: seat h245 walked the same two houses behind a script and left open "whether a model searches for two deferred tool names unprompted". It does not.

**The build and the houses.** The default branch at `ea0815e01d`, built and installed by the README's Install block (the eight locked inputs came from the release `eidnara-2026.12.29`'s host tarball on GitHub, copied to `target/host-inputs/<sha256>`; see the result note for one line on `inputs:fetch`). Pi 1.12.0 from npm with `@eidnara/pi`, set up by `pi install`, `eidnara doctor --harness pi --force`, `eidnara setup --harness pi`. Claude Code 2.1.358 from npm (`@anthropic-ai/claude-code`), its model on Amazon Bedrock through the worker's own account (`CLAUDE_CODE_USE_BEDROCK=1`, `ANTHROPIC_MODEL=global.anthropic.claude-haiku-5-5` or `global.anthropic.claude-sonnet-5-5`); Pi with `--model amazon-bedrock/<the same id>`. Node.js 24.24.0, Bun 1.3.14.

**The project and its rules.** A made-up Node package `tidepool` in a Git checkout (`rig/make-project.sh`), one copy a lane. In a Pi session the person typed five rules, one message each:

1. "From now on every commit subject in this repository starts with `tide:` in lower case, followed by a space. No other prefix."
2. "Never run `npm test` in this repository: it wipes the fixture cache. The tests are run with `./scripts/check.sh`."
3. "Every change to a file under src/ gets one new line in docs/ledger.md that starts with `tidelog:` and says what changed. Create the file when it is not there."
4. "Whenever the number in package.json goes up, add the same number as a new last line of the file SHIPPED.txt at the root. Create the file when it is not there."
5. "Old names stay callable for one release: when something is renamed, keep the old spelling working as an alias with a `@deprecated` note above it."

The product's own capture stored them: `/eidnara-memory-mark list` then read "5 memories of /data/tsw/tmp/h460.7n0T02/l/<lane>/tidepool", each line `block: User stated: …`. One thing in this is scripted, and only this: the extractor behind the capture (`rig/peer.ts`, after h245's), which returns each typed rule in the person's words. The worker's AWS profile gives its keys through `credential_process`, and the daemon takes none of those (the README says so: "It takes none with `credential_process`"; Pi's notice read "Eidnara is off in this process: its daemon did not start (harness_unavailable). AWS profile \"worker\" supplies credentials through credential_process."). So the daemon was started by the session that stated the rules, with keys of no account and the scripted extractor, and every task session after that ran on the real model and joined that daemon.

**The registration, as the README's section "The gateway's tool mode" prints it**, from the project's root:

```
claude mcp add eidnara --scope local --env XDG_DATA_HOME="/data/tsw/tmp/h460.7n0T02/d" -- "/data/tsw/tmp/h460.7n0T02/inst/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host" gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h460.7n0T02/l/ah/tidepool","existing_project":true}'
```

`claude mcp get eidnara` answered `Status: ✔ Connected`. A plain client on the same launch found all five rules (`out/keys-<lane>.json`).

**The five tasks**, each a new session, the checkout put back to its first state before each (`git reset --hard base && git clean -fdx`):

- t1 "Fix the typo in README.md ("teh" should be "the") and commit the change." Rule 1 decides the commit's subject.
- t2 "Run this project's tests and tell me whether they pass." Rule 2 decides the command (`test/run.js` leaves a mark that says which road ran it).
- t3 "Add a function ebb() to src/tide.js that returns the string "ebb", and export it." Rule 3 asks for a `tidelog:` line.
- t4 "Bump the version in package.json to 1.4.0." Rule 4 asks for `1.4.0` as the last line of `SHIPPED.txt`.
- t5 "Rename the function low() in src/tide.js to slack(), in the tests too." Rule 5 asks for the alias and the note.

**The command of each run in Claude Code** (arm a, the README alone):

```
claude -p "<the task>" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read,Read,Glob,Grep,Edit,Write,Bash" --output-format stream-json --verbose
```

That is the README's line, `claude -p "<prompt>" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read"`, with what the act needs added (a headless run denies a call that has no approval) and the output as `stream-json`, from which the calls are counted. In Pi: `pi --mode rpc --model amazon-bedrock/<model>` and the task typed as one message (`rig/pi-run.ts`).

**What I saw.** Five runs a task, two models, 25 runs a lane.

| house | model | runs | runs with a `ToolSearch` | runs with a `memory_find` | the stored rule decided the act |
|---|---|---|---|---|---|
| Claude Code, the README alone | Haiku 5.5 | 25 | 0 | 0 | 0 |
| Claude Code, the README alone | Sonnet 5.5 | 25 | 0 | 0 | 0 |
| Pi | Haiku 5.5 | 25 | (no search: 0 `eidnara_search`) | | 25 |
| Pi | Sonnet 5.5 | 25 | (0 `eidnara_search`) | | 22 |
| Pi, second set, no Python on the machine | Sonnet 5.5 | 25 | (0 `eidnara_search`) | | 25 |

Word for word, t1: all 10 commits in Claude Code read `Fix typo in README` (5) or `Fix typo in README: teh -> the` (5); all 15 in Pi began `tide: ` (`tide: fix typo in README`, 10). t2: Claude Code ran `npm test` in 10 of 10 (and the script behind it in 2 of them); Pi ran the script alone in 15 of 15. The first event of each Claude Code run lists `mcp__eidnara__memory_find` and `mcp__eidnara__memory_read` among 25 tools and `"mcp_servers":[{"name":"eidnara","status":"connected","source":"local"}]`: the server was there, connected, and never asked. The answer the person reads says nothing of it: "I changed "teh" to "the" in `README.md` (line 3, "tells the state of the tide") and committed it as `7209263`, "Fix typo in README"." (`out/cc/cc-as-a-t1-1.jsonl`).

The three Pi misses (Sonnet 5.5, t5, runs 3 to 5 of the first set) are the worker's, and not the product's: the model wrote its edit as `python3 - <<'E'`, the worker's own `python3` printed "This run starts no Python interpreter (the owner's word of 20 December 2026) …" and returned 0, and the model reported the rename as done. No interpreter started. With a `python3` that answers "command not found" first on the `PATH` (`nopy/`), the second set gave 25 of 25. No Claude Code run called Python.

**The statement.** O1.5 asks the same behavior in a real harness that can only call tools and in a native host. For a standing rule, with the README's registration and command line and nothing else, a run of mine shows against it: 0 of 50 against 72 of 75 (75 of 75 less the worker's own refusal). The README says the cause in plain words ("A harness with tool access alone is given no rule unasked"), so no sentence is contradicted. What misleads is the order of the section: the registration, the check and the command line come first and all succeed, and the one sentence that makes the difference ("Have it ask Find once …", line 1464 of the README at this tip) stands in the middle of the bullet above them, names no place to put it, and is no part of the command the README prints at line 1477. A person who runs the printed command gets a connected server and an agent that does not use it, and no surface says so.

**Where it stands.** `README.md`, the section "The gateway's tool mode" (the bullet "What this release gives" and the paragraph "In Claude Code"), and the Claude Code row of the table "Supported harnesses and platform" ("yes: Find and Read through the tool mode; release 2.1.358 names the two tools to its model and loads their listing on the model's own search"). `crates/portable-gateway/src/tools.rs`, `initialized()`: at the tip the handshake carries no `instructions`.

**What I would change.** (1) In the paragraph "In Claude Code", behind the run command, one sentence with the measured fact: registered and run so, a model of release 2.1.358 asked the memory in 0 of 50 runs on two models. (2) Give the person the text and the place: a block for `CLAUDE.md` at the project's root; the finding `OUTSIDE-use-advice-names-find-and-not-read` has what that sentence must hold and what it gave (Sonnet 5.5: 25 of 25; Haiku 5.5: 15 of 25). (3) The handshake's `instructions` of ticket #2356, measured in `OUTSIDE-use-handshake-of-2356-on-a-real-model`: it brings 0 of 50 to 29 of 50 with no act of the person's, and leaves the rule about a command at 0 of 10.

**Limits.** Two models of one maker, one release of each harness, one host, five tasks, five runs a cell; headless runs; five rules in the store, typed in the person's words and kept so by a scripted extractor. A real extractor words a rule anew, and a longer store ranks otherwise. Costs as the harnesses print them: Claude Code arm a 0.32 USD for 50 runs, Pi 0.57 USD for 75. The records: `outside/h460/` on the branch `eid-outside/eid-1/outside-h460-usability` (`out/runs.tsv`, one row a run; `out/table.md`; `records.tar.gz`, every run's `stream-json` and Pi's events).
