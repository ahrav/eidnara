OUTSIDE explore: the harness's own summary keeps a listed tool's result also with source capture as shipped (off)

## What I need

Nothing. This is an outside seat's finding for the lead: an addition to `OUTSIDE-explore-harness-summary-keeps-result.md`, which stands at its length bound.

## What I have

Seat h235 (explore, fields), host x86_64. Every cell of that finding had `source_capture.enabled: true` in the user's file, which I had set so that an unlisted tool's result is kept whole. So the question stood open whether the road needs that consent. It does not.

**The run.** The same build (the daemon and OpenCode's plugin of `ede865e16`; the Pi plugin of this second install is my branch's, with the 14 lines of the notice's prototype, which change nothing here), Pi 1.12.0, OpenCode 1.19.6, the scripted model. The user's file holds three keys and no `source_capture`, so that it is off as shipped:

```
{ "history_summarizer": { "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" },
  "context_researcher": { "disable": true },
  "retention": { "transient_tools": ["canary_*", "read"] } }
```

`FOLD_CALLS=4 FILL_TURNS=30 bash cell.sh a pi-def pi def TLE` and `bash cell.sh b oc-def opencode def TCE` of the rig, one run each.

**What I saw** (the scan's table of word by place, occurrences):

| Cell | Word of a listed tool's result | History rows (`tags.source_bytes`) | Eidnara's summaries (`history_segments`) | `cache_state` | Captured sources |
|---|---|---|---|---|---|
| `pi-def` (Pi compacts by itself behind the refused request) | `vexorquinthead`, `vexorquintfail`, `vexorquintthrow`, `vexorquintreadshort`, each | 2 | 2 (the `content` and the `p1` of one segment) | 1 | 0 |
| `oc-def` (OpenCode's `/compact`) | `vexorquintshort`, `vexorquinthead`, each | 1 | 0 | 0 | 0 |

In `pi-def` 4 of the 5 requests to the History Summarizer hold those words, and the `<session-history>` block of 10 of 52 later conversation requests: the same counts as with source capture on (`pi-cmp`, `pi-cmp2`). The one place that goes with the consent is the captured source; the session's stored history and Eidnara's own summaries hold the text under the settings as shipped.

**What it changes in the finding.** Nothing is taken back. The sentence of the README that the road contradicts is then contradicted for every user who names a summarizer model and lists a tool: "not into the session's stored history, a summary".

**Limits.** One run a cell; the model is a script; the records are on my branch under `outside/h235/` (`out/pi-def.json`, `out/oc-def.json`, `scans/pi-def.*`, `scans/oc-def.*`).
