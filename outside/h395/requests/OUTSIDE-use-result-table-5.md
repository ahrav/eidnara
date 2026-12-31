OUTSIDE use: result table, part 5 (added behind the four: a mark sent again, and the section's commands on a rule of the block)

## What I need

Nothing. This is the result table of an outside seat, for the lead. It adds to parts 3 and 4, which stand as filed.

## What I have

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
