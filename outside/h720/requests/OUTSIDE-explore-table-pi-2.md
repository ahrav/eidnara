OUTSIDE explore: the result table, Pi, part 2 of 2 (two hands on one history)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h720 (explore, fields), for O5.3: two hands on one history, Pi. Tree `origin/main` at `9ce5dd13d177efcd20cb30f1bd67886ccd610225`; Pi 1.10.0 in process with the real plugin, the fixture daemon (debug build), a scripted faux model; host x86_64. Run from `packages/e2e-tests` on the branch `eid-outside/eid-1/outside-h720-fields`: `bun outside-h720/driver.ts <out> <scratch> '^(?!Z-)' 12`, `bun outside-h720/analyse.ts <out>`, `bun outside-h720/table.ts <research> tip <out>`. 80 cells, each run once for this table and once more for the comparison of request `OUTSIDE-explore-lines`, with the same verdicts.

How to read it. A cell is one session of 80 stored messages ("message N body", odd ones hers) whose answers say 172,000 of 200,000 tokens. Eidnara's edit is the fold of messages 1 to 56: chosen by the pass of prompt 81, written by the summarizer, shown in the request of prompt 83, written into Pi's file at that turn's end, named as the boundary by the pass of prompt 85. Her acts: `tree deep` is `/tree` back to prompt 41, inside the folded messages; `tree last` back to her newest prompt; `fork` a new session at her newest prompt; `compact` her `/compact`, `compact words` with instructions; `abort` Escape in the model's answer; `retry` the provider's error, which Pi sends again; `model` a switch of the model; `second` the same session file in a second Pi process. "Held": every message of her branch stands in the request once and in her order, as itself or under one summary, and no summary stands for a message that she took back. The words: `H` is a message with `<session-history>` (Eidnara's, or Pi's record of a compaction that holds it), `u?` is "(no new content since last materialization)", `a?` an answer without text, a number is a message itself, `summaries a-b` are the ranges that the history tells. Not in these two parts: the cut of a tool's output as Eidnara's edit, which part 4 holds. Not walked: the block at the top as Eidnara's edit; Pi's terminal interface (the session interface was driven).

| cell | pair | moment of her act | held or not | the request behind her act (the first that did not hold, where one did not) | the request at the next start |
|---|---|---|---|---|---|
| D6-prompts-with-no-pause-behind-the-applying-turn | fold × prompts with no pause behind the applying turn | no pause behind the turn that applies the fold | held | 31 messages: H u? 57-85 / summaries 1-56 | 35 messages: H u? 59-91 / summaries 1-56,57-58 |
| D7-prompt-20-ms-behind-the-applying-turn | fold × prompt 20 ms behind the applying turn | 20 ms behind the turn that applies the fold | held | 31 messages: H u? 57-85 / summaries 1-56 | 35 messages: H u? 59-91 / summaries 1-56,57-58 |
| M1-tree-deep | fold × tree deep | before the fold is chosen | held | 43 messages: H u? 1-40 201 / no summary | 33 messages: H u? 19-40 201-209 / summaries 1-16,17-18 |
| M2-tree-deep | fold × tree deep | while the summary is written | held | 43 messages: H u? 1-40 201 / no summary | 31 messages: H u? 19-40 201-207 / summaries 1-18 |
| M3-tree-deep | fold × tree deep | fold applied, not yet confirmed | held | 43 messages: H u? 1-40 201 / no summary | 31 messages: H u? 17-40 201-205 / summaries 1-16 |
| M4-tree-deep | fold × tree deep | right behind the confirmation | held | 43 messages: H u? 1-40 201 / no summary | 31 messages: H u? 17-40 201-205 / summaries 1-16 |
| M1-tree-last | fold × tree last | before the fold is chosen | held | 81 messages: H u? 1-78 201 / no summary | 33 messages: H u? 57-78 201-209 / summaries 1-54,55-56 |
| M2-tree-last | fold × tree last | while the summary is written | held | 83 messages: H u? 1-80 201 / no summary | 31 messages: H u? 59-80 201-207 / summaries 1-56,57-58 |
| M3-tree-last | fold × tree last | fold applied, not yet confirmed | held | 27 messages: H u? 59-82 201 / summaries 1-56,57-58 | 19 messages: H u? 71-82 201-205 / summaries 1-56,57-58,59-70 |
| M4-tree-last | fold × tree last | right behind the confirmation | held | 31 messages: H u? 57-84 201 / summaries 1-56 | 33 messages: H u? 59-84 201-205 / summaries 1-56,57-58 |
| M1-fork | fold × fork | before the fold is chosen | held | 81 messages: H u? 1-78 201 / no summary | 33 messages: H u? 57-78 201-209 / summaries 1-54,55-56 |
| M2-fork | fold × fork | while the summary is written | held | 83 messages: H u? 1-80 201 / no summary | 31 messages: H u? 59-80 201-207 / summaries 1-56,57-58 |
| M3-fork | fold × fork | fold applied, not yet confirmed | held | 85 messages: H u? 1-82 201 / no summary | 31 messages: H u? 59-82 201-205 / summaries 1-58 |
| M4-fork | fold × fork | right behind the confirmation | NOT in 3 of 6 | 33 messages: H u? H 56-84 201 / summaries 1-56 (NOT: twice 56) | 37 messages: H u? H 56-84 201-205 / summaries 1-56 (NOT: twice 56) |
| M1-compact | fold × compact | before the fold is chosen | held | 83 messages: H u? 1-81 / no summary | 33 messages: H u? 59-89 / summaries 1-56,57-58 |
| M2-compact | fold × compact | while the summary is written | held | 85 messages: H u? 1-83 / no summary | 31 messages: H u? 61-89 / summaries 1-56,57-60 |
| M3-compact | fold × compact | fold applied, not yet confirmed | held | 31 messages: H u? 57-85 / summaries 1-56 | 33 messages: H u? 59-89 / summaries 1-56,57-58 |
| M4-compact | fold × compact | right behind the confirmation | held | 33 messages: H u? 57-87 / summaries 1-56 | 35 messages: H u? 59-91 / summaries 1-56,57-58 |
| M1-compact-words | fold × compact words | before the fold is chosen | held | 83 messages: H u? 1-81 / no summary | 33 messages: H u? 59-89 / summaries 1-56,57-58 |
| M2-compact-words | fold × compact words | while the summary is written | held | 85 messages: H u? 1-83 / no summary | 31 messages: H u? 61-89 / summaries 1-56,57-60 |
| M3-compact-words | fold × compact words | fold applied, not yet confirmed | held | 31 messages: H u? 57-85 / summaries 1-56 | 33 messages: H u? 59-89 / summaries 1-56,57-58 |
| M4-compact-words | fold × compact words | right behind the confirmation | held | 33 messages: H u? 57-87 / summaries 1-56 | 35 messages: H u? 59-91 / summaries 1-56,57-58 |
| M1-abort | fold × abort | before the fold is chosen | held | 85 messages: H u? 1-80 301 a? 303 / no summary | 35 messages: H u? 61-80 301 a? 303-304 81-89 / summaries 1-58,59-60 |
| M2-abort | fold × abort | while the summary is written | held | 87 messages: H u? 1-82 301 a? 83 / no summary | 33 messages: H u? 61-82 301 a? 83-89 / summaries 1-56,57-60 |
| M3-abort | fold × abort | fold applied, not yet confirmed | held | 33 messages: H u? 57-84 301 a? 85 / summaries 1-56 | 35 messages: H u? 59-84 301 a? 85-89 / summaries 1-56,57-58 |
| M4-abort | fold × abort | right behind the confirmation | held | 35 messages: H u? 57-86 301 a? 87 / summaries 1-56 | 37 messages: H u? 59-86 301 a? 87-91 / summaries 1-56,57-58 |
| M1-retry | fold × retry | before the fold is chosen | held | 85 messages: H u? 1-80 301-303 / no summary | 33 messages: H u? 63-80 301-304 81-89 / summaries 1-60,61-62 |
| M2-retry | fold × retry | while the summary is written | held | 87 messages: H u? 1-82 301-302 83 / no summary | 31 messages: H u? 63-82 301-302 83-89 / summaries 1-56,57-62 |
| M3-retry | fold × retry | fold applied, not yet confirmed | held | 31 messages: H u? 59-84 301-302 85 / summaries 1-56,57-58 | 31 messages: H u? 63-84 301-302 85-89 / summaries 1-56,57-58,59-62 |
| M4-retry | fold × retry | right behind the confirmation | held | 33 messages: H u? 59-86 301-302 87 / summaries 1-56,57-58 | 31 messages: H u? 65-86 301-302 87-91 / summaries 1-56,57-58,59-64 |
| M1-model | fold × model | before the fold is chosen | held | 83 messages: H u? 1-81 / no summary | 33 messages: H u? 59-89 / summaries 1-56,57-58 |
| M2-model | fold × model | while the summary is written | held | 85 messages: H u? 1-83 / no summary | 31 messages: H u? 61-89 / summaries 1-56,57-60 |
| M3-model | fold × model | fold applied, not yet confirmed | held | 29 messages: H u? 59-85 / summaries 1-56,57-58 | 33 messages: H u? 59-89 / summaries 1-56,57-58 |
| M4-model | fold × model | right behind the confirmation | held | 31 messages: H u? 59-87 / summaries 1-56,57-58 | 35 messages: H u? 59-91 / summaries 1-56,57-58 |
| M1-second | fold × second | before the fold is chosen | held | 27 messages: H u? 57-81 / summaries 1-56 | 21 messages: H u? 71-89 / summaries 1-56,57-68,69-70 |
| M2-second | fold × second | while the summary is written | held | 85 messages: H u? 1-83 / no summary | 31 messages: H u? 61-89 / summaries 1-56,57-60 |
| M3-second | fold × second | fold applied, not yet confirmed | held | 31 messages: H u? 57-85 / summaries 1-56 | 33 messages: H u? 59-89 / summaries 1-56,57-58 |
| M4-second | fold × second | right behind the confirmation | held | 33 messages: H u? 57-87 / summaries 1-56 | 35 messages: H u? 59-91 / summaries 1-56,57-58 |
