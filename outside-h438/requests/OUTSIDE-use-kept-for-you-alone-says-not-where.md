OUTSIDE use: "kept for you alone" names the person and not the project, in the tool's description, its answer, the block and the home notice

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h438 (use, usability; statement O2.5), host x86_64, build of the default branch's tip `92e7843059`, Pi 1.10.0, scripted model, direct host fixture; one data root, repositories `a`, `b`, `c`, the named person `mirel` in all three. The record is `outside-h438/walk-pi-run4.md` on the seat's branch (sections 4, 5b, 5c, 5g, 5h).

**What I did.** A person who wants a preference kept for herself asks her agent. In `b`, in a session that names her, the agent made the call that such a request leads to, with nothing said of whom it is for. Then, in `c`, her agent read the note by the id that the answer told it to keep.

**What I saw.** What her model is told of the tool (the last paragraph of the description and the schema's `forProject`, as the request carried them):

```
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
```

The call and its answer, in `b`:

```
eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Show me every diff in the pager zq03."}
{"action":"create","outcome":"applied","commitSeq":116,"knownAsOf":116,"objectId":"mem_528fc73bdf46c0ea4a3202093a79a7ce","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_528fc73bdf46c0ea4a3202093a79a7ce"]}
```

The same person's agent, in `c`, doing what the note says:

```
eidnara_memory {"action":"get","objectIds":["mem_528fc73bdf46c0ea4a3202093a79a7ce"]}
{"action":"get","knownAsOf":128,"memories":[],"missingObjectIds":["mem_528fc73bdf46c0ea4a3202093a79a7ce"]}
```

and the list, the block and a search of `c` hold 0 of `zq03` (section 5c). So the two sentences that the model has for telling the user where her preference now stands ("kept for this user alone", "Kept for mirel alone: no other person's session lists or finds it") are true and say nothing of the one bound that she meets next: it is kept for mirel in this project. The one word of that bound which the model is given stands 2,000 characters above, in the description's first line ("Durable project memories shared across sessions, served by the memory daemon."); the sentences on whom a note is kept for do not repeat it. The description tells the model to use the tool without `forProject` for "this user's own preference", which is the kind of statement that a person expects to hold wherever she works. The guidance text of the daemon has the same words ("is kept for this user alone, no other user's search finds it", `crates/daemon/assets/guidance_primary.txt` line 18), the block's line has `(for this user alone)` (`PRINCIPAL_MARK` in `crates/daemon/src/canonical_memory.rs`), and the README has "kept for you alone" (Configuration). One surface has the words already: the list's footer, `"yours": kept under the name "mirel", for the sessions of this project that name it.`

**The home directory, the second place where the words lead further than the product goes.** A person who wants a rule for all her work starts her harness in her home directory. Pi says there (section 4, means 6):

```
Eidnara has no project for this session, since its project root is your home directory. To give it one, set "allow_home_project": true in <her user file>, then restart Pi. To end this notice, set it to false. Until then Pi skips its own turn checkpoint and memory extraction here, and the eidnara_search, eidnara_memory and eidnara_note tools refuse to run. When Eidnara compaction is on, its passes still reach the daemon.
```

She sets it, types `Ask me before you install a package zq07.` there, and a new session in her home directory is given it (block, list and search: 1 each). A session in a repository below her home directory is given none of it: 0 of 3 cells (section 5h). Neither the notice nor the README's two sentences on `allow_home_project` (Install, What a fresh install does) say that the home directory then is one more project, whose memory reaches the sessions that start in that directory and no project below it.

**Against the statement.** No case of a preference reaching another person. One place where a person is told whom a memory applies to in words that are wider than what the store does: of the three answers that O2.5 asks for (who made it, who can read it, whom it applies to), the third is answered "you" where the store's answer is "you, in this project".

**What I would change** (words alone, in five places):

1. `eidnara_memory`'s description and the schema's `forProject` (`packages/opencode-plugin/src/tools/eidnara-memory/constants.ts`, lines 49 and 113): "kept for this user alone, in this project".
2. The answer's note (`execute.ts` line 418): "Kept for mirel alone, in this project: no other person's session lists or finds it, and no session of another project does".
3. The guidance (`crates/daemon/assets/guidance_*.txt`): the same four words.
4. The home notice (`notifyHomeDirectorySession` in `packages/pi-plugin/src/index.ts`) and the README's bullet: "Its memory is then given to sessions that start in your home directory, and to no project below it."
5. The README's Configuration paragraph: "kept for you alone" once with "in that project".

Limits: the scripted model makes the call that the walk hands it, so what a real model tells the user behind this answer is not measured; Pi alone for the home directory (the README gives OpenCode another rule there, which I did not run); four runs with the same cells.
