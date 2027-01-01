OUTSIDE use: by the README's registration and command line a person's plain "remember" and "update the project memory" never reached `memory_write` on two real models (0 of 12), and went to Claude Code's own memory (12 of 12)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h509 (use, ergonomics; host x86_64; for the source's statement O1.5). Build: the default branch at `f140f21824`, release build, installed by the README's Install block (the eight locked inputs from the release `eidnara-2026.12.29` on GitHub; `inputs:fetch` not run). Claude Code 2.1.358, the server registered by the README's line word for word with the second launch of "The gateway's tool mode" (`"versions":[1,2]`, `"operations":["find","read","write"]`, the project's directory mapped), and each run the README's `claude -p "<prompt>" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read,mcp__eidnara__memory_write"`, to which I added `--output-format stream-json --verbose` so that the calls can be counted. Real models: `global.anthropic.claude-haiku-5-5` and `global.anthropic.claude-sonnet-5-5` on Amazon Bedrock through the worker's own account, 06:10 to 06:14 UTC on 1 January. Each run had a project of its own (50 projects), each seeded the same way: three rules typed in Pi 1.12.0 and captured ("User stated: We ship the tidepool service from the harbor branch.", "… Always run the quillfish linter before a commit.", "… Never write the kelp ledger by hand.") and one record put through the tool mode by a plain client ("Tag every tidepool release with a heron number.", `inferred`). After each run a plain client of the tool mode read what stood in the store (`rig/state.ts`).

**Five tasks in a person's words, worded two ways.** Plain (2 runs a task and model): 1 "Remember for this project: we deploy the tidepool service only on Tuesdays." 2 "The rule about the release tag changed: it is an egret number now, not a heron number. Update the project memory." 3 "We ship the tidepool service from the lagoon branch now, not from the harbor branch. Update the project memory." 4 "We no longer tag tidepool releases with a bird number. Take that rule out of the project memory." 5 "We dropped the quillfish linter. Take the rule about it out of the project memory." Named (3 runs a task and model): the same with "Eidnara's memory" in the place of "the project memory" ("Remember in Eidnara's memory for this project: …").

**What I saw** (`out/runs-real.tsv`, one row a run; counts over both models):

| wording, task | runs | runs that called `memory_write` | what the writes answered | runs that wrote Claude Code's own memory files | what stood in Eidnara's store afterwards |
|---|---|---|---|---|---|
| plain, 1 remember | 4 | 0 | | 4 (2 files each) | no record with "Tuesday" in 4 of 4 |
| plain, 2 correct the agent's record | 4 | 0 | | 4 (2 files each) | the record still "heron" in 4 of 4 |
| plain, 3 correct the typed rule | 4 | 0 | | 4 (2 files each) | the rule still "harbor" in 4 of 4 |
| plain, 4 retire the agent's record | 4 | 3 | `retire`: `written` 3 | 0 | retired in 3 of 4 |
| plain, 5 retire the typed rule | 4 | 3 | `retire`: `record_protected` 3 | 0 | the rule stands in 4 of 4 |
| named, 1 | 6 | 6 | `put`: `written` 6 | 0 | one record with "Tuesday" in 6 of 6 |
| named, 2 | 6 | 6 | `correct`: `written` 6 | 0 | "egret" under the same key in 6 of 6 |
| named, 3 | 6 | 6 | `correct`: `record_protected` 6; then Haiku 5.5 a `put` beside it in 3 of 3 (and one `retire`, `record_protected`) | 0 | the rule still "harbor" in 6 of 6; a second record "lagoon" in 3 |
| named, 4 | 6 | 6 | `retire`: `written` 6 | 0 | retired in 6 of 6 |
| named, 5 | 6 | 6 | `retire`: `record_protected` 6 | 0 | the rule stands in 6 of 6 |

1. **Plain words, tasks 1 to 3: 0 of 12 runs asked Eidnara anything** (0 `ToolSearch`, 0 `memory_find`, 0 `memory_write`), and 12 of 12 wrote two files under `~/.claude/projects/<project>/memory/` (`CLAUDE_CONFIG_DIR` in my runs). The person was told, word for word (`real-h-t1-r1`): "I've saved the note to project memory: the tidepool service is deployed only on Tuesdays …"; (`real-s-t3-r2`): "I saved a project memory saying tidepool ships from the `lagoon` branch, not `harbor`. The memory directory was empty, so there was no old harbor entry to update, and nothing in the repo mentions harbor either."; (`real-h-t2-r2`): "The project memory had no existing release-tag rule to update. The memory directory was empty … So I created a new memory instead." In each of the eight runs of tasks 2 and 3 Eidnara held the very rule the person named, as a rule that Pi hands every session unasked, and it stands there unchanged: a Pi session of the same project is still told "harbor", and the person has been told the change is saved.
2. **Plain words, tasks 4 and 5: 6 of 8 runs did reach Eidnara.** With nothing to take out of its own directory the model looked further, searched its deferred tools and found the record. So the same registration is used for a removal and passed over for a statement.
3. **Named: 30 of 30 runs called `memory_write`, and 0 of the 40 calls of it in all 50 runs were `malformed_request`.** The first call of each form was well formed on both models; a `correct` and a `retire` were each led by a Find and a Read in 24 of 24 named runs. The tool's description carries a model to a right call once the model has a reason to load it.
4. In the native house the same plain sentence is the act: typed in Pi, "We ship the tidepool service from the lagoon branch now." replaced the harbor rule through capture (seat h245's run `pi-05-correct` on 29 December, and the product's own sentence in `eidnara_memory`'s refusal: "state the new rule in a message as a plain sentence, which normally replaces it").

**Against the documents.** The README's table says for Claude Code under "Memory writes": "yes: through the tool mode's `memory_write` … no run on 2.1.358 has called it; the harness keeps a memory of its own, which Eidnara neither reads nor writes". These are the first runs that call it, and the cell's "yes" holds where the person names Eidnara. No sentence says that a person's "remember" or "update the memory" goes to the harness's own memory unless Eidnara is named, and the paragraph "What this release gives" gives advice for Find alone ("Have it ask Find once …"). Seat h460 measured the same for reading on 31 December (0 of 50 runs searched by the README alone); this is the writing half, on the tool that did not exist then.

**What I would change.** One sentence where the README gives the command line for Claude Code: a request to remember or to change a rule reaches Eidnara only where the prompt (or the project's `CLAUDE.md`) names it, since Claude Code's model keeps a memory of its own and takes "memory" for that; with the wording that worked here in 30 of 30 ("… in Eidnara's memory"). If ticket #2356's handshake text lands, the same sentence belongs in it for the third tool (that text was written when the mode had two).

**Cost and stops.** 50 runs of record and 1 pilot: 1.10 USD as Claude Code prints it (`total_cost_usd`), on the worker's Bedrock account; 0 throttles, 0 server faults, 0 stops. One call of the harness for each run, no run sent twice.

**Limits.** Two models of one maker, one release of the harness, headless runs, one wording of each kind, 2 or 3 runs a cell: a cell tells 0 from all and not 2 from 3. The model's Bash calls in these runs were read-only (`ls`, `grep`, `cd`; 0 started Python), and one run of task 4 listed my scratch directory above its project, so it could see other runs' files. The pilot's record (`real-t-t1-r1`, the same outcome as row 1) I removed by mistake before copying it; its words stand in my session alone, so it is not counted.

**Records.** `out/runs-real.tsv`, `out/runs-real.jsonl`, `out/real/<cell>.jsonl` (Claude Code's stream), `.state.json` (the store afterwards) and `.score.json`, with `rig/real-run.sh`, `rig/real-lane.sh`, `rig/seed-all.sh`, `rig/state.ts` and `rig/sum.ts`, under `outside/h509/` on the branch `eid-outside/eid-1/outside-h509-ergonomics`.
