OUTSIDE use: result table, part 1 of 4 (the word forProject, #2558)

## What I need

Nothing. This is the result table of an outside seat, for the lead.

## What I have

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
