OUTSIDE use: table 4, the agent's doors, which the bet names and the earlier parts say were not asked

## What I need

Nothing. This is the fourth part of the result table of an outside seat's bet, filed ahead of the result note. It takes the place of one sentence in each of the parts and findings filed before it: "the agent's tool doors were not asked".

## What I have

Seat h429 (use, ergonomics; the source's statement O5.5), host x86_64. Build: the default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, debug profile, the plugins' bundles built from the tip's sources. Instrument `packages/e2e-tests/scripts/h429-ids.ts` on `eid-outside/eid-1/outside-h429-ergonomics`. The walk's scripted model answers in text alone, so for these doors the instrument changes the peer's answer to one tool call at a time: the model asks for the tool behind a typed line, the real harness runs the tool of the real plugin, and the result that the harness sends back to the model is what the record holds. Run 10 (one cell, the agent's doors alone, 11:20 UTC on 31 December) and run 11 (four cells, the whole walk with the agent's doors in step 6, 11:23 to 11:34 UTC, exit 0, 1,424 answers); records in `~/research/outside/h429/run10/`, `run11/` and on the branch.

**Step 6, the agent's doors** (run 11; behind the second correction and a restart, in both harnesses, four cells; `stands` as in table 1):

| reader | door | id handed in | stands | answers |
|---|---|---|---|---|
| Pi, OpenCode | `eidnara_memory`, `get` | first, middle | 16/16 | each: the newest version, and in `notes` "<id> is an earlier version of <newest>; this answer is for the newest." 8 |
| Pi, OpenCode | `eidnara_memory`, `get` | newest | 8/8 | the memory 8 |
| Pi, OpenCode | `eidnara_search`, the id as its query | first, middle | 16/16 | each: the same sentence, then "Found 1 result" with the newest version 8 |
| Pi, OpenCode | `eidnara_search`, the id as its query | newest | 8/8 | "Found 1 result" 8 |
| Pi, OpenCode | `eidnara_memory`, `get` | the key in the quotes of the task's line; the newest id with the period of the sentence that names it | 0/16 | each: `"memories":[]` and the word under `missingObjectIds` 8 |
| Pi, OpenCode | `eidnara_search` | the same two | 0/16 | each: `No results found for "<word>" in the memories of <project>.` 8 |

**What it shows.** The README's sentence "Under either id their list, a search and a `get` of `eidnara_memory` answer for the newest version" is borne out for all three with the real harnesses, also for the middle id of a decision corrected twice, at a checkout's root and in a folder with no repository (list 24 of 24 in table 1; search 16 of 16 and `get` 16 of 16 here). For a copied word the agent's two doors say what is so, that the word names no memory, and give no cause; the two causes that do not hold are the person's doors' alone (`OUTSIDE-use-copied-id-answered-as-rejected.md`), and the prototype there does not touch the agent's doors.

**The time, once more.** Every `get` that gave a memory gave its stored line whole, and in it the time at which the statement was typed: 24 of 24 hold `said_at_ms`, as in

    "rationale":"{\"anchor\":\"head_unavailable\",\"citation\":\"source_capture_off\",\"message\":\"4648bf0f\",\"model\":\"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0\",\"quote\":\"Name every temporary file with the prefix pm29.\",\"said_at_ms\":1798716079345,\"session\":\"01a2cbd5-1e2b-7183-9396-6ee2a9aa52bf\",\"source\":\"memory_capture\",\"speaker\":\"user\"}"

(run 10, OpenCode's agent reading a rule that Pi's session recorded). So the agent of either harness is given the time that the person's `show` of the same memory says it does not have ("This answer says no time; the harness has it"). That adds a run to the first point of `OUTSIDE-use-show-names-no-harness.md`. The stored line names no harness for the agent either.

**The table a third time.** Run 11's steps 1 to 12, with the agent's turns typed between them, against run 3's: 0 of 1,196 rows differ, as run 8's.

**Limits.** The tool call is the scripted model's and its arguments are mine: which id a real model would hand to the tool, and whether it would strip a quote, is not shown. One typed line a call adds two messages to the session, which capture reads and stores nothing of. `eidnara_memory`'s writes under an earlier id (a revision, an archive, a merge), which the README's bullet also names, were not asked.
