OUTSIDE use: the two walks at the harness's own terminal (the lead's word of 07:55 UTC), and the road that the notice at OpenCode's terminal names

## What I need

Nothing. This is an outside seat's finding for the lead. It says what the two long walks of `OUTSIDE-use-no-copy-cancels-pi-compaction` and `OUTSIDE-use-opencode-1195-yes-no-fold-no-compaction` look like at a real terminal in place of RPC and `serve`, which the lead's answer to the second asked for.

## What I have

Seat h686 (use, usability). The same build (tip `3bd90f28e8`), the same cells, the same scripted model. Each harness at a pseudo terminal of 200 columns and 60 rows (`rig/term.sh`, `rig/tty3.ts`): `pi --model amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0` and `opencode --model …`, with keys typed by a script: the one line `FILL 80 topicN` for each long turn, then what the notices name. All that the terminal drew stands in `logs/term-<cell>.raw.txt`, with the second of each key; one walk a harness, at 08:19 UTC.

### Pi 1.9.1 (a release of the row, no copy of the daemon's, a summarizer named), fourteen long turns

What the terminal drew, in order:

1. At the start, while the first message was typed and before Enter: "Warning: Eidnara found no store at …/eidnara/context and begins a new, empty one. …" and "Warning: For its model calls, Eidnara's daemon runs Pi 1.10.0, 1.11.0 or 1.12.0 under Node.js 24.24.0 alone and has no copy, so it cannot fold history or sort memories for this session. This installation brings none (the installed release is not 1.10.0, 1.11.0 or 1.12.0). Run `eidnara setup --harness pi`, which can fetch both. Then start again. Run `eidnara doctor` for details. Eidnara's log has the rest." So the README's sentence "The OpenCode TUI and Pi say so once, with the steps" held at Pi's terminal; it was the RPC mode that got no notice.
2. Behind the ninth and behind the tenth turn, Pi's own line and nothing else: "Auto-compaction cancelled". It names no cause and not Eidnara.
3. At the eleventh turn: "Error: Validation error: Input is too long for requested model." and "If this looks like a pi bug, use /bug to send a report to the developers.", then "Context overflow detected, Auto-compacting... (escape to cancel)", "[compaction] Compacted from 209,404 tokens (ctrl+o to expand)", and the answer.
4. `/eidnara-status`: the line on the summarizer as in the RPC walk ("… Eidnara tries again by itself. If this stays, install the release of Pi that Eidnara's README names, and open Pi again.").

The counts are those of the RPC walks: 0 summaries, 4 lines "session_before_compact: cancelling — no acknowledged boundary on the branch" and 1 "native Pi compaction proceeds after a declined pass" in the plugin's log, 1 request refused (839,349 bytes), largest request sent 757,319 bytes. So h603's page has its case at the terminal too; what the terminal adds is the line "Auto-compaction cancelled", twice, which a person cannot connect with the warning of the start.

### OpenCode 1.19.5 (yes at setup, a summarizer named), thirteen long turns, then `/compact` and "go on"

What the terminal drew, in order, with the seconds behind the first message (sent 08:19:23):

1. +0 to +5 s: "Eidnara memory … Eidnara's daemon is not up yet." and "Eidnara began a new store … Eidnara found no store at …".
2. +14 s (behind the fourth turn), in the sidebar: "⚠ Last summary failed: the daemon could not call amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0. /eidnara-status says what to do."
3. +25 s (behind the seventh turn), a notice: "For its model calls, Eidnara's daemon runs OpenCode 1.19.6 alone and has no copy, so it cannot fold history or sort memories for this session. This installation brings none. Install it with `npm install -g opencode-ai@1.19.6`. Then start again. Or let OpenCode compact by itself: set `compaction.enabled` to `false` in eidnara.jsonc and run `eidnara doctor --harness opencode --force`, and start again. Run `eidnara doctor` for details." So the sentence "The OpenCode TUI and Pi say so once, with the steps" held at OpenCode's terminal; under `opencode serve` (my first walks) it did not come, as the README says of a headless run. It came once, as a notice, 25 seconds into the session and in its seventh turn.
4. At the eleventh turn: "[The] model refused this request as too long, and Eidnara can make no summary in this session. Type /compact, and OpenCode makes one, in place of any that Eidnara made. Your message is still in the session: send a short one behind that, such as \"go on\"." and the error "undefined: Input is too long for requested model." The twelfth and thirteenth turn: the same error; at the twelfth also "Eidnara's memory and project documents do not fit …".
5. `/compact`, typed as the notice says: the terminal drew "Compaction" and then, in OpenCode's own words, "Session too large to compact - context exceeds model limit even after stripping media".
6. "go on": "undefined: Input is too long for requested model."

The scripted model's log: 10 requests answered (largest 790,865 bytes), 5 refused: the three turns (872,901, 872,730 and 872,757 bytes, 21 messages each), the compaction (831,629 bytes in 1 message) and "go on" (872,808 bytes). 0 summaries, 0 compactions. So the notice's sentence "Type /compact, and OpenCode makes one" is contradicted at the terminal as under `serve`, here by OpenCode itself, and the session cannot go on (4 of 4 messages and the compaction refused).

### The second road of the notice of +25 s, walked

I did what it says, in a cell of its own (`oc-1.19.5-remedy`): `"compaction": { "enabled": false }` into the user file beside the summarizer, then `eidnara doctor --harness opencode --force`. The doctor printed "Fold authority: OpenCode's native compaction folds (compaction.enabled is false)", "WARN No compaction manager is active: Eidnara compaction is off and OpenCode auto-compaction is disabled", "PASS Fixed: Enabled auto-compaction" (exit 1, for its FAIL on the release), and `opencode.jsonc` held `"compaction": {"auto":true,"prune":false}`. Then the long session (`H686_MODE=limit … rig/day.sh oc-1.19.5-remedy-limit …`, under `opencode serve`): 14 of 14 long turns answered, 0 requests refused; behind the eighth turn OpenCode compacted by itself (requests of 623,486 and 665,807 bytes, the next of 48,431); each request offered `eidnara_memory`, `eidnara_note` and `eidnara_search`, and no `eidnara_reduce`. So that road works, in one run; it is the state that the page of h667 would have setup leave a person in, reached here only by a person who read one notice.

### What this changes in my two findings

- `OUTSIDE-use-opencode-1195-yes-no-fold-no-compaction`: its sentence "nothing said so" is true of `opencode serve` and of the session from the refusal on; at the terminal one notice says so once, early, with a road that works. The rest stands at the terminal as written: setup's own hand turns the compaction off, and `/compact` at a refusal makes no summary.
- `OUTSIDE-use-no-copy-cancels-pi-compaction`: stands as written; at the terminal the warning of the start is drawn, and the cancelled compactions show as Pi's bare line.

### Limits

One walk a harness at a pseudo terminal, with a scripted model whose window is a bound in bytes; how long the notice stood on OpenCode's screen was not measured (a terminal draws changes, so the record shows when a line came and not when it went); `/eidnara-status` at OpenCode's terminal drew nothing within 15 seconds and was not followed. Records: `~/research/outside/h686/logs/term-pi-1.9.1-term.raw.txt`, `term-oc-1.19.5-term.raw.txt`, `install-oc-1.19.5-remedy.txt`, `out/oc-1.19.5-remedy-limit.json`; branch `eid-outside/eid-1/outside-h686-usability`, `outside/h686/`.
