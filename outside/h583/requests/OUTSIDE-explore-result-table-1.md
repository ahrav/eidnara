OUTSIDE explore: result table, part 1 of 2 (the places that write and read the expiry of a rejected approach, and what each run showed)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h583, lens explore, word fields, host x86_64 by `uname -m`, 4 hours from 20:10 UTC on 1 January 2027, for the source's statement O3.1. The default branch was read at `4660e6fa98794ec18b45ca6887db35b3507e9959`, the tip at 20:04 UTC. Branch `eid-outside/eid-1/outside-h583-fields` (five commits at this writing; its last is named in the result note); every log stands there under `outside/h583/` and on this host under `~/research/outside/h583/`. No model was started: every run is a test of the tree's own fixtures or a script of mine. No payload was built, so no locked input was fetched by any road.

The target: the one expiry that a stored memory can carry, the line `Expires at: <milliseconds since 1970>` in the summary of a memory of category `REJECTED_APPROACH`, at every place that writes it or reads it.

### Table 1. The places that write the line, and what each checks when it accepts it

| Writer | Where | What it checks of the line | What my run showed |
| --- | --- | --- | --- |
| The memory tool of Pi and OpenCode (`eidnara_memory`, a create, revise or merge with `antiMemory`) | `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts`, `withAntiMemoryExpiry`; both plugins call it | That `expiresAt` is a positive safe integer. Not that it lies ahead. Left out, it is 90 days, rounded up to a UTC day | 3 of 3 creates with a passed expiry answered `applied` and "Stored for search"; the tool's own `get` of the new id answered `missingObjectIds` |
| The gateway's `write` under version 2 (`put`, `correct`), and the tool mode's `memory_write`, which sends it | `crates/portable-gateway/src/write.rs`; the contract: "`category` of 1 to 256 bytes, `summary` of at least 1 byte" | Nothing of the line | 10 of 10 puts `written`; of the 8 mistaken ones 2 born expired and 6 that never expire, 0 told |
| A seeding statement, an import of an export file | the text as it stands | Nothing of the line | not run |

### Table 2. The places that read the line, and where each applies the rule against its own cut

| Reader | Where | Applies the rule | Against its cut | At which instant |
| --- | --- | --- | --- | --- |
| The gateway's Find (versions 1 and 2), the tool mode's `memory_search` | `crates/portable-gateway/src/find.rs`, `Memory::of` | yes | ahead of the ranking and of the cut at `limit`; an expired row still counts toward the scan bound, 131,072 by default | the system clock as the budget starts |
| The gateway's Read, the tool mode's `memory_read` | the contract: "Read answers a stored key as it is, expired or not" | no, by the contract | none | none |
| The daemon's ranked search, `retrieval.query` | `crates/daemon/src/query_route.rs`, `validate_claims`, since #2766 | yes | **behind** the lexical lane's 128 rows and the dense lane's 64 | the request's arrival |
| The plugins' search, its pass through that route | `eidnara-search/route-search.ts` | yes, a second time | behind the route's answer | the plugin's clock as it filters |
| The plugins' search, its scan of the stored rows | `eidnara-search/kernel-memory-search.ts`, `isSearchableMemoryRow` | yes | ahead of its ranking, over the rows of one bounded read | the plugin's clock |
| `/eidnara-memory-mark list`, the status counters, the memory tool's `get` and its look for a newest version | `shared/memory-list.ts`, `eidnara-memory/execute.ts`, all by `isServedMemoryDecisionRow` | yes | behind one bounded read | the plugin's clock |
| A session's memory block | `crates/daemon/src/memory_render.rs`, `is_positive_memory_category` | holds no rejected approach, expired or not | none | none |
| The Kernel store, the search projection (row, index terms, vector), an export file | `docs/search-projection.md`: "its row stays in the index" | no: the text and the row stay until an erase | none | none |

Two implementations of the rule stand behind these readers: Rust `portable_contract::expired` (rows 1 and 3) and the plugins' `parseAntiMemoryContent` with `antiMemoryExpired` (rows 4 to 6).

### Table 3. What I tried, what I saw, and the count that shows it

| # | What I did | What I saw | Count | For or against O3.1 | Request |
| --- | --- | --- | --- | --- | --- |
| 1 | Ran both implementations over 400,000 generated summaries at three instants each (seed 583) | the two verdict files are equal byte for byte | 1,200,000 verdicts, 0 differences; 113,556 texts with an expiry, 38,303 with none, 248,141 refused by the plugin's parse | for: the two readers of one line agree | OUTSIDE-explore-expiry-parsers-agree |
| 2 | The memory tool: a create of a rejected approach with `expiresAt` in seconds (1811808000), a minute in the past, and 1 | `"outcome":"applied"`, `"served":"search_only"`, "Stored for search."; then `served by list, search and counters now: false` and `get answered: {"action":"get","knownAsOf":1,"memories":[],"missingObjectIds":[...]}` | 3 of 3; control (no `expiresAt`): stored with `Expires at: 1806624000000`, served | against "decided before content is accepted": the tool's words are lost to every search from the first moment, and it is told "Stored for search" | OUTSIDE-explore-born-expired |
| 3 | The gateway's `write`: ten puts of a rejected approach, eight with an ordinary mistake in the line | every one `written`; Find names the two controls, not the two with a passed instant (seconds for milliseconds; a minute ago), and names for ever the five whose line does not parse (a date, an ISO instant, `Expires At`, two lines, words) and the one whose passed line stands beside a blank required label | 10 written (8 mistaken, 2 controls); 2 born expired; 6 never expire though their writer wrote a time limit; 0 told | against "decided before content is accepted" | OUTSIDE-explore-born-expired |
| 4 | The ranked search at the production limits beside E expired approaches that the lexical lane ranks ahead of two live memories, E from 0 to 250 (the ticket's own fixture), 31 runs, release, twice | both memories whole up to E = 124; one row lost at 125; one memory lost at 126; both at 128, with the answer `{"degraded":true,"entries":[],"kind":"fused","lanes":{...,"lexical":{"reason":"accepted_bound","status":"incomplete"}},"truncated":false}` | the cut stands at `lexical_accepted` = 128; a failing test holds it (`left: {} right: {"live-1", "live-2"}`) | against "expiry reaches the data derived from it": it reaches the answer's rows and not the lane's, so live records are displaced | OUTSIDE-explore-expired-rows-take-lane-places |
| 5 | Gave the plugins' search that answer and packed it as the tool does | the agent reads `Memory: the fused ranking is degraded: lexical incomplete (accepted_bound).` and `No results found for "zeta" in the memories of /home/me/project.`; no read of the store follows | 2 lines, 0 reads | the second line is false of the store: two memories that stand say `zeta` | the same, its addition of 21:20 UTC |
| 6 | The same store with a dense lane (k = 64) over made-up vectors, three orders | expired rows nearest: empty answer from 128 on; live rows nearest: both memories at every E; a live record that the dense lane alone can bring: named up to E = 63, missing from 64, with both lanes `Complete` and `degraded: false` | 33 cases (11 counts by 3 orders), one pass each and the prototype each | against, and silent: no member of the answer tells it | OUTSIDE-explore-dense-lane-cut |
| 7 | Timed the search as E grows (row 4's runs) | 0.63 ms with none; 10.3 ms with 124 expired approaches, for the same four entries | about 78 µs a request for each expired approach in the lane; spread of one build against itself at most 3.5 percent | a cost that only grows: nothing takes an expired row out of the index | OUTSIDE-explore-expired-rows-take-lane-places |
| 8 | Prototype A: the memory tool refuses a rejected approach whose expiry has passed | `MemoryInputError: antiMemory.expiresAt 1811808000 is 1970-01-21T23:16:48.000Z, which has passed: no list and no search would show the memory. Nothing was written. ...`; `rows that stand in the store: 0` | the tool's tests: 584 pass, 0 fail; the Pi tool's file: 84 pass; `tsc --noEmit`: exit 0 | closes row 2 | OUTSIDE-explore-born-expired |
| 9 | Prototype B: `execute` asks the lanes again, the lexical lane twice as wide, where a pass dropped expired rows and the lane was cut | both live memories whole at every E from 0 to 250; part 2 holds the times | the daemon's route, evaluator and claim test targets: 0 failed; clippy `-D warnings`: exit 0 | closes row 4 and not row 6 | OUTSIDE-explore-second-pass-prototype |
| 10 | A stand-in for the typed field: the expired approaches retired and the projection built anew, then the same search | both live memories whole, at the time of a store with no expired approach | part 2 holds the times | the price that the idea promises | part 2 of this table |

Part 2 holds the measured comparison, the sentences that a run contradicts, the cases in which the statement was not met, the words I would change, the limits, my own mistakes and the avenues I did not take.
