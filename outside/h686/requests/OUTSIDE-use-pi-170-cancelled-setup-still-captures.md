OUTSIDE use: on Pi 1.7.0 setup says "Setup cancelled: upgrade Pi and try again", and Eidnara runs in every Pi session all the same and stores what is said

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h686 (use, usability), for the source's statement O6.5; the first value behind the lower edge of the table's row "Pi 1.8.0 or a later 1.x". Host x86_64. Build of the tip `3bd90f28e8`, installed by the README's Install block (inputs from the release `eidnara-2026.12.29`, not by `inputs:fetch`). `@earendil-works/pi-coding-agent@1.7.0` from the npm registry in a prefix of its own, Node.js 24.24.0, a scripted model on this host.

**What I did**, as the README orders it for Pi ("register the installed package by its path and let `doctor` write the user configuration … Run both after the install and before you open Pi"), in a cell of its own:

1. `pi install "$I/node_modules/@eidnara/pi"` printed "Installing …/node_modules/@eidnara/pi..." and "Installed …/node_modules/@eidnara/pi", exit 0. Pi 1.7.0 registers the package; nothing checks the range `^1.8.0` that `@eidnara/pi` declares.
2. `eidnara doctor --harness pi --force`: "PASS Pi 1.7.0 detected at …" and "FAIL Pi 1.7.0 is older than required 1.8.0, the floor of the `@earendil-works/pi-coding-agent` range @eidnara/pi declares; older hosts may not load the extension. Run `pi update` (or `npm install -g @earendil-works/pi-coding-agent@latest`).", "Summary: PASS 6 / WARN 2 / FAIL 1", exit 1. It wrote the user file all the same (`{"$schema": …}`), and says "PASS @eidnara/pi is registered".
3. `eidnara setup --harness pi` at a pseudo terminal: "Pi 1.7.0 is older than the required 1.8.0. @eidnara/pi declares `@earendil-works/pi-coding-agent` ^1.8.0 as its peer range, so older Pi installs may not load this extension. Run `pi update --self` (or `npm install -g @earendil-works/pi-coding-agent@latest`) before continuing." and "Continue with setup anyway? (subagents may fail at runtime)" with No marked. Enter: "Setup cancelled: upgrade Pi and try again." and "Setup finished with warnings — see above.", exit 1.

So the edge is named twice, and the marked answer is no. A person who takes it has been told three times that this Pi is too old and once that setup was cancelled.

**What then runs** (`rig/day.sh pi-1.7.0 18670 pi …`, Pi's RPC mode, three sessions, 31 requests to the scripted model; record `out/pi-1.7.0.json`):

- Eidnara is loaded in every session. Each of the 31 requests offers the model `eidnara_search`, `eidnara_memory`, `eidnara_note` and `todowrite` beside Pi's four (`read`, `bash`, `edit`, `write`).
- `eidnara_memory` create answered `"outcome":"applied"`, and `eidnara_search` and `eidnara_memory` get found it again in a later session; `eidnara_note` answered "Saved session note #1."
- What was said is stored: behind the day `memory_capture_jobs` holds 63 rows of the agent's text (657,637 bytes) and 23 of the user's (1,350 bytes), all waiting; the four typed rules stand in `store.db`. `/eidnara-status`: "**Memory:** Capture is on: Eidnara takes in what you say in this session for memory. … 86 messages wait to be read for memory, the oldest since Jan 2, 2027, 7:26 AM."
- No surface of the session names the release. The one notice of the day is "This request went out without the project's memory: Eidnara's daemon is not up yet." At Pi's own terminal (`rig/tui.sh`, a second run) the footer reads "eidnara: 0 (0%) Memory waits for a model: run eidnara setup", and the status "**Compaction:** disabled (no summarizer model is configured; run `eidnara setup`, answer `Choose a summarizer model`, and restart)."

So the session sends the person to `eidnara setup`, whose marked answer on this Pi is the cancel, while capture's intake runs: a loop with 659 KB of one day's talk in the store at its end. The table's own cell holds even here ("what you and the agent say waits in Eidnara's store from the first message"); what does not hold is what a person takes from "Setup cancelled".

**With yes at the question** (`out/pi-1.7.0-yes.json`, and a long session `pi-1.7.0-limit` on the cancelled cell): setup goes on as on 1.8.0, asks for the fetch of Pi 1.12.0 and Node.js 24.24.0, and the day is that of 1.8.0 in every count I took: five tools in each request, the write applied and found again, 31 `memory_capture` calls, the next session's block of 806 bytes with all four rules, no summary. On the cancelled cell Pi's own compaction ran at its threshold (1 done, 0 cancelled, 0 requests refused in 14 long turns). In these runs Pi 1.7.0 loaded the extension and nothing failed; I saw none of "older hosts may not load the extension" or "subagents may fail at runtime".

**Where it stands.** The order is the README's (Install, the block `pi install` / `eidnara doctor --harness pi --force` / `eidnara setup --harness pi`). The floor is `PI_MINIMUM_VERSION` in `packages/cli/src/lib/pi-helpers.ts` (line 340), read by `packages/cli/src/commands/setup-pi.ts` (the warning at line 88, the cancel near line 302) and `doctor-pi.ts` (line 364). The plugin itself has no check of the harness's release at its load.

**What I would change, small.** The cancel's last line says what stands: that `@eidnara/pi` stays registered in Pi, that sessions of this Pi load it and capture waits in the store, and the one command that takes it out (`pi remove <path>`, which the README names for an upgrade into another directory). Or the plugin says once, at the session's start, that this Pi is below the release the table names, as the doctor does. No test exists for either; one that a wrong build fails: setup answered no on a Pi below the floor, then a session, and the session's notices hold the release, or setup's output holds `pi remove`.

**Limits.** A scripted model, one host, one day and one long session on the cancelled cell and one day behind the yes; RPC mode with one look at the terminal. 1.7.0 is the first release below the floor; I ran none further down. The row's claim is not contradicted: 1.7.0 is outside it. Records: `~/research/outside/h686/out/pi-1.7.0*.json`, `logs/install-pi-1.7.0*.txt`, `logs/setup-pi-1.7.0*.txt`, `logs/tui-pi-1.7.0-tui.txt`; branch `eid-outside/eid-1/outside-h686-usability`, `outside/h686/`.
