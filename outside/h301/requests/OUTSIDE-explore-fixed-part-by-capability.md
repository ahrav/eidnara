OUTSIDE explore: what each capability costs before the person types a word, and what stays in every request with none of the four on

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h301 (explore, system), "the small window", default branch at `a611e993f`, host x86_64, Pi 1.10.0 and OpenCode 1.19.6 behind a scripted model; the rig and the day are in `OUTSIDE-explore-table-1`, the tables by kind in `OUTSIDE-explore-table-4`. Tokens by ai-tokenizer 1.0.6 `claude`, in the first request of a session, before any answer; the second run of the build differs by 1 to 4 tokens.

### What I saw: the fixed part, by capability

| what is on | Pi: Eidnara's tokens in request 1 | OpenCode: Eidnara's tokens in request 1 |
|---|---|---|
| the harness alone (its own system text and tools, no plugin) | 0 beside 1,468 of Pi's | 0 beside 7,551 of OpenCode's |
| the product with none of the four | 449 | 1,602 |
| tool access alone (`eidnara_search`) | 896 | 2,045 |
| memory writes alone (`eidnara_memory`, `eidnara_note`) | 1,968 | 3,047 |
| capture's block alone (29 rules) | 1,841 | 2,997 |
| history editing alone (the fold, `eidnara_reduce`) | 842 | 2,608 |
| the four together | 4,205 | 5,887 |

As a share of the declared window the four together are 53 percent (Pi) and 74 percent (OpenCode) at 8,000 tokens, 26 and 37 percent at 16,000, 13 and 18 at 32,000, 7 and 9 at 64,000, 2 and 3 at 200,000. None of these parts scales with the window: the same 4,205 and 5,887 tokens stand in request 1 at every one of the six windows, and the tool list and the guidance got smaller in 0 of 72 cells at any turn of the day.

By kind, the four together: Pi 2,591 tokens of tool definitions (`eidnara_memory` 887, `eidnara_note` 633, `eidnara_search` 448, `eidnara_reduce` 392, `todowrite` 231), 200 of guidance, 1,392 of block; OpenCode 2,281 of tool definitions (`eidnara_memory` 861, `eidnara_note` 583, `eidnara_search` 442, `eidnara_reduce` 395), 2,192 of guidance, 1,392 of block. The two memory-write tools are the most expensive capability to list: 1,520 tokens in Pi, 1,444 in OpenCode, more than the search tool and the reduce tool together.

### What I saw: what stays with none of the four on

- **OpenCode: 1,584 tokens of guidance in every request, whatever is listed.** With every tool of Eidnara's taken out at the harness, the block off and the fold off, the system text still carries the section `## Eidnara` with 1,584 tokens (2,192 with the fold on). In that request the section names `eidnara_memory` 12 times and `eidnara_search` 12 times while neither is in the tool list (`grep -o` over the system text of `r1/opencode-none-w32000/requests/turn-1-request-*.json`; the list holds OpenCode's eleven tools alone). Seat h252 reported the mentions; the measurement adds their cost. At 16,000 tokens these 1,592 tokens are a tenth of the window and they change the day: the harness alone compacts 49 times and makes 291 model requests in the 100 turns; with the product and none of the four it compacts 567 times and makes 1,335 requests (both runs alike), and the person's typed messages that stand whole in the mean request fall from 2.2 to 1.0. Behind 446 of those 567 summary requests the next request was no smaller than the one before, 1,136,784 tokens of summary requests that changed nothing (`bun outside/h301/rig/compaction-effect.ts outside/h301/runs/r1/opencode-none-w16000`; at 16,000, 0 of 49 with the harness alone and 8 of 64 with tool access alone; in no other cell of the matrix that runs its day, and in the cells at 8,000 that never answer a turn): the added 1,592 tokens put the harness where its own compaction cannot get under its own line.
- **Pi: a fifth tool and its rules.** The plugin registers `todowrite` (231 tokens) in every arm and Pi puts 200 tokens of rules for it into the system text; nothing of the four switches it. Pi's own `write` definition is 13 tokens shorter with the plugin.
- **In both: a frame of 18 tokens** (an empty `<session-history>` tag and the placeholder message) in every request with the block and the fold off.

### Where it stands

- OpenCode's section: the prompt surface of `packages/opencode-plugin/src/shared/prompt-surface.ts` and `prompt-surface-runtime.ts`, added to the system text whatever `tools` the harness lists; the light preset (`prompt_surface.default: "light"`) brings the section to 1,397 tokens with none of the four and 1,656 with the fold, and the four tools to 1,475 (measured, run `light-f`).
- Tools: `packages/opencode-plugin/src/plugin/tool-registry.ts` registers the four once per process; only `eidnara_reduce` follows a switch (`compaction.enabled`). The schema's own note on `prompt_surface` says tool descriptions follow the default preset because they are registered once.
- Pi: `registerEidnaraTools` and `keepsOwnTodowrite` in `packages/pi-plugin/src/tools`.

### What I would change

1. Write the guidance from the tools that are listed in the request it goes into: a paragraph for a tool only where the tool is there. On this day that takes OpenCode's residue with none of the four from 1,584 tokens toward the frame, and it ends a text that tells the agent 24 times to call tools it does not have.
2. Let the surface follow the window: the light preset where the fixed part is more than a stated share of a stated window (the request `OUTSIDE-explore-one-share` measures one such rule).
3. Say the fixed part once where it is large: at a session's start, where Eidnara's tools, guidance and block are more than a quarter of the window, one line with the numbers.

### Limits

One count (ai-tokenizer's), one memory of 30 rules, the product's defaults but for the arms' switches. A tool taken out at the harness is this seat's reading of "a capability alone", as seat h252's; the product itself names a switch for the block and for the fold only. The compaction counts at 16,000 are OpenCode's behaviour with a scripted model that answers every summary request with the same 118 tokens.
