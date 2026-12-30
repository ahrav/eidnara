OUTSIDE use: of the four switches the status names two; whether the block is on stands in no status, the search hint's switch on no surface, and Pi's doctor passes over `compaction.enabled`

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h331 (use, usability), host x86_64, a build of the default branch at `e35d9790bf180de42d7945097c2d78759d98acc8`, Pi 1.12.0 and OpenCode 1.19.6 behind a scripted model. All sixteen combinations of the four switches were set in the user file as the README's table of keys names them (capture `memory.auto_capture`; what is selected into the context by itself `memory.auto_inject.enabled` and `memory.auto_search.enabled`, both set together; summaries `history_summarizer.disable`; history edits `compaction.enabled`), each in Pi and in OpenCode, each twice on fresh roots (`bun hour16.ts`, 64 hours, records `out/<pi|oc>-<combo>-r<1|2>.json`). In each hour `/eidnara-status` was read four times, `/eidnara-memory-mark list` twice and `eidnara doctor --harness <harness>` once; the doctor was read whole a second time for all 32 cells of the first run (`out/doctor/<cell>.txt`). I asked of each surface: does it tell a person which of her four switches is off.

**Which surface names which switch (16 cells a harness; counts are cells of the first run, the second run alike).**

| the switch set off | `/eidnara-status`, Pi | `/eidnara-status`, OpenCode | `eidnara doctor`, Pi | `eidnara doctor`, OpenCode | `/eidnara-memory-mark list` |
|---|---|---|---|---|---|
| `memory.auto_capture` (8 cells) | 8: "Automatic capture is off: it takes nothing from what you say in this session now." | 8: the same sentence | 8: "Memory switches: … holds … memory.auto_capture: false." | 8: the same line | 0 |
| `memory.auto_inject.enabled` (8 cells) | 0 name it; 2 show it by one word (below) | 0 | 8: "Memory switches: … holds memory.auto_inject.enabled: false" | 8: the same line | 8: "\"block\": it can enter the block, but no session is given it now: memory.auto_inject.enabled was off when this plugin was loaded." |
| `memory.auto_search.enabled` (the same 8 cells) | 0 | 0 | 0 | 0 | 0 |
| `history_summarizer.disable: true` (8 cells) | 8: "**Compaction:** disabled (history_summarizer.disable is true). …", and with capture on the memory line's "N messages wait … history_summarizer.disable is true: no history is folded, no memory is taken from new messages …" | 8: the same, and three lines of "Fold Authority" | 8: "history_summarizer.disable is true: no history is folded, …" | 8: "Fold authority: Eidnara does not fold (history_summarizer.disable is true: …)" | 0 |
| `compaction.enabled: false` (8 cells; in 4 of them the summarizer's key is off too and is the one cause named) | 4 of the 4 where it is the one cause: "**Compaction:** disabled (compaction.enabled is false). Pi's own compaction, if it is on, owns the context window." | 4 of 4 | **0 of 8** | 4 of 4: "Fold authority: OpenCode's native compaction folds (compaction.enabled is false)" | 0 |

**The block.** Of the 256 status texts of the 64 hours, 0 hold `auto_inject`, `auto_search`, `project-memory` or the word hint (`jq` over every `… /eidnara-status` step of `out/*-r[12].json`, then `grep -c -i`). The status of the later session S2, taken where the first request had the block (cell 1111: 586 bytes with the two typed rules) and where it had none (cell 1011), differs as follows (`diff` of the two texts with the cell's name taken out):

```
Pi:        < - Usage: 4,780 / 150,000 tokens          > - Usage: 4,631 / 150,000 tokens
           < - Memories: 3, 1+ by search alone         > - Memories: 3 by search alone
OpenCode:  < - Usage: 13,101 / 150,000 tokens          > - Usage: 12,952 / 150,000 tokens
```

So OpenCode's status says nothing by which a person tells the two apart (it has no "Memories" line at all), and Pi's says "by search alone", the same words it has where the block is on and nothing was captured (cell 0111: "- Memories: 1 by search alone"; 12 of Pi's 16 cells end on that same line, 6 with the block on and 6 with it off). In the eight cells with the block on and nothing to put into it (capture off, or the summarizer's key off) no surface says that the block is on and stays empty: the list's line reads "\"block\": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on." above 0 lines that carry the word. The explicit memory tool, the one road that stores in all sixteen cells, answers in all of them with the same note (32 of 32 hours of the first run, byte for byte): "Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on." In 14 of the 16 cells a typed sentence is not given to a later session (the table, `OUTSIDE-use-table-1`), and the note does not say which of the two is off, though the list of the same plugin does.

**The search hint.** `memory.auto_search.enabled: false` stood in 16 user files a run. The doctor's line "Memory switches" names the two other keys of `memory` that are false and not this one (`grep -l auto_search out/doctor/*.txt`: no file), the status and the list never name it, and the hint itself stood in 0 of 2,608 conversation requests of the 64 hours, with the switch on or off (the long session had four stored segments and three requests behind its first summary; seat h279 saw none in 134 days either). A person who sets it has no surface that confirms it and no request that shows it.

**Pi's doctor and `compaction.enabled`.** `grep -l 'compaction.enabled' out/doctor/pi-*.txt` names no file; `out/doctor/pi-0010-r1.txt` (capture off, block off, summaries set on, edits off) has 21 lines, and these are the ones that are no PASS and name no path of the installation:

```
●  INFO Memory switches: …/eidnara.jsonc holds memory.auto_inject.enabled: false and memory.auto_capture: false.
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. …
●  INFO Daemon stopped (not_running). …
└  Doctor complete
```

The same file's OpenCode doctor says "Fold authority: OpenCode's native compaction folds (compaction.enabled is false)". In a cell with all four off both doctors end "Summary: PASS … / WARN 0 / FAIL 0" (OpenCode: "Everything looks good! ✨"), which is right as a check of the installation and tells a person nothing she could mistake; the gap is the one key in the one harness.

**Where it stands.** The status: `packages/pi-plugin/src/commands/eidnara-status.ts` and `packages/opencode-plugin/src/hooks/context/command-handler.ts` (the lines around L369); the count's words: `packages/opencode-plugin/src/shared/rpc-types.ts` L154 (`by search alone`); the list's legend already reads the load's `memory.auto_inject.enabled`. The tool's note is one constant for every configuration.

**The decisions.** `docs/DECISIONS.md` names neither key (`grep -c auto_inject` and `grep -c auto_search`: 0 and 0) and holds no entry on what the status or the doctor says of the block, of the hint or of `compaction.enabled`, so none of this is a recorded choice.

**What I would change.** One line in the status of both harnesses for the block, as there is one for capture ("The block: on" / "off (memory.auto_inject.enabled is false): memories are found by search alone", and where it is on and holds nothing, why), with the search hint's switch beside it; `memory.auto_search.enabled` in the doctor's "Memory switches"; `compaction.enabled` in Pi's doctor as OpenCode's has it; and the memory tool's note takes the list's knowledge: where capture or the block is off it says so in place of "while memory capture and the block are on".

**Limits.** A scripted model; the status of OpenCode was read through its server without a terminal, so the sidebar of its terminal is not in the records. The two memory keys of "select" were always set together, so the table's rows 2 and 3 come from the same eight cells.
