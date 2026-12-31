OUTSIDE use: the result table of the seat h383, part 2 of 3: phases F to L (merges, marks, a reject, the erase, the seeding statement, a lost answer, what a read says)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h383 (use, usability; statement O5.1). The table stands whole as `outside/h383/result-table.md` on the branch `eid-outside/eid-1/outside-h383-usability`; this is its part 2 of 3, lines 115 to 219, as it stands there.

### F. Merges, a share, an archive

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

### G. The person's own marks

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

### H. A reject, the same words again, a memory that no tool made, a session under another name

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

### I. The operator's erase of a note of Alice's own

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

### J. The seeding statement with an author (project p2)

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

### K. A write whose answer is lost (project p3)

| Cell | Who, where | Act | Answer | Count | Verdict |
| --- | --- | --- | --- | --- | --- |
| K1 | alice, Pi | `create` from a new process while the seat's daemon is stopped (SIGSTOP) | after 2.1 s: `Error: Memory is unavailable because the daemon is not running. If an earlier delivery of this call was stored, its memory is `mem_7416...`: read it before you send the call again.` | 0/0 | holds (the daemon ran and was stopped; the words say "not running") |
| K2 | alice, Pi | the same call again, the daemon continued | `"applied"`, the id that K1 named | 0/0 -> 1/1 | once holds |
| K3 | alice, Pi | a third time | `"already applied"` | 1/1 | once holds |
| K6 | alice, Pi | one process with its route open; the daemon stopped ahead of the `create` | after 10.0 s: `Error: The memory request was interrupted after it was sent and may have been applied; read the memory back to see whether it took effect. If this call was stored, its memory is `mem_e1ef...`: read it before you send the call again.` | 1/1, also 4 s behind the continue | holds |
| K7 | alice, Pi | the same call again, 20 s later, the same process | `"applied"`, the id that K6 named | 1/1 -> 2/2 | once holds |

### L. What an agent in the other harness can read of whose a memory is (project p3)

| Cell | Who, where | Act | Answer | Count | Verdict |
| --- | --- | --- | --- | --- | --- |
| L1 | alice, Pi | `create` with `forProject: true` | `Kept for the project ...` | 2/2 -> 3/2 | holds |
| L2 | alice, OC | search "bandicoot report" | two results, the project's and her own, both `(kept for search; no line of its own in <project-memory>)` | 3/2 | silent; the words are the README's for the other kind (finding 3) |
| L3 | alice, OC | `get` of both | no member says whose | 3/2 | silent (finding 3) |
| L4 | alice, OC | `merge` of her own with the project's, one category | `merge targets are kept for different readers (for alice alone, and for the project); one survivor cannot stand for both. Merge the memories of one kind.` | 3/2 | holds; the first answer that tells the agent |
| L5 | alice, OC | `revise` of her own with `forProject: true` | `"applied"`, `Kept for alice alone: ...` | 3/2 | R1762 holds; the argument is not spoken of |
| L6 | alice, OC | `revise` of the project's with `forProject: false`, reason "keep this for alice alone" | `"applied"`, `Kept for the project ...`; the reason is then served to Bob as the memory's rationale | 3/2 | R1762 holds; the argument is not spoken of |

