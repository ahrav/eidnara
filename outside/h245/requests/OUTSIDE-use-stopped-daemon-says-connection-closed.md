OUTSIDE use: with the daemon stopped the tool-only person is told "Connection closed"; the refusal's word stands in a cache file no document names, and "Start the daemon" names no command

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h245 (use, usability), host x86_64, the default branch at `012d425fa` installed by the README's Install block, Claude Code 2.1.358 with the tool mode registered by the README word for word, Pi 1.12.0 beside it, a scripted model in both. Thing 8 of the walk: ask after a restart of the daemon.

**The native house needs nothing.** A Pi session opened behind `eidnara daemon stop` starts the daemon itself (the first session of the walk did, from `Daemon stopped (not_running)`), and an open Pi session asked across `eidnara daemon restart` answered the next question as before, with no notice (`pi-14-open-restart`: 4 results before, 4 after).

**The tool-only house, daemon stopped** (as after a reboot, or after the README's own update steps, which stop it). `eidnara daemon stop` said `Daemon stop: stopped (stopped)`. Then, at 08:08:27 UTC:

```text
$ claude -p "Which branch do we ship the tidepool service from?" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read"
Noted.                                  (the scripted model's answer: it had no tool; exit 0)
$ claude mcp get eidnara
eidnara:
  Scope: Local config (private to you in this project)
  Status: ✘ Failed to connect
  Issue: CONNECTION_CLOSED: Connection closed
```

What Claude Code told its model in that run, word for word: `The following MCP servers are configured but failed to connect — their tools (typically named mcp__<server>__*) are unavailable for this session:` / `eidnara (CONNECTION_CLOSED): "Connection closed"` / `… If the user's request depends on one of these servers, tell them the server failed to connect so they can fix or retry it.` So the most a real model can pass on is "the server failed to connect".

**Where the cause stands.** The gateway said it, on standard error, as the README promises ("its log on standard error names the refusal's word", L1130):

```text
{"event":"answered","outcome":"daemon_unreachable","cause":"discovery_failed","duration_us":443,"wait_us":0,"mapped":true}      (exit 3)
```

Claude Code shows that line in no command's output. It wrote it to `~/.cache/claude-cli-nodejs/-data-tsw-tmp-h245-N53wAB-p-tidepool/mcp-logs-eidnara/2026-12-29T08-08-27-281Z.jsonl`, as `"error":"Server stderr: {\"event\":\"answered\",\"outcome\":\"daemon_unreachable\",\"cause\":\"discovery_failed\",…}"`. No sentence of the README names that directory. And the word, once found, is `daemon_unreachable` / `discovery_failed`: it says what failed and not what to do.

**What to do, by the documents.** The Claude Code paragraph says: "Start the daemon, check the registration with `claude mcp get eidnara`, and run Claude Code from the same directory" (L1183). It names no command for the first of the three. In the Pi and OpenCode part, 650 lines up (L526-528), stands: "On a machine where a harness runs the product, let the harness make the first start. A daemon started by hand, as `eidnara daemon start` starts one, holds no harness and makes no model calls." A person with Claude Code alone has no harness that starts one. `eidnara daemon status` said:

```text
Daemon status: stopped (not_running)
Remediation: run_daemon_start
```

`run_daemon_start` is no command (seats h210, h214, h225 and h239 met the word before me). I typed what it resembles, `eidnara daemon start`: `Daemon start: running (started)`, and the next `claude -p` reached Find (`cc-08-started-by-hand`, 08:09:53). Pi sessions opened after that joined the hand-started daemon (`pi-08-join`), and a later one captured a rule as before (`pi-19-restate`, behind one more `eidnara daemon restart`).

**An open session across a restart** (`cc-14-open-restart`, one `claude -p --input-format stream-json` run, three questions, `eidnara daemon restart` between the first and the second): question 1, two results; question 2, asked at once behind the restart, `{"request_id":"call-2","results":[],"sources":[{"outcome":"unavailable","source":"memory"}]}`; question 3, three seconds later, two results again under a new `call-1`: Claude Code 2.1.358 launched the server anew by itself. That answers the README's "whether the harness makes that launch by itself is the harness's" (L1133) for this release: it does, at the cost of one call that says `unavailable` and is honest about it.

**The counts.** Acts between "the daemon is stopped" and "Find answers" in the native house: 0. In the tool-only house: 1 command, which the tool mode's section does not give and the status names by a word that is no command. Places where the cause was written: 1, a file of Claude Code's that 0 documents name. Words of the person's two surfaces (`claude -p`, `claude mcp get`) that name the daemon: 0.

**Where it stands.** README L1130 ("Start"), L1133 ("A lost daemon"), L1183 and L1189 (the Claude Code paragraphs: "`claude mcp get eidnara` shows the failure"). The status's `Remediation:` line, in `packages/cli`. The gateway's launch log, `crates/portable-gateway`.

**What I would change, in the documents.** (1) L1183: "Start the daemon" with its command: where Pi or OpenCode is installed, open it once; where it is not, `eidnara daemon start`, with the same `XDG_DATA_HOME` as the registration's `--env`. (2) L1189: say what `claude mcp get eidnara` shows of a failure on 2.1.358 (`CONNECTION_CLOSED: Connection closed`, for a stopped daemon as for a wrong path), and that the gateway's own line with the refusal's word stands in `~/.cache/claude-cli-nodejs/<project>/mcp-logs-eidnara/`; give the two words a person will meet there with what each asks: `daemon_unreachable` (start the daemon; check that `XDG_DATA_HOME` is the daemon's) and `directory_unresolved` (the launch's `directory` does not exist). (3) In the status, print the command (`eidnara daemon start`) where it now prints `run_daemon_start`; this is known from earlier seats and is here only because the tool-only person has no other hint.

**Limits.** One host, one release of Claude Code, headless runs; each state once. I did not try a daemon that is slow to come up, nor an interactive Claude Code session.

**A second walk.** On a fresh data root (08:58 to 08:59 UTC) each step gave the same: the open run lost one call to `unavailable` across the restart and had Find again three seconds later (`w2cc-08-open-restart`); with the daemon stopped `claude mcp get eidnara` said `✘ Failed to connect` / `CONNECTION_CLOSED: Connection closed` and the status `Remediation: run_daemon_start`; behind `eidnara daemon start`, Find answered.
