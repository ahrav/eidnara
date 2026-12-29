OUTSIDE explore: the guidance text is on by default in OpenCode alone, costs 9,310 bytes of every request there, and has a measured figure in no document

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h290 (explore, system), build of the default branch's tip `64398ec5b` on x86_64 (`uname -m`), the release `direct_host_fixture`, OpenCode 1.19.6, Pi 1.10.0, Node 24.24.0. Branch `eid-outside/eid-1/outside-h290-system`.

**What I saw.** `system_prompt_injection.enabled` is `true` by default. In OpenCode it puts a block of guidance (it opens "## Eidnara ... Most AI sessions are disposable") into the system prompt of every request. In Pi the same default adds nothing: the key there only gates the plugin's reading of Pi's prompt for a digest (`packages/pi-plugin/src/system-prompt.ts`, `observePiSystemPrompt`). The one word why stands in `docs/DECISIONS.md` D9: "the Pi plugin is left as measured. Only OpenCode fetches the guidance text. Reason: every public measurement of Pi with Eidnara was made without that text. Adding about 2,000 tokens of instructions to each Pi session is a behavior change with no measurement behind it." The same reason holds for OpenCode, where the text is on: the README's figures ("Pi alone answers 8% correctly, Pi with Eidnara 80%") are of Pi 0.80.2 and a build of 2 December, and `docs/ROADMAP.md` says of the standing replay "It reads the first request of a session in Pi. A loss that begins behind that request, or in OpenCode alone, does not show in it". The README does not name the guidance at all (`grep -c -i guidance README.md` prints 0), and the schema's sentence, "When false, Eidnara adds no guidance to any system prompt (default: true)", says nothing of Pi.

**The run.** One invented day through the repository's comparison driver (`packages/e2e-tests/src/ab-eval/compare.ts`) under its scripted model, at the defaults and with this one key `false` (my rig: `packages/e2e-tests/outside-h290/day.ts`, variants `base` and `guidance-off`; the day has 4 sessions, 47 turns, 4 tasks, and its long session passes the default threshold once):

    cd packages/e2e-tests
    PATH=/opt/node/line-24/bin:$PATH TMPDIR=<dir> bun outside-h290/day.ts <run dir> --variant guidance-off
    PATH=/opt/node/line-24/bin:$PATH TMPDIR=<dir> bun outside-h290/day.ts <run dir> --variant guidance-off --harness pi --window 80000
    bun outside-h290/table.ts <runs root> opencode aged

The day's project, per harness (base: 6 runs each, their range in brackets; guidance-off: 2 runs each):

| | OpenCode base | OpenCode guidance off | Pi base | Pi guidance off |
|---|---|---|---|---|
| tasks right | 4/4 | 4/4 | 4/4 | 4/4 |
| bytes of the system prompt in a request | 19,141 | 9,831 (-9,310) | 3,636 | 3,636 |
| bytes of the agent's requests over the day's history | 8,063,498 [8,063,498..8,063,498] | 7,641,340 (-5.2%) | 5,649,487 [same in all 6] | 5,649,487 |
| bytes sent to any model (agent, capture, summaries) | 9,565,496 [9,560,516..9,569,181] | 8,944,284 (-6.5%) | 6,813,050 [6,808,205..6,817,355] | 6,812,374 (inside the range) |
| summarizer calls | 6 | 4 | 4 | 4 |
| the plugin's log line "injected guidance into system prompt (toolPresent=true, bytes=9151)" | 83 lines | 0 | 0 | 0 |

On the day's short morning (2 sessions, 9 turns) the share is larger, since the requests are small: 748,697 bytes sent at the defaults against 646,287 (-13.7%) with the guidance off, same 4 of 4.

**What the run does not show.** The scripted model answers from what a request shows it and reads no instruction, so the guidance can cost here and cannot earn: whether a live model saves more with `eidnara_memory`, or drops more with `eidnara_reduce`, because of this text is exactly what no run of the repository measures. The bytes are counted with no provider cache; with one, the block is read from the cache in most requests and costs less than its share above.

**Where it stands.** `assets/eidnara.schema.json` (`system_prompt_injection`), `packages/opencode-plugin/src` (the injection; the log line above), `packages/pi-plugin/src/system-prompt.ts` (the observation alone), `docs/DECISIONS.md` D9, `packages/e2e-tests/harnesses/opencode.json` and `pi.json` (no row tells the two apart on it).

**What I would change.** (1) Say in the schema's text of `system_prompt_injection` and in the README that the guidance is OpenCode's alone, with D9's reason. (2) Either take the OpenCode default to the same state as Pi's until it has a figure, or get the figure: a pair of arms of the comparison under a live model, `system_prompt_injection.enabled` true against false, in OpenCode, since the scripted comparison cannot see what an instruction earns. (3) Until then the row "on by default with no measured figure" stands for it; my table (`OUTSIDE-explore-table-1.md`) carries it.
