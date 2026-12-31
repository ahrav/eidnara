OUTSIDE use: a person's mark_stale on a note of the agent's is gone with the agent's next revise, and get shows the note without the mark

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h395 (use, usability; statement O5.1), build of the default branch at `9d78a21f2e`, host x86_64, 31 December 2026.

**The sentence walked.** README lines 371 to 373, section "A rule file beside memory" (#2540): "After you change the file, `/eidnara-memory-mark list WORDS` finds memories that hold those words, and `/eidnara-memory-mark mark_stale <object_id>` takes one out of the block." The mark's own answer says of the memory: "it no longer holds. It leaves the block and the ranked search, and stays listed."

**What I saw.** The memory that the section's command finds is, in the ordinary case, a note that the agent wrote with `eidnara_memory` (README line 40: "also when you ask it to remember something"). The person marks it stale in one harness. The agent in the other harness then reads the note by its id and revises it. The `get` gives the note's text with `"labeled":true` and no word of the mark; the `revise` is applied and answers as any revise does; the new version is no longer stale in the list or in the search of either harness. Neither the person nor the agent is told that a mark of the person's was dropped. Two rounds of two, one in each direction.

Round 1 (the mark in OpenCode, the revise in Pi; cells F2, F8, G1 to G3 of `phase-f1.txt` and `phase-g1.txt`):

```
typed (OpenCode): /eidnara-memory-mark mark_stale mem_cef5d11604c323903382c1334a333699
## Eidnara Memory: Applied
mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. [...]
Disposition active -> stale, by mark_stale on mem_cef5d11604c323903382c1334a333699
To have it back, state the rule again. A rule stored again has a new id.
Receipt #16.

agent (Pi): eidnara_memory get {"objectIds":["mem_cef5d11604c323903382c1334a333699"]}
{"action":"get","knownAsOf":16,"memories":[{"objectId":"mem_cef5d11604c323903382c1334a333699","category":"PROJECT_RULES","content":"Run the linter before each commit.","labeled":true,"sensitivity":"normal","knownAsOf":16}],"missingObjectIds":[]}

agent (Pi): eidnara_memory revise {"objectId":"mem_cef5d11604c323903382c1334a333699","content":"Run the linter and the formatter before each commit."}
{"action":"revise","outcome":"applied","commitSeq":17,"knownAsOf":17,"objectId":"mem_e4b32f3cccf41e4ea64ea09409abcff4","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; [...]","objects":["mem_cef5d11604c323903382c1334a333699","mem_e4b32f3cccf41e4ea64ea09409abcff4"]}

typed (OpenCode): /eidnara-memory-mark list linter
1 of 6 memories of /data/tsw/tmp/h395.WZkjwy/p/harbor with "linter".
- mem_e4b32f3cccf41e4ea64ea09409abcff4
  not in block (written with the memory tool; a search finds it): Run the linter and the formatter before each commit.

agent (OpenCode): eidnara_search "linter"
[1] [memory] score=1.00 id=mem_e4b32f3cccf41e4ea64ea09409abcff4 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Run the linter and the formatter before each commit.
```

Before the revise the same search said `trust=[stale] (marked stale: it no longer holds)` of the note (cell F7), and the list said "stale, not in block" (cell F5).

Round 2 (the mark in Pi with its dialog, the revise by a named person's agent in OpenCode with `forProject: true`; cells H3 to H7 of `phase-h1.txt`): `mark_stale mem_e4b32f3cccf41e4ea64ea09409abcff4` answered "Applied", receipt #21; the agent's `get` gave the content with no mark; its search said `trust=[stale]`; its `revise` answered `"outcome":"applied"` with the new id `mem_dd860a4f1f68670b37ecff57d86fdbd9` and the note "Kept for the project and stored for search"; the list in Pi then showed that id as "not in block (written with the memory tool; a search finds it)", and the search `trust=[labeled]`.

`/eidnara-memory-mark show` of the first id (cell H1) says "is an earlier version of mem_e4b3...; this answer is for the newest" and nothing of the mark that the earlier version carried.

**The counts.** 2 marks of 2 were gone behind one revise each; 2 `get` answers of 2 on a stale note carried no word of the mark, where 3 search answers of 3 on the same notes did; the count of memories that `eidnara-host workspace show` prints stayed as it was through each round (7, then 9). Runs: one of each cell, the plugins' own tool bodies and command code against the fixture daemon; this host has no ranked search, so the searches are the plugins' own scan.

**Where it stands in the code.** `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts`: the `get` renders `objectId`, `category`, `content`, `labeled`, `sensitivity` and `knownAsOf`, and reads no disposition (the file names `stale` in three sentences of advice alone); the `revise` supersedes its target with a new object, which begins active. The search labels a stale row (`trust=[stale]`), so the mark is known to the plugin on that road.

**What I would change.** Say `"stale": true` (or the search's words, "marked stale: it no longer holds") in a `get` of such a note. For the `revise` and the `merge` of a target that the user marked stale, either carry the mark to the new version, or refuse as the tool refuses a rewrite of the user's own rule, with a sentence that tells the agent that the user marked it stale and that the user states it anew if it is to hold again. The mark's own answer names that way already: "To have it back, state the rule again."

**For the statement.** O5.1: the person's correction took effect once and showed in the other harness, and the agent's correction in the other harness took effect once. What was not met is that the first of them stands: an authorized correction by the person is undone by a later write of the agent's with no word to either, 2 rounds of 2.
