OUTSIDE use: the one script that runs the third row's harness exits 1 in 10 of 13 runs (3 of 3 on the release, 7 of 10 on the tip), with the harness's three calls done each time

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h319 (use, ergonomics), a clone at the newest release's tag `eidnara-2026.12.29` (`64398ec5b`) and then at the tip `b21f05bf5`, host x86_64, 30 December 05:23 to 05:56 UTC.

**What the documents promise.** The third row of the table of harnesses: "Claude Code (`@anthropic-ai/claude-code`); run once, headless, on `2.1.358`", tool access "yes: Find and Read through the tool mode; release 2.1.358 names the two tools to its model and loads their listing on the model's own search". The row's file says of itself: "No test starts this harness." (`packages/e2e-tests/harnesses/claude-code.json`, `note`). What does start it is one script, `packages/e2e-tests/scripts/run-tool-only-harness.ts`, whose head says: "The script exits 0 where both clients gave the expected answers and 1 otherwise." Its test file runs it "whole in a scripted world" (commit `602867d15`), with no Claude Code. So this script is the only thing in the tree that a person can run to see the row hold.

**What I did.** As the script's head says: the payload built (`bun run payload:release` of the Install block), `cargo build --locked -p portable-conformance --example reference_client`, then, three times in a row and with nothing changed:

```bash
env -i PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin HOME=<scratch home> TMPDIR=<scratch> LANG=C.UTF-8 \
  bun packages/e2e-tests/scripts/run-tool-only-harness.ts
```

**What I saw.** On the release 3 of 3 runs exit 1 (`logs/claude-plain.txt`: `run 1 exit 1 05:25:22`, `run 2 exit 1 05:25:28`, `run 3 exit 1 05:25:34`). Each prints the harness's three calls and then stops with a stack trace, ahead of every line that compares an answer (`logs/claude-plain-1.log`):

```text
build: payload-manifest digest b44664912296d3c759bc377fba24ba3de281ccc94acc71451265c89e93b57baa (SHA-256 without the final newline)
harness: 2.1.358 (Claude Code)
servers at the first event: [{"name":"eidnara","status":"connected","source":"local"}]
call: ToolSearch {"query":"select:mcp__eidnara__memory_find,mcp__eidnara__memory_read"}
call: mcp__eidnara__memory_find {"query":"echo","sources":["memory"],"limit":5}
call: mcp__eidnara__memory_read {"source":"memory","key":"mem_29006d9b69e1edd339ee40d459c1fe0b","revision":1}
error: the tool server logged no revision of the client's
      at offeredRevision (…/packages/e2e-tests/scripts/run-tool-only-harness.ts:297:19)
      at harnessAnswers (…/packages/e2e-tests/scripts/run-tool-only-harness.ts:457:63)
```

No `find, expected:` line, no `yes:` or `NO:` line. The harness did what the row says; the script's own reading of a log failed.

On the tip, the same command ten times in a row (`logs/claude-plain-tip.txt`): 3 runs exit 0 (runs 1, 4 and 9; they print `protocol revision the harness opened with: 2025-11-25`, `yes: the harness's results are the case's` and `yes: the reference client gave the same answers`) and 7 exit 1 with the error above. So the script is not broken; it passes or fails by chance, with one build, one host and one harness.

**The cause, as far as a run shows it.** `offeredRevision` (L294-299) looks for the tool mode's line `{"event":"initialize","offered":"2025-11-25",…}` in the files where Claude Code keeps a server's standard error, `<home>/.cache/**/mcp-logs-eidnara/*.jsonl`. In the second of two further runs with a copy of the script, which prints that file before the home is removed (`logs/claude-row-2.log`), the file holds 12 records and one `server_stderr` record alone, the launch's line:

```text
{"error":"Server stderr: {\"event\":\"answered\",\"request_id\":\"launch\",\"outcome\":\"bound\",\"duration_us\":3030,\"wait_us\":0,\"mapped\":false,\"capabilities\":[…],\"version\":1}\n","event":"server_stderr","outputOffset":15,…}
{"debug":"Connection established with capabilities: {…\"negotiatedProtocolVersion\":\"2025-11-25\"}",…}
```

The server's later lines (`initialize`, each `answered`) are not in it: Claude Code 2.1.358, as npm serves it today, kept the standard error that had arrived by the time the connection stood, and the gateway writes its `initialize` line behind that. Whether the line lands in the file is then a matter of timing between two processes: on this host it did not in 5 of 5 runs on the release (three of the script unchanged, two of the copy) and in 7 of 10 on the tip. The revision that the script wants is in the same file under another name (`negotiatedProtocolVersion`), and in the gateway's own standard error.

**Why it matters for the matrix.** The row's evidence is "run once", and the run cannot be made again by the tree's own means: a person who checks the third row gets exit 1 in about three runs of four and reads it as "the row does not hold", where the calls above show that it does; a person who gets exit 0 has no reason to run it twice. The other three cells of that row ("no", "no", "no") have no run at all behind them in the tree; what my copy of the script shows for them stands in the matrix request (`OUTSIDE-use-matrix-2`).

**What I would change.** Smallest: take the offered revision from a place that does not depend on the harness's log (the gateway under `--tools` could be started by the script behind a wrapper that keeps its standard error; or the check reads `negotiatedProtocolVersion`), and let a missing revision print `NO:` beside the other checks in place of ending the run ahead of them. Then the row's words "run once" can become the name of the command.

**Records.** `logs/claude-plain.txt`, `logs/claude-plain-1.log` to `-3.log`, `logs/claude-row-2.log`, `logs/claude-requests.jsonl`, under `outside/h319/` on the branch `eid-outside/eid-1/outside-h319-ergonomics` and under `~/research/outside/h319/`. Limits: one host, one day, 15 runs (5 on the release, 10 on the tip); the rate is of this host. The script's file is the same at the tag and at `b21f05bf5` (`git diff --stat eidnara-2026.12.29 origin/main -- packages/e2e-tests/scripts/run-tool-only-harness.ts` prints nothing). `logs/claude-plain-tip.txt`, `logs/claude-plain-tip-1.log` (a run that passed) and `-3.log` (one that did not) stand beside the others.
