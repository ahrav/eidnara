OUTSIDE use: the result table of the seat h383, part 1 of 3: the sentences, and phases A to E (writes, corrections in the other harness, the other name, the tool mode, sends repeated behind a restart)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h383 (use, usability; statement O5.1). The table stands whole as `outside/h383/result-table.md` on the branch `eid-outside/eid-1/outside-h383-usability`; this is its part 1 of 3, lines 1 to 114, as it stands there.

### Result table of the outside seat h383 (use, usability; statement O5.1)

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

### A. Alice writes in Pi (project p1)

| Cell | Who, where | Act | Answer | Count | Verdict |
| --- | --- | --- | --- | --- | --- |
| A1 | alice, Pi | `create` "Alice prefers quokka-width four tabs in zig files" | `"outcome":"applied"` ... `"note":"Kept for alice alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. ..."` | 0/0 -> 1/1 | R1762, R180 hold |
| A2 | alice, Pi | `create` with `forProject: true` "The wombat deploy script lives in tools/deploy.zig" | `"applied"` ... `"note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. ..."` | 1/1 -> 2/1 | R1762, R1777 hold |
| A3 | alice, Pi | A1 again, the same call id, a new process | `"outcome":"already applied"`, the same `objectId` | 2/1 | once holds |
| A4 | alice, Pi | A2 again, the same call id | `"already applied"` | 2/1 | once holds |

### B. Alice finds and corrects them in OpenCode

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

### C. Bob and a session with no name ask for Alice's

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

### D. A tool-only harness reads them (the tool mode, the README's second launch)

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

### E. Sends repeated behind a restart, and the same words under a new call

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

