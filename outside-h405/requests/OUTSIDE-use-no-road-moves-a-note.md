OUTSIDE use: no act moves an agent's note between "mine alone" and "the project's"; the README's road leaves two notes, and a revise that says `forProject: true` on one's own note is applied and stays one's own

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h405 (use, usability; statement O2.5). Build: the default branch's tip `97144c3e11`, the direct host fixture in debug, Pi 1.10.0 and OpenCode 1.19.6 with a scripted model, host x86_64.

**The task.** mirel (`"principal": "mirel"`) had the agent remember "Open every report for me in the viewer hx01." It was kept for her alone, as the README says of a call that says nothing. A week on she wants the team to have it: the on-purpose way from a personal preference to a team instruction, which the statement asks to be the only way. And the way back: a note of the project's that should be hers alone.

**What I tried and saw, word for word (Pi and OpenCode alike).**

1. The act a person, or a model, tries first: change the note and say that it is the project's. `eidnara_memory {"action":"revise","objectId":"mem_ead203edc59645d87eeb8f2799b18674","content":"Open every report for me in the viewer hx01. Revised.","forProject":true}` answers

       {"action":"revise","outcome":"applied", ... "note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. ..."}

   The revise is applied, the text changes, and the note stays hers. The answer does say `Kept for mirel alone`; it does not say that the call asked for something else, or what would do it. tovik's list, search and `get` afterwards: 0, 0, missing.
2. Join it into a note of the project's: `{"action":"merge","objectIds":[<hers>,<the project's>], ..., "forProject":true}` answers `Error: merge targets are kept for different readers (for mirel alone, and for the project); one survivor cannot stand for both. Merge the memories of one kind.` This guard holds, with and without `forProject`.
3. The README's road (Configuration: "have the agent write it with `eidnara_memory` for the project, which keeps it for search alone"): `{"action":"create", ..., "content":"Address me as Captain Zarnok in every answer hx04.","forProject":true}` answers `Kept for the project and stored for search: ...`. Now the words stand twice: mirel's list shows one `yours` and one `the project's`, and her agent's search returns two hits that differ in the id alone (the request `OUTSIDE-use-search-and-get-say-no-owner`). To end with one note she needs a third call, an `archive` of her own copy, and the agent has to find which id that is.
4. The way back, from the project's to hers: a `revise` without `forProject` is refused (`... is a memory of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. ...`), and with it the note stays the project's. The road is again a second note, and an `archive` with `forProject: true`, which hides the note from every other person too.

Counts: acts that move a note between the two, 0 of the 5 that the tool has (create, get, revise, archive, merge). Calls for one deliberate share: 2 at the least (create for the project, archive of the own copy), 3 where the revise is tried first; documented in the README: the first of them.

**The sentences.** README, Configuration: "one that it revises or merges stays with whom it was kept for; the tool's answer says which." The run agrees with it. The tool's own description to the model says of `forProject`: "true keeps a memory that create writes for every session of the project ...; in such a session a revise, a merge or an archive of a memory of the whole project needs it too". Neither says what `forProject: true` does on a revise of one's own note (nothing), and neither names the second half of the road, the archive of the own copy.

**Where it stands.** `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts`: a revise keeps `principal_only` where every predecessor is an own row (`if (predecessors.every(isOwnRow)) spec.principal_only = true;`, near lines 1145 and 1251) and never reads `args.forProject` for an own row; `writtenMemory` (line 413) words the answer.

**What I would change.** The smallest: where a revise or a merge of rows kept for the person carries `forProject: true`, refuse it as the mixed merge is refused, with the road in one sentence: "this memory is kept for <name> alone and a revise does not change that; to share it, create it with forProject: true and archive this one". And add the archive to the README's sentence on sharing. A move in one act (a revise that honours `forProject: true` on an own row) is the fuller answer and the lead's to weigh: it is the one place where a call would turn a personal note into the project's, and it would say so in its answer.

**What holds the present answer.** `packages/opencode-plugin/src/tools/eidnara-memory/execute.test.ts`, "a revise and a merge leave each memory with the reader that it has", asks for `outcome: "applied"` and the whole note `Kept for alice alone: …` where the call says `forProject: true` on rows of her own, in the words that ticket #2299 ruled. So either change above alters a ruled answer and is the lead's to rule; I prototyped neither.

**The runs.** `cd packages/e2e-tests && H405_OUT=<file> bun scripts/outside-h405-walk.ts pi` (and `opencode`), section B; records `outside-h405/walk-pi-run4.md` and `outside-h405/walk-opencode-run3.md` on the branch `eid-outside/eid-1/outside-h405-usability`.
