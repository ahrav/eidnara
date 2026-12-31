OUTSIDE use: the README still says that an agent's note reaches both named people

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h405 (use, usability; statement O2.5). Build: the default branch's tip `97144c3e11`, the direct host fixture in debug, Pi 1.10.0 and OpenCode 1.19.6 with a scripted model, host x86_64.

**The sentence.** README, "Two people on one machine", lines 481 to 483 at `97144c3e11`: "With a `principal` each, what was captured under a name is given to sessions of that name alone; what was captured before the names were set, and what the agent writes with `eidnara_memory`, stays the project's and reaches both."

**What a run shows.** Since #2483 the agent's note of a session that names a person is kept for that person unless the call says `forProject: true`, and the README's Configuration section says so ("What the agent creates with `eidnara_memory` in a session that names you is kept for you alone, unless its call says that it is for the project"). The two sections now disagree, and the run goes with Configuration:

- mirel (`"principal": "mirel"`) has the agent call `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01."}`. The answer, word for word: `"note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. ..."`.
- tovik (`"principal": "tovik"`), same project, same data root, a new session: `/eidnara-memory-mark list` says `This session reads as "tovik": 0 of them are kept under that name, 3 for the project.` and lists no line with hx01; `eidnara_search {"query":"hx01"}` answers `No results found for "hx01" in the memories of <project>`; `eidnara_memory get` of the note's id puts it under `missingObjectIds`.
- Counts, for the two notes that mirel's agent wrote with nothing said or with `forProject: false` and did not write again for the project (hx01, hx03): tovik's block lines 0, list rows 0, search hits 0, `get` 0 of 2, in Pi and in OpenCode alike. A third (hx04) reached him only as the copy that her agent wrote again with `forProject: true`, and the note written with `forProject: true` from the start (hx02) reached him on the list, a search and `get`.

**The run.** `cd packages/e2e-tests && H405_OUT=<file> bun scripts/outside-h405-walk.ts pi` (and `opencode`), on the branch `eid-outside/eid-1/outside-h405-usability`; the records are `walk-pi-run3.md` and `walk-opencode-run2.md` under `outside-h405/` on that branch (sections A and C).

**Where it stands.** `README.md` line 483. The sentence was right before #2483 (30 December 19:55 UTC) and #2533 rewrote the section around it without this clause.

**What I would change.** In that sentence, take the agent's note out of what "stays the project's": "what was captured before the names were set stays the project's and reaches both; what the agent writes with `eidnara_memory` is kept for the person whose session wrote it unless its call says that it is for the project, as Configuration says." One sentence of the README, no code.
