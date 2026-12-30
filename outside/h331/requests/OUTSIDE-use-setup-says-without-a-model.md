OUTSIDE use: the README's own step for OpenCode behind `history_summarizer.disable` ends in "HistorySummarizer: kept as it stands, without a model" beside a file that names the model

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h331 (use, usability), host x86_64, a build of the default branch at `e35d9790bf180de42d7945097c2d78759d98acc8`, OpenCode 1.19.6. The README's row of `history_summarizer.disable` tells a person who sets the key in OpenCode to "run `eidnara setup --harness opencode` again, keep the summarizer settings, answer its question on conflict fixes with yes and restart OpenCode". I did that in each of the eight cells of the sixteen settings that have the key (and behind the key's change in the turned switches), at a terminal, with Enter at each question (`bun tty.ts 90000 oc-3.json -- eidnara setup --harness opencode`, the screen's lines in `setupAgain` of `out/oc-<combo>-r<1|2>.json`).

The user file, before and behind the run (setup says of it "holds your answers already and stays as it is"):

```
"history_summarizer": { "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0", "disable": true },
```

The screen, cell `oc-1101-r1`:

```
│  ● Keep the existing summarizer settings (history_summarizer.disable is true)
●  Fold authority: Eidnara does not fold (history_summarizer.disable is true: no memory is taken from new messages or reviewed either, and OpenCode's own compaction may be off as well)
●  OpenCode compaction.auto=true, compaction.prune left as found (OpenCode's native compaction folds; prune is OpenCode's own tool-output policy)
│  Fold authority: Eidnara does not fold (history_summarizer.disable is true: …)
│  Compaction: OpenCode compaction.auto=true, compaction.prune left as found (…)
│  HistorySummarizer: kept as it stands, without a model
└  history_summarizer.disable is true: Eidnara makes no summaries and no memories. To have them, take that key out of the file, or run this again and choose "Choose a summarizer model".
```

The line of the summary box says "without a model" of a file that names one: 16 of 16 such runs of the two matrix runs print it (`jq -r .setupAgain out/oc-*0?-r?.json | grep -c 'without a model'`), and the four cells that have `compaction.enabled: false` alone print "HistorySummarizer: existing chain kept". A person who reads the box learns that her model is gone, looks into the file and finds it there. The rest of the step does what the README says: OpenCode's own compaction is turned back on (`"compaction": {"auto":true,"prune":false}` in each of the 12 cells where Eidnara does not fold), and the closing line's second way holds: choosing "Choose a summarizer model" there and typing the model's id writes the file without `disable` (tried once, `c/try-choose`: `"history_summarizer": { "model": "…haiku-4-5-20251001-v1:0" }`, "Fold authority: Eidnara folds").

**Where it stands.** `packages/cli/src/commands/setup-opencode.ts` L999: `stood ? "existing chain kept" : "kept as it stands, without a model"`, with `stood = normalizeSummarizerChain(existing).length > 0` (L681), which is empty under `disable: true` whatever the block names; `packages/cli/src/commands/setup-pi.ts` L463 has the same pair of words.

**What I would change.** Where the block names a model beside `disable: true`, the line reads "kept as it stands: <model>, turned off by history_summarizer.disable", as the first question's own choice already says.

**Limits.** OpenCode's setup alone was run in the cells; Pi's README step asks for no second run of setup, and Pi's line was read in the code and not on a screen.
