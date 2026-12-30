OUTSIDE use: a workflow whose project turns capture or memory off in its own file ends `eval:compare` after eight minutes with one line of 6,100 bytes that names no cause

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h333 (use, ergonomics; bet "the defaults on trial"). Build of the default branch's tip `e35d9790bf180de42d7945097c2d78759d98acc8` on x86_64 (`uname -m`): release `direct_host_fixture`, `eval_runner`, OpenCode 1.19.6, Bun 1.3.14, Node 24.24.0. Kit on `eid-outside/eid-1/outside-h333-ergonomics` (`outside/h333-ergonomics/`), no pull request.

**What I saw.** A person who has to decide what to leave on can turn one default for the comparison by the documents alone in one way: the workflow file holds the project's files, and the README gives a project a file of its own, `.eidnara/eidnara.jsonc`, that may turn `memory.enabled` and `memory.auto_capture` off. The command takes such a workflow, starts the arm `eidnara`, and stands still. After 480 s it ends with status 1 and one line; no report and no score is written.

**The run** (the documented command with the repository's scripted model in the provider's place, no hook of mine set; the workflow is the seat h304's `tide-gauge` with one file more in each project):

    jq -r '.projects.fresh.files[".eidnara/eidnara.jsonc"]' outside/h333-ergonomics/project-file/capture/workflow.json
    {"memory":{"auto_capture":false}}

    outside/h333-ergonomics/project-file.sh <scratch> capture pf-capture     # --harnesses harnesses/opencode.json --means eidnara
    outside/h333-ergonomics/project-file.sh <scratch> memory  pf-memory      # {"memory":{"enabled":false}}

    grep -E '^(status|eval:compare)' <scratch>/logs/pf-capture.log | cut -c1-110
    eval:compare: the arm opencode-fresh-eidnara: Error: the end of the work that a turn left did not happen wit
    status 1 seconds 492
    grep -E '^status' <scratch>/logs/pf-memory.log
    status 1 seconds 489
    wc -c <scratch>/logs/pf-capture.log
    6142
    ls <scratch>/r/pf-capture
    records  results

The line in full is `eval:compare: the arm opencode-fresh-eidnara: Error: the end of the work that a turn left did not happen within 480000ms` and behind it, on the same line, the last 6,000 bytes of the daemon's log: pass timings (`eidnara-pass-timing session=... total=5.7 ...`), and of the configuration one sentence, about the other file: `daemon: the user's configuration file .../host-data/fixture-config/eidnara/eidnara.jsonc was read whole and leaves memory on`. Nothing in it names the project's file, capture, or the queue that the driver waits on. The logs stand in `~/research/outside/h333/pf-capture.log` and `pf-memory.log` on the seat's host.

The same end comes for the arm of Pi and for five turned defaults laid over the arm's own file by my hook (`memory.auto_capture`, `memory.auto_promote`, `memory.enabled`, `enabled`, and no summarizer named): 484 s each, the same line (first pass of my runs, 11:14 to 11:22 UTC).

**Where it stands.** `packages/e2e-tests/src/ab-eval/compare.ts`: `live` takes it that "While memory is on, the capture queue takes the user's message of every turn that reached the model" and waits in `settled` (`SETTLE_MS = 480_000`) until `memory.capture.status` counts one message more as done; `isIdle` also wants `pending` to be 0. `spec.memory === "eidnara"` stands for "capture runs", and an arm whose capture a file has switched off never moves that count. A daemon with no summarizer keeps every message `pending`, so it waits there as well. The failure's text comes from `waitFor` with the daemon's log as its detail.

**What I would change.** (1) Ask the daemon once, ahead of the first turn, whether capture runs for the arm's project (the status the plugins read), and refuse ahead of the arms where it does not, in one line that names the file and the key: "the project's `.eidnara/eidnara.jsonc` turns `memory.auto_capture` off; an arm `eidnara` of this workflow would store nothing". (2) Or live such an arm with no wait and let the report's own line say it ("stored no memory: the figures of this arm are of an empty store"), which is what my hook `H333_NO_CAPTURE_WAIT` does: the run then takes 73 s and the report is written. (3) In either case keep the daemon's log out of the one line; name the file it stands in.

**What this leaves unestablished.** One harness in the documented form (OpenCode), one workflow, one run each; Pi under the hook alone. I did not try a project file for the keys a project may not set, nor a run of record.
