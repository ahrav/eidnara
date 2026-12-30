OUTSIDE use: whose a memory is stands in a write's answer and in the person's own list alone; the agent's search calls a person's own note "kept for search", a `get` says nothing of it, and a `revise` that asks `forProject` is applied without it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h383 (use, usability; statement O5.1). Build of the default branch at `33bded449b`, host x86_64, 30 December 2026, 23:15 and 23:36 UTC. The fixture daemon on a data root of the seat's own; each call is the plugins' own `eidnara_memory` or `eidnara_search` tool body over the plugins' kernel client, one process a call (rig `outside/h383/rig/tool.ts`, records `outside/h383/records/phase-b1.txt`, `phase-f.txt` and `phase-l.txt` on the branch `eid-outside/eid-1/outside-h383-usability`).

**What the documents say.** README lines 180 to 181: "What it writes there is kept for search or, in a session that names you, for you alone, and its answer says which." Lines 1762 to 1764: "What the agent creates ... is kept for you alone, unless its call says that it is for the project; one that it revises or merges stays with whom it was kept for; the tool's answer says which." So the README's two kinds are "kept for search" (the project's) and "for you alone". The answer of a `create`, a `revise` and a `merge` does say which (cells A1, A2, B4, B5, F1: "Kept for alice alone: ..." or "Kept for the project and stored for search: ...").

**What a run shows.** A correction in the other harness begins with a read, and the reads do not say which. Alice (`principal` alice) had her agent write one note for herself and one for the project in Pi; in OpenCode her agent looks for them:

```
## L2-alice-search-other-harness   harness=opencode principal=alice query=bandicoot report
Found 2 results for "bandicoot report":

[1] [memory] score=1.00 id=mem_1d73732379de84fcb67a6adb249278a4 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The bandicoot report goes to the whole team on Fridays

[2] [memory] score=1.00 id=mem_e1efcb02f833ea7246c8f1a5eb479a00 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Alice wants the bandicoot report on Fridays

## L3-alice-get-both-other-harness   action=get
{"action":"get","knownAsOf":39,"memories":[{"objectId":"mem_1d73732379de84fcb67a6adb249278a4","category":"PROJECT_RULES","content":"The bandicoot report goes to the whole team on Fridays","labeled":true,"sensitivity":"normal","knownAsOf":39},{"objectId":"mem_e1efcb02f833ea7246c8f1a5eb479a00","category":"PROJECT_RULES","content":"Alice wants the bandicoot report on Fridays","labeled":true,"sensitivity":"normal","knownAsOf":39}],"missingObjectIds":[]}
```

Result [1] is the project's and result [2] is Alice's alone (her list says `the project's` and `yours` of the same two ids). Both lines of the search carry the same words, "kept for search", which are the README's words for the first kind; the `get` has no member for it. Count: 2 reads (a search and a `get`) of 2 memories of the two kinds, 0 of 4 lines say whose the memory is; the same in cells B1, B3 and H4. An agent that is asked "is that shared with the team?" has the answer nowhere, and one that tells the person what the search says tells her that her own note is "kept for search".

The first place where the agent learns it is a refusal or the answer to a write that it has already made:

```
## L4-alice-merge-own-with-projects   action=merge objectIds=[own, the project's]
MemoryInputError: merge targets are kept for different readers (for alice alone, and for the project); one survivor cannot stand for both. Merge the memories of one kind.

## L5-alice-revise-own-asks-forProject   action=revise args={"objectId":"mem_e1ef...","content":"Alice wants the bandicoot report on Fridays","category":"PROJECT_RULES","reason":"share this with the project","forProject":true}
{"action":"revise","outcome":"applied","commitSeq":40,...,"objectId":"mem_2c728134cbe4eb60b1ddb6da781ac3de","served":"search_only","note":"Kept for alice alone: no other person's session lists or finds it, ..."}

## L6-alice-revise-projects-asks-forProject-false   action=revise args={..."reason":"keep this for alice alone","forProject":false}
{"action":"revise","outcome":"applied","commitSeq":41,...,"note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. ..."}
```

A `revise` that carries `forProject` is applied, 2 of 2 (also cell F4), and the argument is left out of account without a word: the note says for whom the successor is kept, and not that the call asked for the other. The person who said "share that with the team" gets a rewritten note of her own and an agent that has to read the note of the answer closely to see that nothing was shared. The way that does share it is two further calls (a `create` with `forProject: true`, then an `archive` of her own), which leaves the text stored twice.

**Where it stands.** `packages/opencode-plugin/src/tools/eidnara-search/constants.ts` line 13 (`LABELED_ROW_NOTE`) and `render.ts` line 57, which takes it for every labeled row; `memoryResultFromRow` in `kernel-memory-search.ts` carries nothing of the row's `scope_id`. `memoryView` in `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts` lines 81 to 104 has no member for it. The revise reads `args.forProject` nowhere: the successor's `principal_only` goes by its predecessor (line 1051, `predecessors.every(isOwnRow)`). `keptFor(row)` in `shared/named-person.ts` already tells the two kinds from a row.

**What I would change.** (a) In a session whose route names a person, the search's line for a row kept for that person reads "(kept for this user alone; no line of its own in <project-memory>)", and a `get` carries `"keptFor":"this user"` or `"keptFor":"the project"`: about ten lines over `keptFor`, and no new read. (b) A `revise` or a `merge` whose call carries a `forProject` that differs from whom the targets are kept for says so in its note: "forProject does not move a memory: this one stays kept for alice alone. To share it, create it with forProject set to true and archive this one." (c) README line 180: "its answer to a write says which; a search and a get do not".

**Limits.** No ranked search is set up on the fixture daemon, so each search read the stored rows; under a ranked search a person's own note is not returned at all (README lines 41 and 1796), and the `get` is then the only read. The calls were made by a driver in the model's place; whether a given model reads the note of the answer closely was not measured.
