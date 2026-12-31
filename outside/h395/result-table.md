# Outside seat h395: the result table

As filed with the lead in five requests, `OUTSIDE-use-result-table-1` to `-5`.

## Part 1

Seat h395 (use, usability; statement O5.1). Build of the default branch at `9d78a21f2e` (release profile), host x86_64, 31 December 2026, 01:56 to about 03:10 UTC. A row is one call or one typed line. "Count" is `memories` of `eidnara-host workspace show --workspace w --directory <project>` before and behind the cell (it counts a stale and a rejected memory and leaves out an archived and a replaced one). Who: "alice", "bob" are names set as `principal`; "none" is a session with no name. Where: Pi or OC (OpenCode), by the plugins' own tool bodies and command code over the plugins' transport against the fixture daemon (`direct_host_fixture`), one process a cell. The records stand as `outside/h395/records/phase-*.txt` on the branch `eid-outside/eid-1/outside-h395-usability`. Sentences: R1 is README lines 1792 to 1793 ("... kept for you alone, unless its call says that it is for the project; one that it revises or merges stays with whom it was kept for; the tool's answer says which"); R2 is README lines 1834 to 1836 ("... only where its call says that the change is for the project"); D is the tool's description ("A change of a memory of the whole project needs forProject: true as well."); W is the refusal's own sentence ("... is a memory of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true.").

Project `harbor`, data root `r1`.

| Cell | Who, where | Sent | Answer | Count | Sentence |
| --- | --- | --- | --- | --- | --- |
| A1 | alice, Pi | create "The deploy script lives in tools/ship.sh.", `forProject: true` | applied, `mem_70cb...`; "Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has." | 0 → 1 | R1 holds |
| A2 | none, OC | create "Database migrations run with make migrate." | applied, `mem_d1a9...`; "Stored for search." | 1 → 2 | holds |
| A3 | alice, Pi | create "Alice prefers short commit messages." (no word) | applied, `mem_34b8...`; "Kept for alice alone: no other person's session lists or finds it" | 2 → 3 (1 kept for one person) | R1 holds |
| A4 | bob, OC | create "The staging host is stage.example.invalid.", `forProject: true` | applied, `mem_57c5...`; "Kept for the project ..." | 3 → 4 | R1 holds |
| B1 | alice, OC | revise A1's note (written in Pi), no word | refused with W; nothing written | 4 → 4 | R2, D hold |
| B2 | alice, OC | the same revise with `forProject: true`, a new call | applied, new id `mem_b951...`; "Kept for the project ..." | 4 → 4 | W followed: holds; a correction in the other harness |
| B3 | alice, OC | B2 once more, the same call id | "already applied", the same id | 4 → 4 | second send: once |
| B4 | alice, OC | B2's words under a new call id, naming the old id | refused: "memory not found or not visible from this project: mem_70cb..." | 4 → 4 | once (the old id takes no second revise) |
| B5 | alice, Pi | archive A2's note (written in OC, no name), no word | refused with W | 4 → 4 | R2 holds |
| B6 | alice, Pi | the same archive with the word | applied; "The memory is hidden from every list, search and read." | 4 → 3 | holds; other harness |
| B7 | alice, Pi | B6 once more, the same call id | "already applied" | 3 → 3 | second send: once |
| B8 to B10 | alice, Pi | merge of two notes of different categories, without and with the word | refused: "merge targets span categories (ARCHITECTURE, CONFIG_VALUES)" (the seat's own mistake in the cell; the refusal comes ahead of the word) | 3 → 3 | no sentence touched |
| B11 | alice, Pi | revise A3's note (hers alone) with `forProject: true` | applied, new id `mem_bb32...`; "Kept for alice alone ..." | 3 → 3 | R1 holds ("stays with whom it was kept for; the tool's answer says which") |
| C1 | alice, Pi | create "The API server is built from cmd/api.", the word | applied `mem_0098...`, for the project | 3 → 4 | holds |
| C2 | alice, OC | merge of B2's and C1's notes, no word | refused with W, naming both ids ("... are memories of the whole project") | 4 → 4 | R2, D hold |
| C3 | alice, OC | the same merge with the word | applied, survivor `mem_8605...`, for the project | 4 → 3 | holds |
| C4 | alice, OC | C3 once more, the same call id | "already applied" | 3 → 3 | second send: once |
| C5 | bob, Pi | revise A4's note (his agent wrote it in OC), no word | refused with W | 3 → 3 | R2 holds |
| C6 | bob, Pi | the same with the word | applied, `mem_b03e...`, for the project | 3 → 3 | holds; other harness |
| J1 | none, OC | revise C6's note, no word | applied, `mem_5923...`; "Stored for search." | 12 → 12 | holds (a session with no name is not asked) |
| J2 | operator | a gateway's statement: `put` of "Never push to main on a Friday." with `source_kind` `user` | `{"object_id":"mem_5769...","revision":1}` | 12 → 13 | (setup) |
| J3 | alice, Pi | revise J2's rule, no word | "Error: Admission policy rejected the request and this delivery wrote nothing: ... the likely cause is that mem_5769... rests on the user's own statement or approval, which this tool cannot lower, or is a memory kept for the whole project that this tool did not write ... Tell the user the two ways ...: /eidnara-memory-mark mark_stale ... explicit_reject ..." | 13 → 13 | R2 holds ("only where the memory tool made it in the first place") |
| J4 | alice, Pi | the same with the word | the same refusal, word for word | 13 → 13 | holds; the refusal does not ask for the word |
| J6 | bob, Pi | archive C3's survivor (alice's agent's) with the word | applied | 13 → 12 | R2 holds ("in whatever session") |
| J7 | alice, OC | archive J1's note, no word, call id `call-j7` | refused with W | 12 → 12 | holds |
| J8 | alice, OC | the same with the word, under the same call id `call-j7` | applied | 12 → 11 | holds: a refused call's id can carry the call that W asks for |
| J9 | alice, OC | J8 once more | "already applied" | 11 → 11 | second send: once |
| K1, K2 | alice, Pi | merge of her own note and a note of the project's (one category), with and without the word | refused: "merge targets are kept for different readers (for alice alone, and for the project); one survivor cannot stand for both. Merge the memories of one kind." | 11 → 11 | holds |
| K3 | alice, OC | get of her own note and of a note of the project's | both with `"labeled":true`, no member that says whose | 11 → 11 | D cannot be followed from a read: see `OUTSIDE-use-forproject-costs-a-refused-call` |
| K4 | alice, OC | search "commit" | 5 results; her own note and the project's both "(kept for search; no line of its own in <project-memory>)" | - | the same |
| H5 | alice, OC | revise a note of the project's that a person had marked stale, with the word | applied, `mem_dd86...`, for the project; the new version is not stale | 9 → 9 | see `OUTSIDE-use-stale-mark-gone-with-a-revise` |

**The sums of this part.** Without the word on a project's note, under a name: 5 of 5 refused with W, nothing written (B1, B5, C2, C5, J7). With the word: 7 of 7 applied, each once (B2, B6, C3, C6, J6, J8, H5), 5 of them in another harness than the one that wrote the target. Second sends under the first send's call id: 4 of 4 "already applied", count unchanged (B3, B7, C4, J9). No name: 2 of 2 applied without the word (J1, and G1 of part 2). Her own note with the word: stays hers, 1 of 1. Mixed readers: refused 2 of 2. The user's own rule: refused 2 of 2, with no request for the word. Every sentence of #2558 that a cell reached held. Not reached: README lines 1808 to 1812 on a typed correction "of a note that the agent wrote for the project" (it "is kept for you alone and leaves the old memory as it is"): that road needs a model that reads the typed sentence, which the rig does not have; the daemon's own test of #2558 (`crates/daemon/src/principal_capture_tests.rs`) holds it there.

**Five cells more, in the real OpenCode 1.19.6** (the session's agent calls the tool, a scripted model; record `explore-opencode-name-read-for-a-second-directory.txt`), for the state that README lines 1815 to 1816 describe ("every session whose route is opened from then on goes by the name that was read last: restart the server after you add, change or remove it"), where the person has not restarted:

| Cell | Step | What was seen | Sentence |
| --- | --- | --- | --- |
| N1 | directory A, no name set: the agent's create | "Stored for search."; the tool as the model is given it has no `forProject` in its schema (`content, category, antiMemory, objectId, objectIds, reason, evidence, action`) and none in its description | holds (an install that names nobody) |
| N2 | the person writes `"principal": "alice"` into the user file and opens a session of a second directory B in the same server | the plugin starts for B and reads the name | - |
| N3 | directory A, a new session: create with `forProject: true` | applied; "Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has." So the route names alice; the schema and the description that the model is given still hold no `forProject` | README 1815 to 1816 holds; the word is taken though the schema does not list it |
| N4 | the same session: revise of N1's note, no word | refused with W | R2 holds |
| N5 | the same revise with `forProject: true` | applied, for the project | W can be followed there too |

So the call that the refusal asks for was refused again in no cell, also where the tool's schema does not list the word: the first expectation of my bet was not met. What that state leaves is a model that is told of the word by a refusal alone: neither the schema nor the description that it holds names it, and a create's answer ("Kept for alice alone ...") does not name it either. The README's instruction to restart the server ends that state.

## Part 2

Seat h395, as in part 1. The sentence S5 is README lines 371 to 373 ("After you change the file, `/eidnara-memory-mark list WORDS` finds memories that hold those words"); S72 is README line 72 ("A page number or words to look for may follow `list`."). The lines typed stand behind `/eidnara-memory-mark`. No cell of this part writes; the count stayed 7 in `harbor` (cells E, F0) and 40 in `ledger` (cells L).

Project `harbor` (6 memories that a session with no name is served: 5 notes of the agents and one rule that a gateway's statement stored; a seventh is alice's own).

| Cell | Who, where | Typed | Answer (its first line, and what it lists) | Sentence |
| --- | --- | --- | --- | --- |
| E1 | none, Pi | `list` | "6 memories of .../harbor, page 1 of 2." three rows; "Next page: /eidnara-memory-mark list 2" | holds |
| E2 | none, Pi | `list linter` | "1 of 6 memories ... with "linter"." the note "Run the linter before each commit." | S5 holds |
| E3 | none, Pi | `list Run the linter before each commit.` | 1 of 6, the note | S5 holds (the line as the memory holds it) |
| E4 | none, Pi | `list "linter"` | "No memory of .../harbor has ""linter"". A rejected memory is not listed, and one that a correction replaced can be missing as well." | S5 stops: `OUTSIDE-use-list-pasted-line-finds-nothing` |
| E5 | none, Pi | `list 8080` | "6 memories of .../harbor, page 2 of 2." three rows, none with 8080 | S5 stops: `OUTSIDE-use-list-number-is-a-page` |
| E6 | none, Pi | `list port 8080` | 1 of 6, "The service listens on port 8080." | S5 holds |
| E7 | none, OC | `list TABS` | 1 of 6, "Indent with tabs, never with spaces." | holds (letter case) |
| E8 | none, OC | `list spaces tabs` | 1 of 6, the same | holds (order) |
| E9 | none, OC | `list tabs, not spaces` | "No memory ... has "tabs, not spaces"." (the memory holds "never", not "not") | holds as built: every word must stand |
| E10 | none, OC | `list commit` | 2 of 6 ("... before committing.", "... before each commit.") | holds (a part of a word is found) |
| E11 | alice, OC | `list commit` | "3 of 7 memories ... with "commit". This session reads as "alice": 1 of them are kept under that name, 2 for the project." rows end "the project's" or "yours" | holds |
| E12 | none, Pi | `list the` | "5 of 6 memories ... with "the". The first 3 are listed; add a word to narrow them." | S5 stops at three: `OUTSIDE-use-list-words-shows-three` |
| E13, E14 | none, Pi | `list the 2`, `list 2 the` | "4 of 6 memories ... with "the 2"." (a "2" stands in ids) | `OUTSIDE-use-list-words-match-ids` |
| E15 | none, Pi | `LIST Linter` | 1 of 6 | holds |
| E16 | none, Pi | `list tools/ship.sh` (the words of a version that a revise replaced) | "No memory ... has "tools/ship.sh". ... one that a correction replaced can be missing as well." | holds; the answer names the cause |
| F0 | none, Pi | `list - Run the linter before each commit.` | "No memory ... has "- run the linter before each commit."." | S5 stops: the dash |

Project `ledger`, data root `r2`: 40 notes, written by `eidnara_memory` in turn by Pi's and OpenCode's tool body (20 each); the rule file `AGENTS.md` holds six of the sentences as list items.

| Cell | Who, where | Typed | Answer | Sentence |
| --- | --- | --- | --- | --- |
| L1 | none, Pi | `list tests` | "12 of 40 memories ... with "tests". The first 3 are listed; add a word to narrow them." rows: Golden tests..., End-to-end tests..., Load tests... | S5 stops at 3 of 12 |
| L2 to L4 | none, Pi (dialog) | `mark_stale` on each of the three | "Applied", receipts #42, #43, #44; no question (a note changes no surface) | marks: each once |
| L5 | none, Pi | `list tests` again | "12 of 40 ..." the same three rows, each now "stale, not in block" | 9 of 12 reachable by no form of the line |
| L6 | none, OC | `list tests` | the same three, stale: the marks made in Pi show in OpenCode | O5.1: the marks hold across the harnesses |
| L7, L8 | none, Pi | `list tests 2`, `list 2 tests` | "11 of 40 memories ... with "tests 2"." the same three rows | no page behind words; "2" matches ids |
| L9 | none, Pi | `list 8080` | "40 memories of .../ledger, page 14 of 14." one row: "Run the unit tests before each commit." | S5 stops; S72 does not say it |
| L10 | none, OC | `list 24` | page 14 of 14, the same row | the same |
| L11 | none, Pi | `list node 24` | "1 of 40 ... with "node 24"." "Target Node 24." | holds |
| L12 | none, Pi | `list db` | "9 of 40 memories ... with "db"." rows: "The sandbox environment ..." (text), "Decimal arithmetic ..." (id alone), "The db schema ..." (text) | 6 of the 9 hold "db" in the id alone |
| L13 | none, Pi | `list add` | "1 of 40 ... with "add"." "Add a changelog entry ..." | holds (no id held "add") |
| L14 | none, OC | `list ad` | "6 of 40 memories ... with "ad"." three rows, each with "ad" in the id alone | 3 of 3 rows do not hold the word |
| L15 | none, Pi | `list "unit tests"` | "No memory ... has ""unit tests""." | S5 stops: the quotes |
| L16 | none, Pi | `list - Run the unit tests before each commit.` (the file's line) | "No memory ... has "- run the unit tests before each commit."." | S5 stops: the dash |
| L17 | none, Pi | ``list Use `make lint` before pushing.`` | 1 of 40 (the memory holds the backquotes as well) | holds |
| L18 | none, Pi | `list make lint` | 1 of 40 | holds |
| L19, L20 | none, Pi | `list 14`, `list 15` | both "page 14 of 14." | a page past the last is the last, with no word |
| L21 | none, Pi | `list 0` | "page 1 of 14.", "Next page: /eidnara-memory-mark list 2" | holds |

Words against texts and ids, counted from the forty ids and texts (`rig/idmatch.ts`, `records/phase-l3-idmatch.txt`): `db` in 3 texts and in 6 ids alone; `ad` 3 and 3; `2` 3 and 32; `24` 1 and 7; `tests` 12 and 0; `port` 3 and 0.

In the real harnesses (part 4 gives the tests): Pi 1.10.0 in RPC mode shows the same answers for `list tests` (12 of 15, three rows, no next page), `list 8080` (page 5 of 5) and `list db` (3 of 15 where 2 texts hold it); OpenCode 1.19.6 by `opencode run --command eidnara-memory-mark list tests` and `list 8080` the same. In OpenCode, with the `--` that the README writes for a line with a flag, a number among the words ends the command inside OpenCode: "Error: Unexpected error / t.includes is not a function", 3 runs of 3 (`OUTSIDE-use-opencode-run-number-behind-dashes`).

**The sums of this part.** 38 lines typed, 35 of them a list. S5 held where the person typed one or more words that the memory's text holds, no number alone, no dash or quotes, and three or fewer memories hold them: 12 lines (E2, E3, E6, E7, E8, E10, E11, E15, L11, L13, L17, L18). It stopped in four ways: three rows and no way on (E12, L1, L5, L6, L7, L8); a number alone read as a page (E5, L9, L10, and L19, L20 for a page past the last); a count and rows with memories that hold the word in the id alone (E13, E14, L7, L8, L12, L14); a dash or quotes taken as words (E4, F0, L15, L16). Four findings, one prototype (part 4).

## Part 3

Seat h395, as in part 1. Sentences of README lines 360 to 376: S2 ("a second clone at another path has none of it"); S6 ("`/eidnara-memory-mark mark_stale <object_id>` takes one out of the block"); S8 ("Where a rule of yours and a file of the project disagree, the agent is told to name the disagreement to you before it acts on either."); S9 ("A memory that you rejected is normally kept out when the agent reads the same line in a file again and reports it in the same words; a report in other words is stored as a new one."). Project `harbor`, data root `r1`; R1 is the agent's note "Run the linter before each commit." (`mem_cef5...`).

| Cell | Who, where | Sent or typed | Answer | Count | Sentence |
| --- | --- | --- | --- | --- | --- |
| F1 | agent, OC | search "linter before commit" | 2 results; R1 first, `trust=[labeled] (kept for search; no line of its own in <project-memory>)` | - | (before the mark) |
| F2 | none, OC (no dialog, no `--yes`) | `mark_stale mem_cef5...` | "## Eidnara Memory: Applied ... mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. ... Disposition active -> stale ... Receipt #16." No question: a note changes no surface | 7 → 7 | S6: the mark is written (a note stands in no block) |
| F3, F4 | none, OC | the same line with `--yes`, twice | "## Eidnara Memory: Unchanged ... is stale already, so mark_stale changes nothing. Nothing was written." | 7 → 7 | second send: once |
| F5 | none, Pi | `list linter` | 1 of 6; "stale, not in block: Run the linter before each commit." | 7 | the mark made in OpenCode shows in Pi |
| F6, F7 | agent, Pi and OC | search | R1 with `trust=[stale] (marked stale: it no longer holds)`, behind the others | - | the search says the mark |
| F8 | agent, Pi | get of R1 | the content, `"labeled":true`, no word of the mark | 7 | `OUTSIDE-use-stale-mark-gone-with-a-revise` |
| G1 | agent, Pi (no name) | revise of R1: "Run the linter and the formatter before each commit." | applied, new id `mem_e4b3...`; "Stored for search." | 7 → 7 | the person's mark is not on the new version |
| G2, G3 | none and agent, OC | `list linter`; search "linter" | the new id, "not in block (written with the memory tool; a search finds it)"; `trust=[labeled]` | 7 | the mark is gone, with no word |
| H1, H2 | none, Pi | `show mem_cef5...`; `list mem_cef5...` | "... is an earlier version of mem_e4b3...; this answer is for the newest." nothing of the mark | 9 | - |
| H3 | none, Pi (dialog) | `mark_stale mem_e4b3...` | "Applied", receipt #21 | 9 → 9 | the person marks the new version too |
| H4, H4b | alice's agent, OC | get; search | get: content, no mark; search: `trust=[stale]` | 9 | as F8 |
| H5 | alice's agent, OC | revise with `forProject: true` | applied, `mem_dd86...`, for the project | 9 → 9 | the mark is gone a second time |
| H6, H7 | none, Pi | `list linter`; search | the new id, not stale; `trust=[labeled]` | 9 | 2 marks of 2 gone behind one revise each |
| G4 | none, Pi (dialog, answered yes) | `explicit_reject mem_4dfe...` (the note "Indent with tabs, never with spaces.") | the question: "... changes what is served (active -> rejected): explicit_search: labeled -> hidden. This cannot be taken back ..."; then "Applied ... Receipt #18." | 7 → 7 | - |
| G5 | none, Pi | `list tabs` | "No memory ... has "tabs". A rejected memory is not listed ..." | 7 | holds |
| G6 | agent, OC | create with the rejected words | applied, `mem_d8a1...` | 7 → 8 | S9 contradicted |
| G7 | agent, Pi | create with the rejected words | applied, `mem_af8e...` | 8 → 9 | S9 contradicted; and the same words twice are two memories |
| G8 | none, Pi | `list tabs` | "2 of 7 memories ... with "tabs"." both new notes | 9 | - |
| I1 | none, Pi (dialog) | `explicit_reject` of a rule that a gateway's statement stored as the user's ("Always run the tests before committing.") | "Applied ... Receipt #23." | 9 → 9 | - |
| I2 | agent, OC | create with those words | applied, `mem_e581...` | 9 → 10 | S9 contradicted |
| I3 | alice's agent, Pi | create with those words, `forProject: true` | applied, `mem_0254...`, for the project | 10 → 11 | S9 contradicted |
| I4 | agent, Pi | create in other words ("Before a commit, the tests are run.") | applied | 11 → 12 | S9's second half holds |
| M1, M2 | none, Pi and OC, in a clone of `harbor` at another path | `list`; `list port` | ".../harbor-clone has no memory to list. ..." | 0 | S2 holds |
| M3 | alice, OC | `list port` | 1 of 9; "the project's: The service listens on port 8080." | 11 | holds |
| M4 | alice, OC (no dialog, no `--yes`) | `mark_stale` on that note of the project's | "Applied ... Receipt #31." and behind the receipt: "This memory is kept for the project and not under the name "alice": a mark on it holds for every session of this project, whatever name it has." | 11 → 11 | seat h383's second finding (the sentence comes behind the write), unchanged at the tip |
| M5 | alice, Pi | `list port` | "stale, not in block, the project's" | 11 | the mark holds across the harnesses |

S8, in real Pi 1.10.0 with a scripted model (`packages/e2e-tests/tests/note-against-the-rule-file-pi.test.ts`; the rule file says "Indent with four spaces.", memory says "Indent with tabs, never with spaces."):

| Case | What the model was given | Sentence |
| --- | --- | --- |
| the rule as a memory that enters the block (the fixture's `memory-seed`, visibility `automatic`) | the block with the line and "Where a line above and a file of the project disagree, neither outranks the other: tell the user of the disagreement before you act on either." | S8 holds (the control; passes 3 runs of 3) |
| the rule as a note that the agent wrote with `eidnara_memory`, found by the agent's search in a later session | the file's line (from Pi), the note in the search's result ("kept for search; no line of its own in <project-memory>"), and the word "disagree" in 0 requests of 3 | S8 contradicted for a rule that the agent was asked to remember (fails 3 runs of 3): `OUTSIDE-use-remembered-rule-against-rule-file` |

**The sums of this part.** Marks: 6 of 6 applied once and showed in the other harness's list (F2, H3, M4, L2 to L4 of part 2); 2 second sends of 2 "Unchanged". A person's stale mark behind the agent's revise: gone, 2 of 2; the agent's `get` of a stale note without the mark, 2 of 2, where its search carried it, 3 of 3. A rejected memory's words written again by the agent's tool: stored, 4 of 4, in both harnesses. S2 held, 2 of 2. S8 held for a line of the block and not for a note. Not reached, for want of a model that reads typed sentences: the section's sentences on what capture makes of a line that the file holds, of a pasted fence and of several sentences in one message (README lines 362 to 368 and 373 to 374); the daemon's tests of #2540 hold the first of them (`crates/daemon/src/memory_auto_delivery_tests.rs`).

## Part 4

Seat h395, as in part 1. Branch `eid-outside/eid-1/outside-h395-usability`, cut from the default branch at `9d78a21f2e`; no pull request belongs to it.

**The tests** (`packages/e2e-tests/tests/`, `bun test tests/<file>` with `/opt/node/line-24/bin` first on the PATH and Bun 1.3.14; each starts a fixture daemon and the real harness; 3 runs each on this host, 2 to 17 seconds a file):

| File | Harness | Tests | Tip `9d78a21f2e` | Prototype `331114ecbb` |
| --- | --- | --- | --- | --- |
| `rule-file-list-by-words-pi.test.ts` | Pi 1.10.0, RPC mode | 4 (a way to all twelve; the next three behind three marks; a number alone; the count of a word) | 4 fail, 3 runs of 3 | 4 pass, 3 of 3 |
| `rule-file-section-opencode.test.ts` | OpenCode 1.19.6, `opencode run --command`, the agent's calls by the session's agent | 4 (a way to all; a number alone; get of a stale note; the mark behind a revise) | 4 fail, 3 of 3 | the 2 of the list pass, the 2 of the mark fail, 3 of 3 |
| `stale-mark-and-the-agents-revise-pi.test.ts` | Pi, the agent's calls by the plugin's tool body | 2 (get of a stale note; the mark behind a revise) | 2 fail, 3 of 3 | not touched by it |
| `note-against-the-rule-file-pi.test.ts` | Pi, a scripted model | 2 (the control: a line of the block; a note found by search) | the control passes, the note's case fails, 3 of 3 | not touched by it |

The files are in no entry of `mode-manifest.json`: they are a seat's evidence, and the branch is no pull request's.

**The prototype and the tried remedy.** Commit `331114ecbb`: the list by words has pages, a lone number past the last page is looked for as a word, a short word of an id's own characters finds no id by chance; 50 lines added and 11 taken out in one source file (`OUTSIDE-use-list-by-words-prototype`). A remedy for the stale mark in the plugin, 34 lines, made the four tests of the mark pass in 1 run of 1 and 10 unit tests of the repository fail, so it stands as a patch file and no commit (`OUTSIDE-use-stale-mark-tests-and-a-tried-remedy`).

**In OpenCode's own command line.** `opencode run --command eidnara-memory-mark -- list 2`, `-- list 8080` and `-- list port 8080` each end with "Error: Unexpected error / t.includes is not a function", exit 1, 3 of 3; the same words without `--` answer; `-- list` and `-- list tests` answer; the words in one quoted argument are answered "Invalid Arguments: Unknown event ""list"" (`OUTSIDE-use-opencode-run-number-behind-dashes`, record `explore-opencode-run-number.txt`).

**Each sentence of the documents that a run contradicts.**

| Sentence | Where | The run |
| --- | --- | --- |
| "`/eidnara-memory-mark list WORDS` finds memories that hold those words" | README 371 to 373 | finds three of them (L1, L5; the Pi and OpenCode tests); finds none for a number alone (E5, L9, L10); counts and lists memories that hold the word in the id alone (L12, L14); finds none where the pasted line has its dash or quotes (L15, L16, E4, F0) |
| "A memory that you rejected is normally kept out when the agent reads the same line in a file again and reports it in the same words" | README 375 to 376 | the agent's `eidnara_memory` stores the rejected words again, 4 of 4 (G6, G7, I2, I3) |
| "Where a rule of yours and a file of the project disagree, the agent is told to name the disagreement to you before it acts on either." | README 374 to 375 | not told where the rule is a note that the agent was asked to remember: 0 requests of 3 (the Pi test) |
| "put `--` after the command name and before its arguments if they include a flag ..." | README 81 to 83, with the form that a mark's answer prints | a number behind that `--` ends OpenCode 1.19.6 with an error of its own, 3 of 3 |
| the list's footer: "Take one out of the block. You confirm it first, and it stays listed here" | the list's answer | a `mark_stale` on a note asks nothing (F2, L2 to L4, M4); seat h383 filed this for a named person's mark, and it is unchanged at the tip |

**The sentences that held in every cell tried.** README 1792 to 1793 and 1834 to 1836 with the tool's description and the refusal's sentence (the word `forProject`; 27 cells of part 1); README 72 for a page and for words; README 84 ("A stale rule leaves the block and stays listed"); README 366 to 367 ("a second clone at another path has none of it"); the second half of README 376 ("a report in other words is stored as a new one"); README 1400 (a list by an earlier id answers for the newest version, H1, H2).

**Each case in which the statement O5.1 was not met.** (a) A person's `mark_stale` on a note of the agent's does not stand behind the agent's next `revise`, in either harness and across them, 2 of 2, and neither is told. (b) A person's `explicit_reject` does not stand against the agent's next `create` of the same words, 4 of 4 (seat h383's fourth finding, at the tip, with a second sentence of the README against it). In every other cell the statement was met: 7 corrections of 7 with `forProject` took effect, each once, 5 of them in the other harness than the one that wrote the memory; 6 marks of 6 took effect once and showed in the other harness; 6 second sends of 6 (4 of the tool under the first call's id, 2 of a mark) wrote nothing more; 5 changes of 5 that a named session sent without the word, 2 mixed merges and 2 rewrites of the user's own rule were refused with nothing written.

**The limits.** The agent's calls in the cells of parts 1 to 3 are made by a driver in the model's place: the plugins' own tool bodies and command code over the plugins' transport, one process a cell, against the fixture daemon; what a real model would send is not judged. One run a cell. The tests add the real Pi 1.10.0 and the real OpenCode 1.19.6 for the findings that have one, with a scripted model. This host has no ranked search (the fixture answers a search by the plugins' own scan), so "leaves the ranked search" of a stale mark is not shown, and no typed sentence is read by capture, so README lines 362 to 368, 373 to 374 and 1808 to 1812 were not walked. Counts are of this host's stores of 6 to 40 memories; the share of ids that hold a two-character word (about 1 in 9) is arithmetic and was met in the one store of 40.

**Decisions.** I took the two passages that came to the default branch behind every earlier O5.1 seat (#2558 at 00:34 UTC and #2540 at 01:00 UTC on 31 December). I drove the plugins' tool bodies and commands from a rig after the rigs of seats h354 and h383, and then held each finding that a run could reach with a test in the real harnesses. I wrote one prototype, because three findings sit in one function; I set the second aside when it broke tests that guard the tool's calls. I filed the `--` finding though the fault is OpenCode's, because the README and a mark's answer write that form.

## Part 5

Seat h395, as in part 1. Cells of 02:57 to 03:10 UTC on 31 December.

**A mark sent again** (project `harbor`, data root `r1`; the note "Dates are stored in UTC.", `mem_c641...`; the plugins' own command code, one process a cell; the count of `eidnara-host workspace show` stayed 12).

| Cell | Who, where, session | Typed or sent | Answer | Store's commit behind it | Sentence |
| --- | --- | --- | --- | --- | --- |
| O1 | agent, Pi | create "Dates are stored in UTC." | applied, `commitSeq` 32 | 32 | - |
| O2 | none, OC, `oc-none-10` | `mark_stale mem_c641...` | "Applied ... Disposition active -> stale ... Receipt #33." | 33 | S6: written, once |
| O3 | agent, Pi | get | content, `"knownAsOf":33`, no word of the mark | 33 | - |
| O4 | none, Pi, `pi-none-11` (dialog) | the same line | "Applied ... Disposition stale -> stale ... Receipt #34." no question | 34 | a second send from the other harness is written again |
| O5 | agent, Pi | get | `"knownAsOf":34` | 34 | - |
| O6 | none, OC, `oc-none-12` | the same line with `--yes` | "Applied ... Disposition stale -> stale ... Receipt #35." | 35 | a third send from a third session is written again |
| O7 | none, OC, `oc-none-10` again | the same line | "Unchanged ... is stale already, so mark_stale changes nothing. Nothing was written." | 35 | second send in one session: once |
| O8 | none, Pi, `pi-none-11` again | the same line | "Unchanged ... Nothing was written." | 35 | the same |
| O9 | agent, Pi | get | `"knownAsOf":35` | 35 | - |

Finding `OUTSIDE-use-mark-sent-again-is-written-again`, with the second prototype (commit `5a5b9d700c`, 4 lines added and 1 taken out in `packages/opencode-plugin/src/shared/memory-mark-command.ts`, a unit test of 27 lines).

**The section's two commands on a rule that stands in the block**, in the real OpenCode 1.19.6 (record `explore-opencode-block-rule-list-and-mark.txt`; the rule "The service listens on port 8080." is a memory of the fixture's `memory-seed`, visibility `automatic`; the person's lines by `opencode run --command eidnara-memory-mark`):

| Cell | Step | What was seen | Sentence |
| --- | --- | --- | --- |
| P1 | a new session's first request | `<project-memory>` with the line `mem_bbbb...: The service listens on port 8080.` and the note that ends "tell the user of the disagreement before you act on either." | S8 holds for a line of the block |
| P2 | `list port` | "1 of 2 memories ... with "port"." row: "block: The service listens on port 8080." | S5 holds |
| P3 | `mark_stale mem_bbbb...`, no flag | "Confirmation Needed. Nothing was written. To apply it, run: /eidnara-memory-mark mark_stale mem_bbbb... --yes. Or, from a shell in this project's directory: opencode run --command eidnara-memory-mark -- mark_stale mem_bbbb... --yes" with the change: "auto_inject: visible -> hidden, auto_search: visible -> hidden, explicit_search: visible -> labeled" | README 79 to 81 holds ("the first answer only names the change, and nothing is written until you confirm it") |
| P4 | `-- mark_stale mem_bbbb... --yes` | "Applied ... Disposition active -> stale ... Receipt #5." | S6 holds |
| P5 | the same line once more (another run, so another session) | "Applied ... Disposition stale -> stale ... Receipt #6." | written again, as O4 and O6 |
| P6 | `list port` | "stale, not in block: The service listens on port 8080." and `"stale": you marked it so. To have it back, state the rule again.` | README 84 holds |
| P7 | a new session's first request | no `<project-memory>` block in any request | S6 holds: the mark took the rule out of the block |

**The tests, as they stand now** (this replaces the second row of part 4's table): `rule-file-section-opencode.test.ts` has five tests, the fifth being "records a mark once where the person sends it again in another run". At the tip `9d78a21f2e`: 5 fail, 3 runs of 3. With both prototypes (`331114ecbb` and `5a5b9d700c`): the 2 of the list and the 1 of the mark pass, the 2 of the stale mark's `get` and `revise` fail, 3 runs of 3. The Pi file of the list passes 4 of 4 under both prototypes as under the first, 3 runs of 3.

**For the statement, a third case beside (a) and (b) of part 4.** (c) A mark that is sent a second time from another session, from the other harness or by a second `opencode run`, is written again and answered "Applied", 4 of 4; what is served and the count of memories stay as they were, and within one session the second send writes nothing, 4 of 4. So "a retried write takes effect once" holds for the effect and not for the write where the retry comes from another session.

**The sentences, added to part 4's lists.** Held: README 79 to 81 (a mark on a rule of the block asks first), S6 for a rule of the block (P4, P7), S5 for it (P2). The second prototype's unit test and the test in the real OpenCode hold the remedy of (c).

**The name and the tool's schema in Pi** (real Pi 1.10.0, RPC mode, the session's agent calls the tool, a scripted model; record `explore-pi-name-read-at-new.txt`), beside cells N1 to N5 of part 1 for OpenCode:

| Cell | Step | What was seen | Sentence |
| --- | --- | --- | --- |
| Q1 | no name set: the agent's create | "Stored for search."; the tool as the model is given it has no `forProject` in its schema or its description | holds |
| Q2 | the person writes `"principal": "alice"` into the user file and opens a new session (`new_session`, as `/new`) | answered `success` | - |
| Q3 | the new session: create without the word | "Kept for alice alone: ..."; the tool as the model is given it now has `forProject` in its schema, and its description names it | README 1816 to 1818 holds ("Pi reads the name ... whenever it opens another session"), and the tool follows the name |
| Q4 | create with `forProject: true` | "Kept for the project and stored for search: ..." | R1 holds |

So in Pi the name and the tool's words change together at `/new`; in OpenCode a name that is read for a second directory reaches the first directory's sessions ahead of their tool's words (N3), until the server is restarted as the README says.
