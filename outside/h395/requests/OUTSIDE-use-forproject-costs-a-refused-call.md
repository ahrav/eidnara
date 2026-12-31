OUTSIDE use: under a name, each change of a project's note costs the agent a refused call first, since no read says whose a memory is

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h395 (use, usability; statement O5.1), build of the default branch at `9d78a21f2e`, host x86_64, 31 December 2026.

**The sentences walked.** #2558 (on the default branch since 00:34 UTC on 31 December). README lines 1834 to 1836: "In a session with a name, the agent can revise or retire a memory that the whole project shares only where the memory tool made it in the first place, in whatever session, and only where its call says that the change is for the project". The description of `eidnara_memory` where the route names the user: "A change of a memory of the whole project needs forProject: true as well." The refusal: "... is a memory of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true."

**What held.** The word works as the documents say, in both harnesses and across them, and every second send took effect once. Under the names "alice" and "bob", on notes written in the same harness and in the other one: 5 first calls of 5 without the word were refused with that sentence and wrote nothing (a revise in OpenCode of a note written in Pi, an archive in Pi of a note written in OpenCode under no name, a merge in OpenCode, a revise in Pi by the second person, an archive in OpenCode); 7 calls of 7 with the word were applied, each once (one of them by the second person on a note that the first person's agent wrote, one under the same tool-call id that had been refused without the word); 4 second sends of 4 answered "already applied" and left the count of `eidnara-host workspace show` as it was; a session with no name changed a project's note without the word, 2 of 2; a note kept for the person alone was revised with the word and stayed hers, and the answer said "Kept for alice alone"; a merge of her own note with a project's was refused with and without the word ("kept for different readers"); a rule that rests on the user's own statement was refused by the daemon with and without the word, by a sentence that names the two commands of the person and does not ask for the word. Cells B1 to B11, C1 to C6, J1 to J9, K1 and K2; records `phase-b1.txt`, `phase-b2.txt`, `phase-c2.txt`, `phase-j1.txt`, `phase-k1.txt`.

**Where the path wastes a step.** Whether a memory is "of the whole project" is what decides if a change needs the word, and the agent cannot read it before it calls. The two reads that an agent makes ahead of a change say the same of a note of the project's and of a note kept for the person alone. Cell K3, a `get` of one of each, under the name "alice":

```
{"action":"get","knownAsOf":30,"memories":[{"objectId":"mem_dd860a4f1f68670b37ecff57d86fdbd9","category":"PROJECT_RULES","content":"Run the linter, the formatter and the type check before each commit.","labeled":true,"sensitivity":"normal","knownAsOf":30},{"objectId":"mem_bb32b5eb9bca727a08af8dbdd48cc7b9","category":"PROJECT_RULES","content":"Alice prefers commit messages of one line.","labeled":true,"sensitivity":"normal","knownAsOf":30}],"missingObjectIds":[]}
```

Cell K4, her agent's search, the same two rows:

```
[4] [memory] score=1.00 id=mem_dd860a4f1f68670b37ecff57d86fdbd9 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Run the linter, the formatter and the type check before each commit.
[5] [memory] score=1.00 id=mem_bb32b5eb9bca727a08af8dbdd48cc7b9 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Alice prefers commit messages of one line.
```

The first is the project's and the second is hers alone (the person's own list says so: "the project's", "yours", cell E11). So an agent that does what the description asks, and sets the word only for a change of the project's memory, learns which kind it holds from the refusal: one refused call ahead of every such change, 5 of 5 here. An agent that sets the word on every change is never refused (the word on her own note is taken and changes nothing, cell B11), and then the word asks it nothing.

**What stands beside this.** Seat h383 filed on 30 December that the agent's reads do not say whose a memory is (`OUTSIDE-use-reads-do-not-say-whose`, with a prototype of 28 lines, commit `b53a541435` on `eid-outside/eid-1/outside-h383-usability`, under which a search's line and a `get` say it). #2558 answered that finding's third part (a change that asks `forProject`). At the tip the reads are as they were, and since #2558 that costs a call each time.

**What I would change.** Say whom a memory is kept for in a `get` and in a search's line where the route names a person (h383's prototype does), so that the description's sentence can be followed at the first call.

**For the statement.** O5.1 was met in every cell: 7 corrections of 7 that the documents call possible took effect, each once, 5 of them in another harness than the one that wrote the memory, and 4 second sends of 4 wrote nothing more. This finding is about the step ahead of them.
