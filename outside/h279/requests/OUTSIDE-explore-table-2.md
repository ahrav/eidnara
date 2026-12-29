OUTSIDE explore: the sixteen cells a harness, the same build against itself, the product's own model calls, the switches, the limits and the decisions (the result table, part 2 of 2)

## What I need

Nothing. This is an outside seat's result table for the lead, part 2 of 2 (part 1: `OUTSIDE-explore-table-1`, the twelve pairs).

## What I have

Seat h279 (explore, system). The run is described in part 1: the default branch at `d8ffb485e54594e45ad1d2091585804a31888f70`, Pi 1.12.0, OpenCode 1.19.6, a scripted model, one scripted day a cell, host x86_64. A cell's name is capture (`memory.auto_capture`), select (`memory.auto_inject.enabled`), summarize (`history_summarizer.disable`), edit (`compaction.enabled`) as 0 or 1. The figures are the first run's; the second run's are the same except where the paragraph on the spread says otherwise.

**Pi, the sixteen cells.**

| cell | turns | conversation requests, bytes | memories listed, of them the user's rules | extraction calls, bytes | queue rows | the block: requests, bytes | summarizer calls, bytes | requests with a summary | `eidnara_reduce` offered in |
|---|---|---|---|---|---|---|---|---|---|
| 1111 | 25 | 33, 2,473,290 | 7, 5 | 31, 880,118 | 80 stored | 18, 11,814 | 5, 826,662 | 4 | 33 |
| 1110 | 27 | 35, 4,261,647 | 7, 5 | 35, 1,093,983 | 94 stored | 20, 12,480 | 0 | 0 | 0 |
| 1011 | 25 | 33, 2,461,260 | 7, 5 | 31, 880,118 | 80 stored | 0 | 5, 824,291 | 4 | 33 |
| 1010 | 27 | 35, 4,248,933 | 7, 5 | 35, 1,093,982 | 94 stored | 0 | 0 | 0 | 0 |
| 0111 | 25 | 33, 2,457,869 | 2, 0 | 0 | 0 | 0 | 5, 821,083 | 4 | 33 |
| 0011 | 25 | 33, 2,457,869 | 2, 0 | 0 | 0 | 0 | 5, 827,923 | 4 | 33 |
| 1101, 1100, 1001, 1000 | 27 | 35, 4,245,538 | 2, 0 | 0 | 94 waiting, 659,489 bytes of text | 0 | 0 | 0 | 0 |
| 0110, 0101, 0100, 0010, 0001, 0000 | 27 | 35, 4,245,538 | 2, 0 | 0 | 0 | 0 | 0 | 0 | 0 |

**OpenCode, the sixteen cells.**

| cell | turns | conversation requests, bytes | memories listed, of them the user's rules | extraction calls, bytes | queue rows | the block: requests, bytes | summarizer calls, bytes | requests with a summary | `eidnara_reduce` offered in |
|---|---|---|---|---|---|---|---|---|---|
| 1111 | 26 | 34, 4,444,707 | 7, 5 | 35, 1,033,651 | 87 stored | 19, 12,361 | 4, 662,317 | 4 | 34 |
| 1110 | 27 | 35, 5,335,364 | 7, 5 | 38, 1,153,715 | 94 stored | 20, 12,480 | 0 | 0 | 0 |
| 1011 | 26 | 34, 4,432,119 | 7, 5 | 35, 1,032,668 | 87 stored | 0 | 4, 661,927 | 4 | 34 |
| 1010 | 27 | 35, 5,322,650 | 7, 5 | 38, 1,154,198 | 94 stored | 0 | 0 | 0 | 0 |
| 0111 | 26 | 34, 4,428,634 | 2, 0 | 0 | 0 | 0 | 4, 655,643 | 4 | 34 |
| 0011 | 26 | 34, 4,428,668 | 2, 0 | 0 | 0 | 0 | 4, 656,504 | 4 | 34 |
| 1101, 1100, 1001, 1000 | 27 | 35, 5,319,161 (5,319,126 in 1101) | 2, 0 | 0 | 94 waiting, 659,520 bytes of text | 0 | 0 | 0 | 0 |
| 0110, 0101, 0100, 0010, 0001, 0000 | 27 | 35, 5,319,161 | 2, 0 | 0 | 0 | 0 | 0 | 0 | 0 |

OpenCode adds 4 title requests of its own in every cell. The two memories of the cells without capture are the agent's own (`eidnara_memory`); the note and the search answer in every cell. The day is two turns longer where nothing folds, because the script's long session goes on to eight long turns; that moves the extraction calls (35 against 31) and nothing that is stored. Where OpenCode's conversation bytes differ by 34 or 35 between two cells of one line, it is one byte a request: its requests carry the path of the rig's temporary directory, whose name is a character longer in some lanes.

**The product's own model calls, a day** (what the four capabilities start by themselves): all four on, 36 in Pi (31 extraction, 5 summarizer; 1,706,780 bytes sent) and 39 or 40 in OpenCode (35 or 36 and 4; 1,695,968); capture with the summarizer's switch and no edits (1110, 1010), 35 [38], all extraction; fold without capture (0111, 0011), 5 [4], all summarizer; every other combination, 0. No statement-reading, classifier, researcher or review call in any cell (all off or default by setup).

**The same build against itself.** Each cell was run twice on fresh roots. Of the 3,604 figures of the two fingerprints (counts, bytes, marked words by file, rows by table, the status's and the list's lines) 3,478 are alike. Those that differ: the bytes of the summarizer's requests in the 8 cells that have any (826,662 against 829,577 in `pi-1111`, 0.35 percent; each request carries examples from other projects that differ from call to call); the extraction calls of one cell (`oc-1111`, 35 against 36, 1.1 percent of the bytes); a time of day in one status sentence; the names of content-addressed files and the word counts in OpenCode's own write-ahead log. Every count of memories, rules, blocks, summaries, segments, queue rows and table rows that the two tables and the findings cite is alike in both runs. Differences between cells below 1.2 percent of request bytes are therefore not claimed.

**The switches.** The four keys are the ones the README's table of keys names (`memory.auto_capture`, `memory.auto_inject.enabled`, `history_summarizer.disable`, `compaction.enabled`). What I could not find, and what did more than its name, stands in `OUTSIDE-explore-none-alone`: no key for summaries without edits, for edits without summaries, or for capture under `history_summarizer.disable: true`; `history_summarizer.disable` also stops capture's storing and takes `eidnara_reduce` away; `memory.auto_inject.enabled` selects among capture's statements alone.

**Limits of the whole run.** A scripted model: the records show what the product does with what a model answers, not what a real model answers, extracts or summarizes; the extractor of the script takes each whole typed sentence that holds "always" or "never", the summarizer quotes the first 60 characters of each message in the matrix and keeps to the prompt's rules in the cells of the worst interaction. One day of 25 to 27 turns with one long session, turns of 80 KB, a model of 200,000 tokens at four bytes a token; no session reached the window, so OpenCode's stop at the window with edits off (seat h229) is not in this run. The four switches were set in the user file before the first start and not turned during the day. OpenCode ran without a terminal. The 48 hours, 7 and 30 days of the README were not waited for. `memory.enabled`, `"enabled": false`, a `principal`, the project's file, source capture, the reviewer and the statement reading were not part of the matrix. Words in files are counted in plain bytes. No time was measured: the spread above is of counts and bytes.

**Decisions that changed what the bet delivers.** (1) "Summarization off" is `history_summarizer.disable: true` with the model still named, and "history edits off" is `compaction.enabled: false`: the README names these two keys for the two halves of context management, and the unset model is seat h229's cell. (2) The checkout was moved from `ec3143933` to the default branch's tip `d8ffb485e` before anything was read or built: the system is its tip. (3) Seat h229's and h252's rig was taken from their branches and changed, in place of a new proxy: the hour went into two runs of every cell. (4) "The tool mode's two" was read as the README's two launches (a mapped project, a workspace alone), with a third launch that asks for `write` under version 2. (5) The worst interaction was chosen by harm that nothing reports, not by the size of the difference: the largest differences (capture under the summarizer's switch, summaries under edits) are in the README and in the status. (6) The prototype changes the summarizer's request and not the block: the smaller change, model-bound; the other is named in its finding. (7) By the lead's note of 18:02 on the disk, each cell's data root was removed when its day ended; its `context` directory (2 to 9 MB) and its record are kept.
