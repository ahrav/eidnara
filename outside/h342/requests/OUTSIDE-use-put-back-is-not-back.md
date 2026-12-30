OUTSIDE use: the README's way "to put a deleted workspace's memory back from your own records" stores 8 of 8 rules and gives the next session 0 bytes of them (1,158 before the delete)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h342 (use, usability), x86_64, build of the default branch at f5f554ed3 installed by the README's Install block, Pi 1.12.0, OpenCode 1.19.6, scripted model. A data root (r2, a whole copy of the root that the walk filled) whose project `alpha` holds 8 rules that a person stated in Pi and OpenCode sessions.

**The sentence.** README, "Deleting one project's memory" (line 1582 at f5f554ed3): "To put a deleted workspace's memory back from your own records, send each memory's text in a seeding `put` under a new `name`, with the `author` and the `own` that it had, and with its `directory`, and `existing_project` as `true`, where the memory stood in a project, as the seeding statement states them." It is the one sentence of the documents that tells an operator how a workspace's memory comes back behind a delete, and the one road by which the rules of a project could be brought to another path or machine without the neighbours (see `OUTSIDE-use-no-move-of-one-workspace.md`).

**The walk.**

1. Before: `workspace show --workspace any --directory <alpha>` printed `{"memories":8,"kept_for_one_person":0,"state":"open",...}`. A new Pi session and a new OpenCode session, one typed line each: the request held a `<project-memory>` block of 1,158 bytes with the 8 rules (SHA-256 cf1a1627188bbcde..., equal in both harnesses).
2. `workspace delete-memory --workspace any --directory <alpha> --operator ops-h342`: `pending` with `claim_artifacts` (exit 1), the same command again 5 s later `{"joined":[],"state":"done"}` (exit 0); `show` read `"memories":0`.
3. The operator's own records are the eight lines that the block and `/eidnara-memory-mark list` had shown (the list shows three a page: 8 memories were three pages). For each, as the seeding section's example writes it: `eidnara-host gateway --seed '{"workspace":"any","directory":"<alpha>","existing_project":true,"write":{"put":{"name":"back-<n>","memory":{"category":"PROJECT_RULES","summary":"User stated: We always ... zq1a<n>.","rationale":"","source_kind":"user","lineage":"eidnara_memory"}}}}'`. The first try answered `seeding rejected (seeding_marker_absent); nothing was written` and named the marker file; behind `touch <root>/eidnara/portable-seeding.marker` each of the eight printed an `object_id` and `"revision":1`, exit 0.
4. After: `show` printed `{"memories":8,"kept_for_one_person":0,"state":"open",...}`, the same line as in step 1. A new Pi session and a new OpenCode session, one typed line each: the request held no block, 0 bytes, in both.

So the count that the operator is told to read (`show`) says that all 8 are back, and the next session is given none of them. `/eidnara-memory-mark list` in a Pi session there says of each: "not in block (written with the memory tool; a search finds it)", and below: "To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on)." A search by the agent finds them ("kept for search; no line of its own in <project-memory>"). A ninth `put` with `"lineage":"memory_capture"` in place of `eidnara_memory` was stored as well and stood in no block either. I found no value of the statement's members that puts a rule into the block.

**Two more places where this road stops.** The seeding mode is, in the README's own words, "test support and is to be removed", and it "acts only where its marker file stands": the sentence at line 1582 sends the operator of an installed product to a mode of the contract release's pinned build, without the marker file's name. And `/eidnara-memory-mark list` "is not exhaustive" (README, "Erasing one memory"), so the operator's own records have no complete source in the product: no command prints a workspace's memories with their text, author and scope.

**Where it stands.** README line 1582; the table "Supported harnesses and platform" says of a memory written through the tool: "a later session is given such a memory by a search alone, never in the block", which holds for a seeded one too and is not said where the put-back is described.

**What I would change.** Say at line 1582 what comes back: "A memory that is put back this way is found by a search and read by its key; it stands in no session's `<project-memory>` block. A rule that is to stand in the block again is stated again in a session." And name the marker file there, or, better, give the put-back a road of its own once the export lands: an import that writes a rule as the capture wrote it.

**Limits.** One host, one run, one project of 8 rules, none kept for one principal (`own` and `author` were not exercised). The same walk to a clone of the project at another path (two rules) gave the same result: `show` 2, block 0 bytes. Records: `~/research/outside/walk.log` (acts 4.5 and 5.6), the block files in `outside/h342/out/blocks.tar.xz` on the branch `eid-outside/eid-1/outside-h342-usability`.

**Replay.** Walked once more on a fresh data root with 4 rules (`replay.log` beside `walk.log`, part R6): behind the delete and four seeding `put`s `show` read `"memories":4` and the next session's block was 0 bytes.

**At the head of ticket #2270's branch** (96044ef09; `replay-2270.log`, part R6) the same: `show` `"memories":2` behind two seeding `put`s, block 0 bytes.
