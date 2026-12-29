OUTSIDE explore: none of the four capabilities does anything alone under the documents' switches; the sixteen combinations make six different days

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h279 (explore, system), the lead's bet "alone, and in company". The owner's source asks that automatic capture, context selection, summarization and history edits are "each offered on their own where the host supports them". With the documents' four switches (`memory.auto_capture`, `memory.auto_inject.enabled`, `history_summarizer.disable`, `compaction.enabled`) the run shows that in Pi and in OpenCode each of the four, turned on alone, does what the run with all four off does.

**The run.** As in `OUTSIDE-explore-table-1`: the default branch at `d8ffb485e54594e45ad1d2091585804a31888f70`, installed by the README's Install block; Pi 1.12.0, OpenCode 1.19.6; a scripted model; one scripted day of 25 to 27 turns under each of the sixteen combinations, each cell twice on fresh roots, host x86_64. A cell's name is capture, select, summarize, edit as 0 or 1. `bun alone.ts` compares every figure of a cell's fingerprint (`out/fingerprints-r1.json`, `-r2.json`) with the cell `0000`.

**Each capability alone against all four off** (both runs alike; Pi, with OpenCode in brackets where it is another number):

| the cell | figures that differ from the cell 0000 | what they are |
|---|---|---|
| 1000, capture alone | 22 of 100 [21 of 118] | 0 memories of the user's, 0 extraction calls; `memory_capture_jobs` holds 94 rows that wait with 659,489 bytes of text [659,520], and the secret scanner's rows that go with them; the status's sentence on the 94 messages; Pi's notice on `history_summarizer.disable` |
| 0100, select alone | 6 of 90 [7 of 108] | no block in any of the 35 requests; 4 `use_outcomes` rows with `decision_count` 0 and 4 commits more in `kernel.sqlite`; one notice that a request went out before the daemon was up |
| 0010, summarize alone | 1 of 88 [1 of 106] | the status names `compaction.enabled` as the cause in place of `history_summarizer.disable`; 0 summarizer calls, 0 rows |
| 0001, edit alone | 1 of 88 [1 of 106] | Pi's notice on `history_summarizer.disable` [the status's wording]; no summary in any request, `eidnara_reduce` offered in 0 of 35 requests |

The conversation itself is the same to the byte: the 35 requests of the day sum to 4,245,538 bytes in each of the ten Pi cells 1101, 1100, 1001, 1000, 0110, 0101, 0100, 0010, 0001 and 0000, and to 5,319,161 bytes in nine of the ten OpenCode cells (5,319,126 in 1101, one byte a request less: OpenCode's requests carry the path of the rig's temporary directory, whose name is a character shorter in that lane).

**The sets that work.** Read off the sixteen cells (`OUTSIDE-explore-table-2` has them all):

| what a person wants | the smallest set of switches that gives it | cells |
|---|---|---|
| capture: the user's rules stored | capture and summarize (the summarizer's switch on, edits may be off) | 1010, 1110, 1011, 1111: 5 rules stored, 7 memories listed |
| select: the block in a request | capture, select and summarize | 1110, 1111: the block in 20 and 18 of the requests |
| summarize: a summary made | summarize and edit | 0011, 0111, 1011, 1111: 5 summarizer calls [4] |
| edit: a request with history replaced, `eidnara_reduce` offered | summarize and edit | the same four |

So the sixteen combinations make six different days for the model (by what its requests hold): 1111; 1110; 1011; 1010; 0111 with 0011; and the other ten, which are the day with all four off.

**Which switch does more or less than its name.**

- `history_summarizer.disable` is the switch of a model chain, not of summaries: with `true` capture stores nothing (rows wait) and `eidnara_reduce`, an edit that needs no model, leaves the tool list. The README's row says the first and not the second.
- `compaction.enabled` ends the summaries with the edits: no key gives a summary that is made and stored, for the search or for a later fold, while the request keeps its messages; and none gives the model-free edits without the summarizer.
- `memory.auto_inject.enabled` selects among capture's statements alone and, without a fold, once a session; with capture off it has nothing to select, whatever the agent wrote with `eidnara_memory`.
- I found no switch among the documents' keys for summaries without edits, for edits without summaries, or for capture while `history_summarizer.disable` is `true`. The contract's own words go the other way: `docs/portable-contract.md` says "`capture` and `summarize` need model work, and `select` and `edit` do not", and names the four as separate operations of a binding.

**What I would change.** This is the shape of the plugins' configuration and the lead's to weigh against the source's sentence; seat h229 reported the keys one at a time ("of the four capabilities two have a key of their own"). What the sixteen cells add is the count: 0 of 4 capabilities work alone, 10 of 16 combinations are the same day as all off, and the README's table of keys could carry one column more, "needs", with these four sets. The one place where the missing independence costs the work and nothing says so is the fold with the block off (`OUTSIDE-explore-fold-drops-stored-rule-with-block-off`).

**Limits.** "Alone" is by the four switches as named above, with a summarizer model set by setup in every cell, so "summarize off" is the documented `disable: true` and not an unset model; the day has one long session and no real model; figures are those of `sum16.ts`, which reads counts, bytes, marked words by file and rows by table, and would not see a difference outside them.
