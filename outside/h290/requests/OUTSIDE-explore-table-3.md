OUTSIDE explore: table 3 of 4: the four counts, the support table cell by cell, and the check of "The defaults are the measured configuration"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h290 (explore, system), build of the default branch's tip `64398ec5b` on x86_64 (`uname -m`). The build, the day, its commands and its limits stand at the head of `OUTSIDE-explore-table-1.md`; the rows counted here are those of tables 1 and 2.

**What was counted.** 31 defaults that the product reads and that turn something on or set a size, a count or a time: 11 keys that are on, 13 sizes, and 7 with no key in the schema (the plugins' log level, the sorting of statements, the list of changed documents, Pi's list of named files, the user-profile block's budget, the tool mode's deadline and scan bound). Beside them stand 10 defaults (3 on, 7 numbers) that the schema calls accepted without effect.

**1. On, or set, with no figure in any document: 23 of 31.**
- Of the 11 keys that are on, none has an on-against-off figure of its own. Five (`enabled`, `memory.enabled`, `memory.auto_capture`, `memory.auto_promote`, `memory.auto_inject.enabled`) stand under the product's whole figure, which was taken in Pi 0.80.2 on a build of 2 December; six have none at all (`memory.auto_search.enabled`, `compaction.enabled`, `system_prompt_injection.enabled`, `temporal_awareness`, `todowrite.enabled`, `todowrite.overlay`). No figure of any kind was taken in OpenCode, so there all nine keys that act have none.
- Of the 13 sizes, 12 have none; `memory.injection_budget_tokens` has one, against a smaller block.
- Of the 7 with no key, 5 have none; the sorting (D1, D2) and the list of changed documents (D19) have one.
- So 3 of 31 have a figure of their own, 5 share the product's whole figure, 23 have none.

**2. A figure that my run contradicts: 0.** Three agree in direction: the harness alone answers 2 of 4 where Eidnara answers 4 of 4; a smaller block answers less (7, 4, 1 of 11 at 4,000, 2,000, 500); the ten keys "accepted without effect" move nothing. One figure my run could not meet: D2's "0.95 calls ... per fed session" for the sorting, against 96 calls on my day that fills the block, where the driver waits behind every statement.

**3. Changed nothing that I could measure: 11 of 31.** Six were exercised and did not bind on the day (`memory.auto_search.score_threshold`, `memory.auto_search.min_prompt_chars`, `protected_tags`, `history_budget_percentage`, `cache_ttl`, `history_summarizer.context_limit_tokens`); four the day cannot reach (`clear_reasoning_age`: no reasoning; `toast_duration_ms` and `todowrite.overlay`: no terminal; `context_researcher.timeout_ms`: no `/eidnara-aug`); `temporal_awareness` moves a few hundred bytes behind a wait of more than five minutes and nothing without one. Not run at all: the list of changed documents, the user-profile block (none appeared), the tool mode's two sizes.

**4. Cost more than they gave on my day: 5, and 2 whose sign hangs on the cache.** With the same 4 of 4, turning it off or to its lighter form sent fewer bytes: `system_prompt_injection.enabled` in OpenCode (-6.5%), `project_docs.files` (-2.3% and -5.0%), `prompt_surface.default` (-2.2% and -3.1%), `todowrite.enabled` in Pi (-2.0%), and the log level `debug` (316,349 and 229,552 bytes of log a day against 0). `compaction.enabled` and the threshold of 65 save bytes as the comparison counts them and cost more than no fold once a repeated beginning is priced as a cache prices it. All of this stands under the limit that the scripted model follows no instruction and no list: these five could cost on my day and could not earn. `memory.auto_search.enabled` changed no task and less than half a percent of the bytes either way on the day, and earned one task of five on a longer day at half the threshold, where a note had left the request. What earned on the day: `memory.enabled`, `memory.auto_capture`, `memory.auto_promote` and `memory.auto_inject.enabled`, each 2 of the day's 4 tasks.

**The lead's list, with where each stands.**
- On in one harness, off in the other, with no word why: the guidance text (the word, in D9, is for Pi's side alone); Pi's list of named files (table 2). `todowrite` has its word in the README.
- A default size that no run was made at: the block's budget where it is full against a larger one; the fold threshold, which has no figure at any value.
- A cell that says "yes" where my run says no: none. The one run behind the third harness's cell ends red behind its calls (`OUTSIDE-explore-tool-only-run-ends-red.md`).
- Named and not read, or the reverse: the schema names 30 keys that nothing reads and says so of each, and my run agrees for the ten that have a default. The reverse: `EIDNARA_LOG_LEVEL` and `EIDNARA_LOG_PATH` are read and the README names neither; five settings of the daemon have no key at all (table 2).
- Two defaults that cancel: capture and folding are on and do nothing while the summarizer's model, a third default, is unset (the harness files say so); the search hint speaks for a fragment that the history block of the same request still holds; the user-profile block has a budget and no source.

**The support table, cell by cell.** The cells are those of `packages/e2e-tests/harnesses/{opencode,pi,claude-code}.json`; the README's table gives one word a harness.

| Harness | Capability | The cell | A test or run of the repository that shows it | My day |
|---|---|---|---|---|
| OpenCode | tool access | yes | `tests/compare-scripted.test.ts` ("scores each means and age as worked out ahead of the run": one `eidnara_search` call); `tests/payload-fused-search.test.ts` (needs a built payload) | 4 of 15 offered tools are Eidnara's; the last task's search is answered in every run |
| OpenCode | memory writes | yes, by the plugin's own tool | `tests/memory-epoch-opencode.test.ts`; `tests/payload-gateway-memory.test.ts` (needs a payload) | not run: the scripted model writes no memory |
| OpenCode | automatic capture | yes, once a summarizer is named; default `memory.auto_capture` | `tests/standing-rules-opencode.test.ts` ("stands in the first request") | 47 capture calls, 6 statements stored; capture off: 0; no summarizer: 94 queue entries wait (two a turn) |
| OpenCode | history editing | yes, once a summarizer is named; default `compaction.enabled` | `tests/standing-rules-opencode.test.ts` ("stands in each request behind a fold"); `tests/rust-fold-under-pressure.test.ts` | 6 summarizer calls and a history block of 8,091 bytes; folding off or no summarizer: none |
| Pi | tool access | yes | `tests/pi-smoke.test.ts` (the tools are registered); `tests/payload-fused-search.test.ts` | 5 of 9 offered tools are Eidnara's; the last task's search is answered in every run |
| Pi | memory writes | yes, by the plugin's own tool | `tests/memory-epoch-pi.test.ts`; `tests/payload-gateway-memory.test.ts` | not run |
| Pi | automatic capture | yes, once a summarizer is named | `tests/standing-rules-pi.test.ts`; `tests/typed-capture-pi.test.ts` | 47 capture calls, 6 stored; off: 0; no summarizer: 94 queue entries wait |
| Pi | history editing | yes, once a summarizer is named | `tests/pi-rust-folding.test.ts`; `tests/standing-rules-pi.test.ts` | 4 summarizer calls, a history block of 5,202 bytes; off: none |
| Claude Code 2.1.358 | tool access | yes, Find and Read by the tool mode | `scripts/run-tool-only-harness.ts` (the file's note: "No test starts this harness"); the tool mode alone: `crates/daemon/tests/portable_gateway/tools.rs` | run 3 times here: both calls answered, and the script ends with status 1 on its last check |
| Claude Code 2.1.358 | memory writes, automatic capture, history editing | no | by the tool mode's listing of two read-only tools; no run shows an absence | not run |

Tool access and memory writes carry no `default` member in the files, and no key turns either off by itself: with `memory.enabled` false my runs still offer the same 15 and 9 tools. No figure of mine is of the tool mode: the comparison's driver refuses a harness of that kind with Eidnara's means (`checkHarness` in `packages/e2e-tests/src/ab-eval/compare.ts`: "the harness ... is given no tool mode of eidnara-host"), so the third row has the tool-only script alone.

**"The defaults are the measured configuration" (README).** The schema of the branch that DECISIONS D13 names as the evaluation's pin (`origin/eval/w15`, `5820ee202`, 4 December; the README's figures are of a build of 2 December) against the tip's, by `bun outside/h290/rig/schema-leaves.ts` on both: no key that stood then has another default now; 10 keys were added since (`principal`, `retention.transient_tools`, `memory_reviewer.review`, `memory.pasted_text.enabled`, `memory.statement_reading.enabled`, `.model` and `.changes`, and their three containers), each off or unset, or the mode of a feature that is off (`memory_reviewer.review`). So for the keys the sentence holds. What it leaves unsaid stands two sections further down in the README itself: the figures are of Pi 0.80.2, and "Eidnara has changed since, and the figures were not measured again on this release".
