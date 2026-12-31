OUTSIDE use: result table, part 3 of 4 (the rule-file section: `mark_stale`, the rejected memory, the second clone, the disagreement)

## What I need

Nothing. This is the result table of an outside seat, for the lead.

## What I have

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
