OUTSIDE use: the memory tool's applied answer names ids and no text, so a revise that hit the wrong memory reads as done

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h337 (use, ergonomics), bet "the correction that missed" (O5.1). Build: `origin/main` at d16cd9156, installed by the README's Install block on an x86_64 host, OpenCode 1.19.6, a scripted agent that reads each tool's answer out word for word; records on the branch `eid-outside/eid-1/outside-h337-ergonomics` under `outside/h337/`.

**What I saw.** The agent wrote two memories in the morning (Pi): `The cache layer uses Redis 7 with a 15 minute default TTL.` and `The cache layer for sessions uses Memcached with a 30 minute TTL.` In the afternoon, in OpenCode, the person asks: `Please change the cache TTL memory to 20 minutes.` and means the Redis one. The agent searches for "cache TTL"; the search lists the Memcached memory first and the Redis one second (`Two memories fit … mem_b284…: The cache layer for sessions uses Memcached with a 30 minute TTL. | mem_4485…: The cache layer uses Redis 7 with a 15 minute default TTL.` in telling a, where the agent asks which one is meant).

An agent that takes the first result that fits (telling b, correction C09) revised the Memcached memory with the Redis text, and the person read this, the tool's whole answer:

```
{"action":"revise","outcome":"applied","commitSeq":197,"knownAsOf":197,"objectId":"mem_7cf9cca72f10bdcc1d48887c22864599","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_7cf9cca72f10bdcc1d48887c22864599","mem_ea5995d5e063bda7e13263077d2305b1"]}
```

It says applied, and two ids. It holds no word of the memory that went (`The cache layer for sessions uses Memcached with a 30 minute TTL.`) and none of the text that now stands. In the store: `ended: mem_ea59… "The cache layer for sessions uses Memcached with a 30 minute TTL." by mem_7cf9… "The cache layer uses Redis 7 with a 20 minute default TTL."`. The project's one memory about the session cache was gone; the person learned it three corrections later, when `/eidnara-memory-mark list cache layer` showed one Redis row and no Memcached row (C12 of `out/run-b.json`: "the person finds no row that shows what they remember").

The same shape holds for the other applied answers of the walk: `archive` answers `{"action":"archive","outcome":"applied",…,"objects":["mem_1fb8…"]}` and `merge` answers `{"action":"merge","outcome":"applied",…,"objects":[three ids]}`, each without a word of the texts.

**Where it stands.** `renderCommit` in `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts:422` (called for `archive` at `:894`, for `revise` at `:947`, for `merge` at `:1039`); the rows that were replaced are in hand there (`predecessors`, `row`), read for the visibility check.

**What I would change.** The smallest thing the product could say: the applied answer of `revise`, `archive` and `merge` carries the text of each memory that went, as the list would show it, for example `"replaced":[{"objectId":"mem_ea59…","text":"The cache layer for sessions uses Memcached with a 30 minute TTL."}]`. An agent that reads it sees that it changed a memory on another matter, and a person who is read the answer sees it too. It costs one line of at most 90 characters a target.

**Limits.** Which search result the agent takes is the scripted agent's rule (the first that fits; in telling a it asks, and the right memory changed). The order of the two search results is the product's, and so is the answer's text. One pair of memories, one telling for the miss and one for the control.
