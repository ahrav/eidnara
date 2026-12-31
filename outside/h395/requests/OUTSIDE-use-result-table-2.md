OUTSIDE use: result table, part 2 of 4 (the rule-file section: `list WORDS`)

## What I need

Nothing. This is the result table of an outside seat, for the lead.

## What I have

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
