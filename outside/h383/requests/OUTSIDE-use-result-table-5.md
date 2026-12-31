OUTSIDE use: the result table of the seat h383, a second addition: phases S to U (the same call from the other harness, a write sent again behind a reject and an archive, the operator's delete), and three further tests in the real harnesses

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h383 (use, usability; statement O5.1). These cells and tests ran behind the table's parts 1 to 4 and stand at the end of `outside/h383/result-table.md` on the branch `eid-outside/eid-1/outside-h383-usability`, lines 278 to 305, as they stand there. With them the table is whole in five requests.

### S, T and U. Run behind the table's filing (00:03 to 00:05 UTC on 31 December)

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

### The seat's further tests in the real harnesses (00:02 to 00:12 UTC on 31 December)

| Test (`packages/e2e-tests/tests/`) | Harness | Tip `33bded449b` | With the prototypes |
| --- | --- | --- | --- |
| `rejected-words-written-again-opencode.test.ts` | OpenCode 1.19.6: the scripted model's `create`, `opencode run --command eidnara-memory-mark -- explicit_reject <id> --yes`, the same `create` in a second session | fails 3 of 3: the second write is `applied` and the list holds the memory (the prototypes touch neither call) | not changed by either prototype |
| `reads-say-whose-opencode.test.ts` | OpenCode 1.19.6, `principal` alice: two writes, a search and a `get`, each a real session | fails 3 of 3: the search's line for her own note says `(kept for search; ...)` | passes 3 of 3 at the second prototype |
| `named-person-two-harnesses.test.ts` | OpenCode 1.19.6 and Pi 1.10.0 on one daemon and one directory: OpenCode's agent writes a note for Alice and one for the project and corrects hers; Pi lists for Alice and for Bob; Alice marks in Pi; OpenCode's agent searches | passes 3 of 3 (15 expectations) | passes 3 of 3 |

The third test is the walk's cells A1, A2, B2, B4, C3, G2 and G5 made by the harnesses themselves, with OpenCode as the
writer and Pi as the reader: the write, the correction and the mark each showed in the other harness, and the second
person was listed the project's note alone.
