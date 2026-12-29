OUTSIDE use: with memory off the agent is still given both memory tools, and in OpenCode 9,152 characters that tell it to save to memory

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h252 (use, usability), the lead's bet "one capability at a time". The lead asked to look for a memory tool that is listed to the model though writes are off. It is, in both harnesses, in every request; and in OpenCode the system prompt goes on telling the agent to save what it learns with that tool.

**The run.** The default branch at `dceebcec97de25a949d39855d0e9d3b3b5ceecbc`, built and installed by the README's Install block, Pi 1.12.0, OpenCode 1.19.6, host x86_64; seat h229's rig with a scripted model behind a proxy of mine that writes every request to a file. The person of wish 4 ("the product folds my history, and keeps no memory") sets `"memory": { "enabled": false }` in the user file, the key the README's table names ("cross-session memory as a whole"), and works one day of twenty turns in three sessions (cells `pi-w4`, `oc-w4`), then a second day on a root that holds a first day's memory (cells `pi-x4`, `oc-x4`).

**What the model's requests held, counted in the proxy's log** (`peer-j/logs/oc-w4-s1.jsonl`, `-s3`, `-s2`; `peer-i/logs/pi-w4-*.jsonl`):

| | OpenCode 1.19.6, `memory.enabled: false` | Pi 1.12.0, `memory.enabled: false` | as shipped (for comparison) |
|---|---|---|---|
| conversation requests of the day | 27 | 26 | 27 and 26 |
| requests whose tool list holds `eidnara_memory` and `eidnara_search` | 27 of 27 | 26 of 26 | all |
| bytes of the two tools' entries in each request | 3,404 + 1,856 | 3,431 + 1,864 | the same bytes |
| Eidnara's section of the system prompt (`## Eidnara`) | 9,152 characters, 18 lines that name memory, in 19 of the 20 requests the log holds whole (the one without it is the day's first, which went out before the daemon was up) | none (Pi's system prompt holds no section of Eidnara's in any cell, shipped or not) | 9,152 characters in OpenCode, the same text |
| calls of the two tools that the scripted agent made | 5 (3 `eidnara_memory`, 2 `eidnara_search`), 5 refused | 5, 5 refused | 5, 5 answered |

Three of the 18 lines that OpenCode's agent is sent while memory is off, word for word: `This session is a durable working relationship: you carry accumulated project knowledge across many tasks, bugs, and features through memory that persists across restarts.` / `Save facts that future sessions need with \`eidnara_memory\`; retrieve prior knowledge through the capabilities named by the current \`eidnara_memory\` and \`eidnara_search\` contracts.` / `**Save to memory proactively**: If you spent multiple turns finding something (a file path, a DB location, a config pattern, a workaround), save it with \`eidnara_memory\` so future sessions don't repeat the search.`

What each of the 5 calls answered, in both harnesses: `Error: Memory is disabled by configuration (memory.enabled = false in your own file /…/eidnara/eidnara.jsonc). The plugin read this when it was loaded. After a change of the setting, memory is back in a new session in Pi, and in OpenCode once the server is started anew.` Behind a fold the search adds the session's own summaries to that line, as the README says (`A model wrote these summaries. …` / `[messages 1-4] …`). So a model that follows the section it was sent spends a call, is answered `Error:`, and is told how to turn the setting back on, in a session whose owner turned it off.

The same holds for a person who takes the tools out at the harness (wish 1 and wish 3; the README names no key for a tool, so this was a guess): with `"tools": {"eidnara_memory": false}` in `opencode.jsonc` the tool list held no `eidnara_memory` in 24 of 24 requests (cell `oc-w1`), and the section still named `eidnara_memory` 13 times in 16 of the 17 requests that the log holds whole.

**A third text, in Pi.** On the second day with memory off (`pi-x4`, a session of seven turns of 80 KB that was folded), two of the person's messages went to the model with a search hint behind them, in 5 requests: `<eidnara-search-hint>` / `Your memory may contain 1 related fragment:` / `- …` and the closing line that `crates/daemon/src/transform.rs` L11455 gives every hint, `If these fragments seem relevant to the current request, you may run eidnara_search to search project memory for their topic. Otherwise ignore.` The fragments are the session's own summaries, which `memory.auto_search.enabled` (on by default) governs and `memory.enabled` does not; the words are "your memory" and "project memory", and the call they propose is answered `Error: Memory is disabled by configuration …`. OpenCode's requests of the same day held no hint (0 of 21; its fold was published later in the session).

**Where it stands in the code.** The daemon picks the guidance by compaction alone: `crates/daemon/src/prompt_surface.rs` L204 `guidance_asset(preset, variant)` with `GuidanceVariant::Full` and `GuidanceVariant::NoReduce` (`crates/daemon/src/lib.rs` L10227-10229), from `crates/daemon/assets/guidance_primary.txt` and `guidance_no_reduce.txt`; no variant leaves the memory lines out. The plugins register the two tools whatever `memory.enabled` says, and each call refuses (`packages/opencode-plugin/src/shared/kernel-client/client.ts` L437, `nonAvailable(disabled(this.memoryOffSources))`). The README says of this state only "With memory off `eidnara_memory` refuses, and `eidnara_search` has the summaries alone".

**What I would change.** Where the plugin's own load reads memory as off (it knows: "The plugin read this when it was loaded"), leave `eidnara_memory` out of the tool list and send a guidance without the lines on saving to memory, as `NoReduce` leaves out `eidnara_reduce`; keep `eidnara_search` only where the session is folded, with a description that names the summaries alone. Or, the smaller change: one line at the head of the section, "Memory is off in this session: do not call `eidnara_memory`." A test: with `memory.enabled: false` no request's tool list holds `eidnara_memory`, and the system prompt holds no `Save to memory`.

**The counts.** Requests that list a memory tool while memory is off: 53 of 53 over the two harnesses. Characters of guidance on memory sent while it is off: 9,152 a request in OpenCode, 0 in Pi. Tool calls answered `Error:`: 10 of 10.

**Limits.** The day's cells were run twice with the same tool lists and answers, the second day (`x4`) once; the bytes and counts are the first run's; a scripted model that calls a tool when the person's line tells it to, so the run shows what a call costs and not how often a real model follows the section. The 7 long requests of each day stand in the log as digests (the first 3,000 characters of the system prompt), so the section was counted in the 20 whole ones. Records: `out/oc-w4.json`, `out/pi-w4.json`, `out/oc-x4-day2.json`, `out/pi-x4-day2.json`, `out/oc-w1.json` and the proxy's logs, under `~/research/outside/h252/` on the seat's host and on the branch `eid-outside/eid-1/outside-h252-usability` where the push is taken. Seat h229's matrix names in one line that the tool stays in the list with `memory.enabled: false`; the bytes, the guidance and the count are new here.
