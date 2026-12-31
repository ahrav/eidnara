# Result table of the outside seat h383 (use, usability; statement O5.1)

The named person's explicit memory by the README's sentences, on a build of the default branch at `33bded449b`
(host x86_64, 30 December 2026, 23:14 to 23:50 UTC). One row a cell. "Count" is what
`eidnara-host workspace show --workspace w --directory <project>` printed behind the cell, as
`memories / kept_for_one_person`; where a cell changed it, the count before stands ahead of the arrow. The answers are
word for word, cut with "..." where they run long; the whole of each stands in `records/phase-<letter>.txt`.

Who: **alice** and **bob** are sessions whose user file names that `principal`; **nobody** is a session with no name.
Where: **Pi** and **OC** are the plugins' own tool body or command body under that harness's actor, one process a call
(`rig/tool.ts`); **tools** is the real `eidnara-host gateway --tools` (`rig/mcp.ts`); **host** is `eidnara-host` itself;
**Pi 1.10.0** and **OpenCode 1.19.6** are the real harnesses in the seat's two tests.

The sentences, by their lines in `README.md` at `33bded449b`:

| Mark | Lines | Sentence (in short) |
| --- | --- | --- |
| R40 | 39 to 42 | a note kept for you alone is found only in a session that names you; your memory list shows it |
| R180 | 180 to 181 | what the tool writes is kept for search or, in a session that names you, for you alone, and its answer says which |
| R455 | 454 to 456 | what the agent writes with `eidnara_memory` "stays the project's and reaches both" |
| R1762 | 1762 to 1764 | what the agent creates in a session that names you is kept for you alone, unless its call says that it is for the project; a revise or a merge stays with whom it was kept for; the answer says which |
| R1773 | 1773 to 1775 | the list says `yours` or `the project's`; a mark on one of the project's says before you confirm that it holds for all |
| R1777 | 1776 to 1778 | to share a rule, have the agent write it with `eidnara_memory` for the project |
| R1803 | 1803 to 1805 | in a session with a name the agent can revise or retire a memory that the whole project shares only where the memory tool made it |
| R1369 | 1369 | a key is a memory's first id; list, search and `get` answer for the newest version; a mark under the first id writes nothing; a revise, an archive and a merge refuse it |
| R1371 | 1371 and 1379 | a launch of the tool mode reads what is kept under your name only with that name and `"versions":[1,2]`; under version 1 or another name the answer leaves it out and does not say so |
| R1557 | 1556 to 1578 | the operator's erase reaches a memory kept for one principal only with `--principal <name>` |
| R1158 | 1158 to 1161, 1172 to 1174 | the seeding statement's `author` and `own`; a statement sent again prints what its first send printed |
| R106 | 103 to 106 | after `explicit_reject` a memory stored for search alone is only hidden, "and the same words are normally kept out when the agent reports them again" |
| once | (O5.1) | a write sent again takes effect once: the count behind the second send is the count ahead of it |

Verdicts: **holds**, **contradicted** (the run shows otherwise), **silent** (no sentence covers the cell).

## A. Alice writes in Pi (project p1)

| Cell | Who, where | Act | Answer | Count | Verdict |
| --- | --- | --- | --- | --- | --- |
| A1 | alice, Pi | `create` "Alice prefers quokka-width four tabs in zig files" | `"outcome":"applied"` ... `"note":"Kept for alice alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. ..."` | 0/0 -> 1/1 | R1762, R180 hold |
| A2 | alice, Pi | `create` with `forProject: true` "The wombat deploy script lives in tools/deploy.zig" | `"applied"` ... `"note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. ..."` | 1/1 -> 2/1 | R1762, R1777 hold |
| A3 | alice, Pi | A1 again, the same call id, a new process | `"outcome":"already applied"`, the same `objectId` | 2/1 | once holds |
| A4 | alice, Pi | A2 again, the same call id | `"already applied"` | 2/1 | once holds |

## B. Alice finds and corrects them in OpenCode

| Cell | Who, where | Act | Answer | Count | Verdict |
| --- | --- | --- | --- | --- | --- |
| B1 | alice, OC | search "quokka-width tabs" | `Found 1 result` ... `id=mem_53e2... trust=[labeled] (kept for search; no line of its own in <project-memory>)` | 2/1 | R40 holds; the line calls her own note "kept for search" (finding 3) |
| B1b | alice, OC | search "wombat deploy script" | `Found 1 result` ... the same parenthesis | 2/1 | holds |
| B1c | alice, OC | search of 19 words | `Memory: searched 16 of 19 words; ask again with fewer words for the rest.` `Found 2 results` | 2/1 | holds |
| B2 | alice, OC | `/eidnara-memory-mark list` | `This session reads as "alice": 1 of them are kept under that name, 1 for the project.` ... `the project's: The wombat ...` ... `yours: Alice prefers ...` | 2/1 | R40, R1773 (the list) hold |
| B3 | alice, OC | `get` of both ids | both served; no member says whose | 2/1 | silent (finding 3) |
| B4 | alice, OC | `revise` of her own note to "two tabs" | `"applied"`, new id `mem_f385...`, `"note":"Kept for alice alone: ..."` | 2/1 | R1762 holds; a correction in the other harness took effect |
| B5 | alice, OC | `revise` of the project's note | `"applied"`, `mem_b17d...`, `"note":"Kept for the project and stored for search: ..."` | 2/1 | R1762 holds |
| B6 | alice, OC | B4 again, the same call id | `"already applied"` | 2/1 | once holds |
| B7 | alice, OC | B5 again, the same call id | `"already applied"` | 2/1 | once holds |
| B8 | alice, OC | `revise` under the first id, a new call | `memory not found or not visible from this project: mem_53e2...` | 2/1 | R1369 holds (seat h337 has a prototype that names the newest id) |

## C. Bob and a session with no name ask for Alice's

| Cell | Who, where | Act | Answer | Count | Verdict |
| --- | --- | --- | --- | --- | --- |
| C1 | bob, Pi | search "quokka-width tabs" | `No results found for "quokka-width tabs" in the memories of ...` | 2/1 | R455 contradicted; R1762 holds (finding 1) |
| C2 | bob, Pi | search "wombat deploy script" | `Found 1 result` ... `mem_b17d...` with its rationale `moved` | 2/1 | R1777 holds |
| C3 | bob, Pi | list | `1 memory of ...` `This session reads as "bob": 0 of them are kept under that name, 1 for the project.` | 2/1 | R455 contradicted |
| C4 | bob, Pi | `get` of both | the project's served; `"missingObjectIds":["mem_f385..."]` | 2/1 | R455 contradicted |
| C5 | bob, Pi | `revise` of Alice's own | `memory not found or not visible from this project: mem_f385...` | 2/1 | holds |
| C6 | bob, Pi | `archive` of Alice's own | the same | 2/1 | holds |
| C7 | bob, Pi | `mark_stale <Alice's own> --yes` | `## Eidnara Memory: Preview Refused` `The named object does not exist, is not live, or is not scoped to this project. (invalid:not_found)` | 2/1 | holds |
| C8 | nobody, OC | search "quokka-width tabs" | `No results found ...` | 2/1 | R455 contradicted |
| C9 | nobody, OC | list | `1 memory of ...`; no line on names | 2/1 | R455 contradicted; the list of a session with no name says nothing of notes kept under names |
| C10 | nobody, OC | `get` of both | the project's served; Alice's `missing` | 2/1 | R455 contradicted |
| C11 | nobody, OC | `archive` of Alice's own | `memory not found or not visible ...` | 2/1 | holds |
| C12 | nobody, OC | `mark_stale <Alice's own> --yes` | `Preview Refused` ... `(invalid:not_found)` | 2/1 | holds |
| C13 | nobody, OC | `/eidnara-memory-mark show <Alice's own>` | `No memory of ... has "mem_f385...". A rejected memory is not listed, and one that a correction replaced can be missing as well.` | 2/1 | holds |
| C14 | alice, OC | `show` of her own | `... yours: Alice prefers ...` `No source is kept: the memory tool or a gateway wrote this memory.` | 2/1 | holds |
| C15 | alice, Pi | `show` of the project's | `... the project's: The wombat ...` | 2/1 | holds |

## D. A tool-only harness reads them (the tool mode, the README's second launch)

| Cell | Launch | Call | Answer | Verdict |
| --- | --- | --- | --- | --- |
| D1a | `"versions":[1]`, `"principal":"me"` (the README's own example) | `memory_find` "quokka-width tabs" | `"results":[]`, `"outcome":"complete"`; `Nothing matched in the memory that this binding may read ...` | R1371 holds: left out, and the report reads `complete` |
| D1b | the same | `memory_find` "wombat deploy script" | `{"key":"mem_edcc...","label":"inferred","revision":2,"source":"memory"}` | holds |
| D1c | `[1]`, `alice` | both finds | as D1a and D1b | R1371 holds |
| D1d | `[1,2]`, `alice` | find of her own | `{"key":"mem_53e2...","label":"inferred","provenance":{"applies_to":"alice","author":"alice","scope":"principal"},"revision":2,...}` | R1371 holds |
| D1e | `[1,2]`, `alice` | find of the project's | `"provenance":{"author":"alice","scope":"workspace"}` | holds |
| D1f | `[1,2]`, `bob` | both finds | her own: `"results":[]`, `complete`; the project's found | R1371 holds |
| D1g | `[1,2]`, `me` | both finds | as D1f | R1371 holds |
| D2a | `[1,2]`, `alice`, behind B4 and F4 | `memory_read` of her key at revisions 1 and 2 | `{"key":"mem_53e2...","outcome":"changed","revision":3}` | R1369 holds: the key stayed through two corrections made in OpenCode and Pi |
| D2b | the same | `memory_read` at revision 3 | `"outcome":"content"`, `"provenance":{"applies_to":"alice","author":"alice","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}` | holds |
| D2c | the same | `memory_read` of the newest version's id | `"outcome":"changed"`, naming the key | holds |
| D2d | the same, behind the merge F1 | find "numbat commit subjects"; `memory_read` of each of the three merged keys | the find names the survivor `mem_d6c6...` at revision 2; each read answers `changed` with the survivor's key | holds (the contract's "Keys and revisions": a merge leaves the survivor's key) |
| D2e | the same, behind F5 | find "numbat release branch" | `"provenance":{"author":"bob","scope":"workspace"}` | holds: the author is the person whose session revised it last |
| D2f | the same, behind F6 | find "wombat deploy script"; read of its key | `"results":[]`; `"outcome":"missing"` | holds |
| D2g | `[1,2]`, `bob` | the find of her note's words and 7 reads of her keys and ids | `"results":[]`, `complete`; 7 times `"outcome":"missing"` | R1371 holds |

No tool of the tool mode writes (`tools/list`: `memory_find`, `memory_read`), as the README's table says; the contract's `write` is ticket work (#2079, #2080) and was not walked.

## E. Sends repeated behind a restart, and the same words under a new call

| Cell | Who, where | Act | Answer | Count | Verdict |
| --- | --- | --- | --- | --- | --- |
| E1 | alice, Pi | `create` "Alice wants numbat commit subjects under sixty characters" | `"applied"`, `Kept for alice alone` | 2/1 -> 3/2 | holds |
| E2 | alice, OC | `create` with `forProject: true` "The numbat release branch is named cut-monthly" | `"applied"`, `Kept for the project ...` | 3/2 -> 4/2 | holds |
| restart | | SIGTERM to the seat's daemon, a new start on the same data root | | 4/2 | |
| E3 | alice, Pi | E1 again, the same call id | `"already applied"`, `"commitSeq":6` | 4/2 | once holds |
| E4 | alice, OC | E2 again, the same call id | `"already applied"`, `"commitSeq":7` | 4/2 | once holds |
| E5 | alice, OC | B4 again (a revise), the same call id | `"already applied"`, `"commitSeq":4` | 4/2 | once holds |
| E6 | alice, Pi | the words of E1 under a new call id, the same session | `"applied"`, a second memory `mem_423f...` | 4/2 -> 5/3 | silent: a new call is a new write |
| E7 | alice, OC | the words of E1 once more, in the other harness | `"applied"`, a third memory `mem_412e...` | 5/3 -> 6/4 | silent |
| E8 | nobody, Pi | E1's session and call id, with no name | `Error: The write named an id the registry already holds; retrying the same write cannot succeed.` | 6/4 | once holds |
| E9 | alice, Pi | E1's session and call id, now with `forProject: true` | `Error: The operation key was already used.` | 6/4 | once holds |
| E10 | alice, Pi | list, pages 1 and 2 | `6 memories ... 4 of them are kept under that name, 2 for the project.`; three lines `yours: Alice wants numbat commit subjects under sixty characters` | 6/4 | holds |

## F. Merges, a share, an archive

| Cell | Who, where | Act | Answer | Count | Verdict |
| --- | --- | --- | --- | --- | --- |
| F1 | alice, OC | `merge` of the three copies of E1, E6 and E7 | `"applied"`, survivor `mem_d6c6...`, `Kept for alice alone` | 6/4 -> 4/2 | R1762 holds; a merge in OpenCode of notes written in both harnesses took effect |
| F2 | alice, OC | F1 again, the same call id | `"already applied"` | 4/2 | once holds |
| F3 | alice, Pi | `merge` of her own note with the project's of another category | `merge targets span categories (ARCHITECTURE, PROJECT_RULES); one survivor cannot replace facts from different categories. ...` | 4/2 | holds |
| F4 | alice, Pi | `revise` of her own note with `forProject: true`, reason "share it with the project" | `"applied"`, `Kept for alice alone: ...` | 4/2 | R1762 holds; the argument is left out of account without a word (finding 3) |
| F5 | bob, Pi | `revise` of the project's note that Alice's agent wrote in OpenCode | `"applied"`, `mem_190a...`, `Kept for the project ...` | 4/2 | R1803 holds |
| F6 | nobody, OC | `archive` of the project's note of A2 and B5 | `"applied"`, `The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.` | 4/2 -> 3/2 | holds |
| F7 | nobody, OC | F6 again, the same call id | `"already applied"` | 3/2 | once holds |
| F8 | alice, Pi | `archive` of the same memory, a new call | `memory not found or not visible from this project: mem_b17d...` | 3/2 | holds |

## G. The person's own marks

| Cell | Who, where | Act | Answer | Count | Verdict |
| --- | --- | --- | --- | --- | --- |
| G1 | alice, Pi | `mark_stale <the project's note>`, no `--yes` | `## Eidnara Memory: Applied` ... `Disposition active -> stale` ... `Receipt #14.` `This memory is kept for the project and not under the name "alice": a mark on it holds for every session of this project, whatever name it has.` | 3/2 | R1773 contradicted: written at once, the sentence behind the receipt (finding 2) |
| G2 | alice, Pi | `mark_stale <her own note>`, no `--yes` | `## Eidnara Memory: Applied` ... `Receipt #15.` | 3/2 | the list's "You confirm it first" contradicted |
| G3 | alice, OC | list | `stale, not in block, the project's: ...`; `stale, not in block, yours: ...` | 3/2 | a mark made in Pi shows in OpenCode |
| G4 | bob, Pi | list | `stale, not in block, the project's: The numbat release branch is named cut-weekly` | 3/2 | Alice's mark holds for Bob; nothing says who marked it |
| G5 | alice, OC | search "numbat commit subjects" | both results `trust=[stale] (marked stale: it no longer holds)` | 3/2 | holds |
| G6 | bob, Pi | search "numbat release branch" | `trust=[stale] (marked stale: it no longer holds)` | 3/2 | holds |
| G7 | alice, OC | `mark_stale <her own note>` again, the other harness | `Applied` ... `Disposition stale -> stale` ... `Receipt #16.` | 3/2 | a commit that changes nothing (seat h354's finding 5, again) |
| G8 | alice, Pi | the same again in the session of G2 | `## Eidnara Memory: Unchanged` `... is stale already, so mark_stale changes nothing. Nothing was written.` | 3/2 | holds |
| G9 | bob, Pi | `mark_stale <the project's note>`, already stale | `Applied` ... `stale -> stale` ... `Receipt #17.` and the sentence on whom it reaches | 3/2 | as G7 |
| G10 | alice, OC | her agent's `revise` of the note she marked stale | `"applied"`; G11's list shows the successor with no `stale` | 3/2 | the person's mark is gone (seat h277's finding, again) |
| I4 | alice, OC | `explicit_reject <the project's note>`, no `--yes` | `## Eidnara Memory: Confirmation Needed` `Nothing was written.` ... `This memory is kept for the project and not under the name "alice": a mark on it holds for every session ...` | 8/5 | R1773 holds where a question is asked |
| I1 | alice, OC | `get` by two earlier ids of a corrected note | the newest version, with `"... is an earlier version of mem_7fd8...; this answer is for the newest."` twice | 8/5 | R1369 holds |
| I2 | alice, Pi | list by an earlier id | the same sentence and the newest version's line | 8/5 | R1369 holds |
| I3 | alice, Pi | `mark_stale` under an earlier id | `## Eidnara Memory: Not Applied` ... `Nothing was written. To mark the newest version, run:` `/eidnara-memory-mark mark_stale mem_7fd8...` | 8/5 | R1369 holds |

## H. A reject, the same words again, a memory that no tool made, a session under another name

| Cell | Who, where | Act | Answer | Count | Verdict |
| --- | --- | --- | --- | --- | --- |
| H1 | alice, Pi | `explicit_reject <her own note>`, no `--yes` | `Confirmation Needed` ... `This cannot be taken back: the memory has no valid approval, so no mark brings it back.` | 3/2 | holds |
| H2 | alice, Pi | the same with `--yes` | `Applied` `explicit_reject: you do not want it. No list and no search shows it, ...` `Receipt #19.` | 3/2 | holds (a rejected memory stays in the host's count) |
| H3 | alice, OC | her agent's `create` of the rejected words | `"applied"`, a new id `mem_1717...`, `Kept for alice alone` | 3/2 -> 4/3 | R106 contradicted as a person reads it (finding 4) |
| H4, H5 | alice, OC | search and list | the new memory found and listed as `yours` | 4/3 | as H3 |
| O1 to O6 | nobody, Pi and OC (project p4) | `create`; `explicit_reject --yes`; the same words by a new session in Pi and by one in OpenCode | `applied`, `Applied ... Receipt #45.`, `applied`, `applied`; the list shows two memories of the same words | 0/0 -> 1/0 -> 1/0 -> 2/0 -> 3/0 | R106 contradicted (finding 4) |
| H6 | host | a seeding `put` for the project with the lineage `bilby-host` | `{"object_id":"mem_1eb7...","revision":1}` | 4/3 -> 5/3 | holds |
| H7 | alice, Pi | list | `not in block, the project's: The bilby service must answer within two seconds` | 5/3 | holds |
| H8 | alice, Pi | her agent's `revise` of it | `Error: Admission policy rejected the request and this delivery wrote nothing: ... or is a memory kept for the whole project that this tool did not write, which this tool can change in no session that names a principal. Tell the user the two ways ...` | 5/3 | R1803 holds |
| H9 | alice, Pi | her agent's `archive` of it | the same refusal | 5/3 | R1803 holds |
| H10 | nobody, OC | the same `revise` in a session with no name | `"applied"`, `Stored for search. ...` | 5/3 | R1803 holds: the bound is the named session's alone |
| H12 | bob, Pi | `create` under the session id that served Alice's calls | `"applied"`, `Kept for bob alone` | 5/3 -> 6/4 | silent: the tool's route holds a session id to no name (README lines 1789 to 1790 speak of a session that Eidnara served, which this rig does not make) |
| H14 | nobody, Pi | `create` under the same session id | `"applied"`, `Stored for search.` | 6/4 -> 7/4 | silent |
| H15 | alice, OC | `create` under the session id of the session with no name | `"applied"`, `Kept for alice alone` | 7/4 -> 8/5 | silent |

## I. The operator's erase of a note of Alice's own

| Cell | Who, where | Act | Answer | Count | Verdict |
| --- | --- | --- | --- | --- | --- |
| I5 | alice, Pi | `create` "Alice keeps the dunnart token in the file named secrets.env" | `"applied"`, `Kept for alice alone` | 8/5 -> 9/6 | holds |
| I6 | host | `workspace erase-record --workspace w --directory <p1> --key <id> --operator op-h383` | standard error: `no memory of that workspace or project has that key where this command reaches; nothing was written; a memory kept for one principal is reached only with --principal <name>`; status 1 | 9/6 | R1557 holds |
| I7 | host | the same with `--principal bob` | the same line; status 1 | 9/6 | R1557 holds |
| I8 | host | the same with `--principal alice` | `{"joined":[],"state":"done"}`; status 0 | 9/6 -> 8/5 | R1557 holds |
| I9 | host | I8 again | `{"joined":[],"state":"done"}`; status 0 | 8/5 | once holds |
| I10 | alice, Pi | I5 again, the same call id, behind the erase | `Error: The operation key was already used.` | 8/5 | once holds; the text did not come back (0 files under the data root hold the word `dunnart`) |
| I11, I12 | alice, OC | `get` and search | `"missingObjectIds":["mem_deed..."]`; `No results found` | 8/5 | holds |
| I13 | alice, OC | the erased words under a new call | `"applied"`, a new memory | 8/5 -> 9/6 | silent for the tool (the contract says it of its `write`) |

## J. The seeding statement with an author (project p2)

| Cell | Act | Answer | Count | Verdict |
| --- | --- | --- | --- | --- |
| J1 | `put`, name `n1`, `"author":"alice","own":true` | `{"object_id":"mem_bb60...","revision":1}` | 0/0 -> 1/1 | R1158 holds |
| J2 | J1 again | the same line | 1/1 | once holds |
| J3 | `put`, name `n1`, `"author":"alice"`, another text | a second memory | 1/1 -> 2/1 | R1158 holds (an own memory apart from another of the same name) |
| J4 | `put`, name `n1`, `"author":"bob","own":true` | a third | 2/1 -> 3/2 | R1158 holds |
| J5 | `put`, name `n1`, no author | a fourth | 3/2 -> 4/2 | R1158 holds |
| J6 | `put` with `"own":true` and no author | `eidnara-host: --seed: the statement is its author's own and names no author`, the usage, status 2 | 4/2 | holds |
| J7 to J9 | lists of alice (Pi), bob (OC), nobody (OC) | alice 3 memories, 1 `yours`; bob 3, 1 `yours`; nobody 2 | 4/2 | holds: a host's own note for a person is read in Pi and OpenCode under that name alone |
| J10 | `correct` of J1 with `"author":"alice"` and no `own` | `seeding rejected (invalid: invalid_input); nothing was written`, status 1 | 4/2 | R1158 holds ("states both members again"); the word says not which member is missing |
| J11, J12 | the same with no author; as bob with `own` | `seeding rejected (invalid: not_found); nothing was written` | 4/2 | R1158 holds |
| J13 | the same with both members | `{"object_id":"mem_8131...","revision":2}` | 4/2 | R1158 holds |
| J14 | J13 again | the same line | 4/2 | once holds |
| J16 | a second `correct`, naming J13's print | `{"object_id":"mem_6734...","revision":3}` | 4/2 | holds |
| J17, J18 | `retire` of Bob's own with no author; as alice | `seeding rejected (invalid: not_found)` | 4/2 | R1158 holds |
| J19 | `retire` of Bob's own with `"author":"bob"` | the pair it was given, status 0 | 4/2 -> 3/1 | R1158 holds ("a retire needs the route's principal alone") |
| J20 | J19 again | the same line | 3/1 | once holds |
| J21 | `retire` by bob of the workspace's note that alice's statement wrote (lineage `eidnara_memory`) | the pair, status 0 | 3/1 -> 2/1 | R1158 holds |

## K. A write whose answer is lost (project p3)

| Cell | Who, where | Act | Answer | Count | Verdict |
| --- | --- | --- | --- | --- | --- |
| K1 | alice, Pi | `create` from a new process while the seat's daemon is stopped (SIGSTOP) | after 2.1 s: `Error: Memory is unavailable because the daemon is not running. If an earlier delivery of this call was stored, its memory is `mem_7416...`: read it before you send the call again.` | 0/0 | holds (the daemon ran and was stopped; the words say "not running") |
| K2 | alice, Pi | the same call again, the daemon continued | `"applied"`, the id that K1 named | 0/0 -> 1/1 | once holds |
| K3 | alice, Pi | a third time | `"already applied"` | 1/1 | once holds |
| K6 | alice, Pi | one process with its route open; the daemon stopped ahead of the `create` | after 10.0 s: `Error: The memory request was interrupted after it was sent and may have been applied; read the memory back to see whether it took effect. If this call was stored, its memory is `mem_e1ef...`: read it before you send the call again.` | 1/1, also 4 s behind the continue | holds |
| K7 | alice, Pi | the same call again, 20 s later, the same process | `"applied"`, the id that K6 named | 1/1 -> 2/2 | once holds |

## L. What an agent in the other harness can read of whose a memory is (project p3)

| Cell | Who, where | Act | Answer | Count | Verdict |
| --- | --- | --- | --- | --- | --- |
| L1 | alice, Pi | `create` with `forProject: true` | `Kept for the project ...` | 2/2 -> 3/2 | holds |
| L2 | alice, OC | search "bandicoot report" | two results, the project's and her own, both `(kept for search; no line of its own in <project-memory>)` | 3/2 | silent; the words are the README's for the other kind (finding 3) |
| L3 | alice, OC | `get` of both | no member says whose | 3/2 | silent (finding 3) |
| L4 | alice, OC | `merge` of her own with the project's, one category | `merge targets are kept for different readers (for alice alone, and for the project); one survivor cannot stand for both. Merge the memories of one kind.` | 3/2 | holds; the first answer that tells the agent |
| L5 | alice, OC | `revise` of her own with `forProject: true` | `"applied"`, `Kept for alice alone: ...` | 3/2 | R1762 holds; the argument is not spoken of |
| L6 | alice, OC | `revise` of the project's with `forProject: false`, reason "keep this for alice alone" | `"applied"`, `Kept for the project ...`; the reason is then served to Bob as the memory's rationale | 3/2 | R1762 holds; the argument is not spoken of |

## M and N. The two prototypes (commits on this branch, on top of `33bded449b`)

| Cell | Who, where | Act | Tip | Prototype |
| --- | --- | --- | --- | --- |
| M1 | bob, Pi | `mark_stale <the project's note>`, no `--yes` | `Applied`, written at once (G1, G9) | `## Eidnara Memory: Confirmation Needed` `Nothing was written. To apply it, run:` ... `mark_stale on mem_395b... changes its mark (active -> stale) and no surface that serves it.` `This memory is kept for the project and not under the name "bob": a mark on it holds for every session of this project, whatever name it has.` |
| M3 | alice, OC | `mark_stale <her own note>`, no `--yes` | `Applied` (G2) | `Applied` ... `Receipt #42.` (unchanged) |
| M4 | nobody, OC | `mark_stale <the project's note>`, no `--yes` | `Applied` | `Applied` ... `Receipt #43.` (unchanged: a session with no name is asked nothing) |
| N1 | alice, OC | search that finds her own note | `(kept for search; no line of its own in <project-memory>)` (B1, L2) | `(kept for this user alone, not for the project; no line of its own in <project-memory>)` |
| N2 | alice, OC | `get` of her own and the project's | no member (B3, L3) | `"keptFor":"the project"` and `"keptFor":"this user alone"` |
| N4 | bob, Pi | `get` of both | the project's alone | the project's alone, with `"keptFor":"the project"` |
| N5, N6 | nobody, OC | search and `get` | as at the tip | unchanged: no member in a session with no name |

## The seat's tests in the real harnesses

| Test (`packages/e2e-tests/tests/`) | Harness | Tip `33bded449b` | First prototype `2c6bbef26d` | Both prototypes |
| --- | --- | --- | --- | --- |
| `named-person-mark-on-tool-note-pi.test.ts` | Pi 1.10.0, RPC mode; Alice's note written by the tool body, Bob marks | fails 3 of 3: `"method": "entry"`, `## Eidnara Memory: Applied` | passes 3 of 3 | passes 1 of 1 |
| `named-person-mark-on-tool-note-opencode.test.ts` | OpenCode 1.19.6; the scripted model calls `eidnara_memory` with `forProject: true`, then `opencode run --command eidnara-memory-mark -- mark_stale <id>` | fails 3 of 3: `Error: Eidnara Memory: Applied` | passes 3 of 3 | passes 1 of 1 |
| `named-session-pi.test.ts` (the repository's) | Pi 1.10.0 | passes 2 of 2 | passes 2 of 2 | passes 2 of 2 |
| `pi-rust-delivery.test.ts` (the repository's; an own note in a real session) | Pi 1.10.0 | not run by the seat | not run | passes 2 of 2 |

## The counts

- Second sends of a write, a correction, a retirement or an erase under the identity of the first: 17 (A3, A4, B6, B7, E3, E4, E5, F2, F7, I9, J2, J14, J20, K3, and the refused E8, E9, I10). In 17 of 17 the count behind the send was the count ahead of it. Two further sends were the first to take effect behind an answer that had not come (K2, K7), and each took effect once.
- The same words under a new call: 6 (E6, E7, H3, I13, O3, O4). 6 of 6 stored a further memory; three of them (H3, O3, O4) stored words that the person had rejected and one (I13) words that the operator had erased.
- A mark typed again: 3 (G7, G8, G9). In its own session it answered `Unchanged` and wrote nothing (G8); from the other harness and from another person's session it answered `Applied` on a commit that changed nothing (G7, G9).
- Corrections made in another harness than the one that wrote the memory's newest version, by a session that may: 9 (B4, B5, F1, F4, F5, G2, L5, L6, and H10 on the host's). 9 of 9 took effect, and the lists of both harnesses and the tool mode showed them (G3, F9, D2a to D2e).
- Acts by a session that may not (another name, or none, on a person's own note; a named session's agent on a shared memory that no tool made; a seeding statement under another author or none): 13 (C5, C6, C7, C11, C12, H8, H9, I6, I7, J11, J12, J17, J18). 13 of 13 refused, nothing written.
- Reads of a person's own note by another name or by none: 7 in the plugins (C1, C3, C4, C8, C9, C10, C13) and 11 in the tool mode (the finds of D1a, D1f and D1g, and D2g's find and seven reads); 0 of 18 served it. Under her own name and version 1 alone the tool mode left it out as well (D1c), as the README says.
- Sentences of the README that a run contradicts: 3 (R455; R1773's second half, with the list's "You confirm it first"; R106 as a person reads it). Sentences that held in every cell tried: R40, R180, R1762, R1777, R1803, R1369, R1371, R1557, R1158.
- A tool-only harness wrote nothing: the tool mode lists two tools and neither writes, as the README's table says.

## What a pass here leaves unestablished

The agent's calls were made by a driver with the arguments that the tool's schema gives a model, so nothing here says what a
model does with `forProject` when a person says "remember that for the team". The daemon was the fixture daemon; an installed
daemon, its capture, its reviews and a ranked search were not in the run, so R40's and line 1796's words on the ranked search
and line 106's words on captured text were not tried. Each cell ran once, but the two tests (3 runs each at the tip and at
the first prototype). OpenCode's terminal and Pi's interactive terminal were not driven.

## P and Q. Run behind the table's first filing (23:58 to 00:00 UTC)

| Cell | Who, where | Act | Answer | Count | Verdict |
| --- | --- | --- | --- | --- | --- |
| P1 | host | `workspace archive --workspace w --directory <p3> --operator op-h383` | `{"state":"archived","at":"2026-12-30T23:58:50Z"}`; `the workspace is archived; its memory is kept and its people are served as with memory off, but a mark of theirs is refused as well` | 3/2, `"state":"archived"` | holds |
| P2 | alice, Pi | `create` of a note of her own under the archive | `Error: Admission policy rejected the request and this delivery wrote nothing: either the policy refuses this content, or the daemon reads memory as off for this session (... or the operator archived it), and then no retry can succeed, or none before the operator's restore.` | 3/2 | holds |
| P3, P4 | alice, OC | list; search | `... has no memory to list. ... The project's operator may have archived it as well.` ... `This session reads as "alice".`; `No results found` | 3/2 | holds |
| P5 | alice, Pi | `mark_stale <her own note> --yes` | `## Eidnara Memory: Preview Refused` ... `(invalid:admission_policy)` | 3/2 | holds |
| P6 | host | `workspace restore ...` | `{"state":"open"}` | 3/2 | holds |
| P7 | alice, Pi | P2 again, the same call id | `"applied"`, `Kept for alice alone` | 3/2 -> 4/3 | once holds: the refused send had spent nothing |
| P8 | alice, Pi | a third time | `"already applied"` | 4/3 | once holds |
| Q1 to Q7 | seven names, Pi (project p5) | `create` under `alice@example.com`, `Alice Smith`, a UUID, 40 hexadecimal digits, `alice.smith+work@corp.example`, `DOMAIN\alice`, `José` | 7 times `"applied"`, `Kept for <the name> alone` | 0/0 -> 7/7 | holds: a name of each of these forms writes |
| Q8, Q9 | two names in the form of a key (made up: `ghp_` and 36 characters; `sk-proj-` and 48), Pi | `create` | 2 times `"applied"`, and the answer prints the name | 7/7 -> 9/9 | not followed: `docs/host-wire-protocol.md` line 4494 says that a route in whose principal the scanner finds a secret is refused every write; whether the scanner knows these two made-up values was not looked at |

With these the counts read: second sends under the identity of the first 18 of 18 (P8 added), three sends that were the
first to take effect behind an answer that had not come or a refusal (K2, K7, P7), and acts by a session that may not
15 of 15 refused (P2 and P5 added, under the operator's archive).

## S, T and U. Run behind the table's filing (00:03 to 00:05 UTC on 31 December)

| Cell | Who, where | Act | Answer | Count | Verdict |
| --- | --- | --- | --- | --- | --- |
| S1 | alice, Pi (project p3) | `create` of a note of her own | `"applied"`, `Kept for alice alone` | 4/3 -> 5/4 | holds |
| S2 | alice, OC | the same call from the other harness, under the session and call id of S1 | `Error: The write named an id the registry already holds; retrying the same write cannot succeed.` | 5/4 | once holds |
| S3 | alice, Pi | S1 again | `"already applied"` | 5/4 | once holds |
| S4 | bob, Pi | the same session and call id under another name | the refusal of S2 | 5/4 | once holds |
| T1 | nobody, Pi (project p4) | the `create` of O1 again, the same call id, behind the person's reject of what it wrote | `"outcome":"already applied"`, `"served":"search_only"`, `"note":"Stored for search. ..."`; a `get` of the id it names lists it as missing | 3/0 | once holds; the answer speaks of the first send and not of the memory as it stands, as the contract says of a `write` sent again |
| T3, T4 | nobody, OC and Pi | another session archives the note of O3; O3's `create` again, the same call id | `"applied"` (the archive); `"already applied"`, `Stored for search`; a `get` lists it as missing | 3/0 -> 2/0; 2/0 | once holds; as T1 |
| U1 | host | `workspace delete-memory --workspace w --directory <p5> --operator op-h383` over nine notes of nine names | `{"joined":[],"state":"done"}` | 9/9 -> 0/0 | README lines 450 to 451 hold: the delete takes the memories "whoever stated them, with a name or without" |
| U3 | the first name, Pi | Q1's `create` again, the same call id, behind the delete | `Error: The operation key was already used.` | 0/0 | once holds |
| U4 | the first name, Pi | the same words under a new call | `"applied"` | 0/0 -> 1/1 | silent |

With these: second sends under the identity of the first 24 of 24 left the count as it was (S2, S3, S4, T1, T4 and U3
added to the 18).

## The seat's further tests in the real harnesses (00:02 to 00:12 UTC on 31 December)

| Test (`packages/e2e-tests/tests/`) | Harness | Tip `33bded449b` | With the prototypes |
| --- | --- | --- | --- |
| `rejected-words-written-again-opencode.test.ts` | OpenCode 1.19.6: the scripted model's `create`, `opencode run --command eidnara-memory-mark -- explicit_reject <id> --yes`, the same `create` in a second session | fails 3 of 3: the second write is `applied` and the list holds the memory (the prototypes touch neither call) | not changed by either prototype |
| `reads-say-whose-opencode.test.ts` | OpenCode 1.19.6, `principal` alice: two writes, a search and a `get`, each a real session | fails 3 of 3: the search's line for her own note says `(kept for search; ...)` | passes 3 of 3 at the second prototype |
| `named-person-two-harnesses.test.ts` | OpenCode 1.19.6 and Pi 1.10.0 on one daemon and one directory: OpenCode's agent writes a note for Alice and one for the project and corrects hers; Pi lists for Alice and for Bob; Alice marks in Pi; OpenCode's agent searches | passes 3 of 3 (15 expectations) | passes 3 of 3 |

The third test is the walk's cells A1, A2, B2, B4, C3, G2 and G5 made by the harnesses themselves, with OpenCode as the
writer and Pi as the reader: the write, the correction and the mark each showed in the other harness, and the second
person was listed the project's note alone.
