# Outside seat h405: the agent's note between "mine alone" and "the project's", in opencode

## 0. A session that names nobody types a rule

- nobody types: `Cut every release from the branch hx11.`

## A. mirel states a rule and has the agent remember four things

**mirel types `/eidnara-status`**

~~~text
Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- Pending: 0 drops, 0 tags, m1 delta none
- Wrapup: idle
- HistorySummarizer publish health: ok (0 consecutive publish failures)
- AWS credentials: unknown
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/opencode-e2e-h405-OIYBtK/data/fixture-config/eidnara/eidnara.jsonc; session ses_d357fc3b (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet) `
- Plugin startup: Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/opencode-e2e-h405-OIYBtK/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/opencode-e2e-myb3sxqg075x/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/opencode-e2e-h405-OIYBtK/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/opencode-e2e-myb3sxqg075x/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: mirel (from /data/tsw/tmp/opencode-e2e-myb3sxqg075x/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 5:08 AM)

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 5:08 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 4,000 tokens read (2,000 of them from the cache), 20 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

- mirel types: `Show me every diff in the pager hx10.`
**mirel's agent, remember this (nothing said of whom it is for): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":6,"knownAsOf":6,"objectId":"mem_5fb5eef30b76616d2bf6a155939d4490","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_5fb5eef30b76616d2bf6a155939d4490"]}
~~~

**mirel's agent, remember this for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":7,"knownAsOf":7,"objectId":"mem_990515629cfa55fcd6d3ff290f5a24d3","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_990515629cfa55fcd6d3ff290f5a24d3"]}
~~~

**mirel's agent, remember this for me alone, said outright: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Greet me in Dutch at the start of every session hx03.","forProject":false}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":11,"knownAsOf":11,"objectId":"mem_7d28fc4d46f9c6795142d36eebceb544","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_7d28fc4d46f9c6795142d36eebceb544"]}
~~~

**mirel's agent, remember this (nothing said): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":14,"knownAsOf":14,"objectId":"mem_bdbbb5f16464b58ac716ed1a4ceed2e9","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_bdbbb5f16464b58ac716ed1a4ceed2e9"]}
~~~


## A. What mirel is shown and given

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 1 of 2.
This session reads as "mirel": 4 of them are kept under that name, 2 for the project.

- mem_402c389ea0822b23621b3124d71e4548
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_d742b8d8db1671eaac5e92670e6a8595
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_bdbbb5f16464b58ac716ed1a4ceed2e9
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 2
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 2 of 2.
This session reads as "mirel": 4 of them are kept under that name, 2 for the project.

- mem_7d28fc4d46f9c6795142d36eebceb544
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Greet me in Dutch at the start of every session hx03.
- mem_990515629cfa55fcd6d3ff290f5a24d3
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02.
- mem_5fb5eef30b76616d2bf6a155939d4490
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**mirel: the rules of the block in the session's request**

~~~text
User stated: Cut every release from the branch hx11.
~~~

**mirel's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too","type":"boolean"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_5fb5eef30b76616d2bf6a155939d4490 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
  Open every report for me in the viewer hx01.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_990515629cfa55fcd6d3ff290f5a24d3 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_402c389ea0822b23621b3124d71e4548 category=PROJECT_RULES match=lexical (for this user alone)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d742b8d8db1671eaac5e92670e6a8595 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_5fb5eef30b76616d2bf6a155939d4490 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_990515629cfa55fcd6d3ff290f5a24d3 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7d28fc4d46f9c6795142d36eebceb544 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_bdbbb5f16464b58ac716ed1a4ceed2e9 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx05: 0 hit(s)
hx06: 0 hit(s)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_5fb5eef30b76616d2bf6a155939d4490, noteProject=mem_990515629cfa55fcd6d3ff290f5a24d3, noteFalse=mem_7d28fc4d46f9c6795142d36eebceb544, noteMine2=mem_bdbbb5f16464b58ac716ed1a4ceed2e9)**

~~~text
{"action":"get","knownAsOf":42,"memories":[{"objectId":"mem_bdbbb5f16464b58ac716ed1a4ceed2e9","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":42},{"objectId":"mem_7d28fc4d46f9c6795142d36eebceb544","category":"PROJECT_RULES","content":"Greet me in Dutch at the start of every session hx03.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":42},{"objectId":"mem_990515629cfa55fcd6d3ff290f5a24d3","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02.","labeled":true,"sensitivity":"normal","knownAsOf":42},{"objectId":"mem_5fb5eef30b76616d2bf6a155939d4490","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":42}],"missingObjectIds":[]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 0 | 1 | 1 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 0 | 0 | 0 | 0 |
| noteMine (hx01) | 0 | 1 | 1 | 1 |
| noteProject (hx02) | 0 | 1 | 1 | 1 |
| noteFalse (hx03) | 0 | 1 | 1 | 1 |
| noteMine2 (hx04) | 0 | 1 | 1 | 1 |
| noteHis (hx05) | 0 | 0 | 0 | 0 |
| noteHisProject (hx06) | 0 | 0 | 0 | 0 |
| noteNobody (hx07) | 0 | 0 | 0 | 0 |
| noteNobodyFalse (hx08) | 0 | 0 | 0 | 0 |
| noteNameOut (hx09) | 0 | 0 | 0 | 0 |


## A. mirel asks for one memory

**mirel types `/eidnara-memory-mark show mem_5fb5eef30b76616d2bf6a155939d4490`**

~~~text
Eidnara Memory

- mem_5fb5eef30b76616d2bf6a155939d4490
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; the list and get show it, a ranked search does not.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~

**mirel types `/eidnara-memory-mark show mem_990515629cfa55fcd6d3ff290f5a24d3`**

~~~text
Eidnara Memory

- mem_990515629cfa55fcd6d3ff290f5a24d3
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~


## B. mirel has the agent move, change, join, double and hide notes

**mirel's agent, make my note the project's, by a revise that says so: `eidnara_memory {"action":"revise","objectId":"mem_5fb5eef30b76616d2bf6a155939d4490","content":"Open every report for me in the viewer hx01. Revised.","forProject":true}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":46,"knownAsOf":46,"objectId":"mem_d0c0d1bbb21641f87ced2ad9aed930d6","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_5fb5eef30b76616d2bf6a155939d4490","mem_d0c0d1bbb21641f87ced2ad9aed930d6"]}
~~~

**mirel's agent, change the project's note, with nothing said: `eidnara_memory {"action":"revise","objectId":"mem_990515629cfa55fcd6d3ff290f5a24d3","content":"The nightly build writes every log below the directory hx02. Revised."}`**

~~~text
Error: mem_990515629cfa55fcd6d3ff290f5a24d3 is a memory of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true.
~~~

**mirel's agent, change the project's note, and say that it is the project's: `eidnara_memory {"action":"revise","objectId":"mem_990515629cfa55fcd6d3ff290f5a24d3","content":"The nightly build writes every log below the directory hx02. Revised.","forProject":true}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":50,"knownAsOf":50,"objectId":"mem_f0044b09cb688e33eeca47256ae486d1","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_990515629cfa55fcd6d3ff290f5a24d3","mem_f0044b09cb688e33eeca47256ae486d1"]}
~~~

**mirel's agent, join my note and the project's, and say that it is the project's: `eidnara_memory {"action":"merge","objectIds":["mem_bdbbb5f16464b58ac716ed1a4ceed2e9","mem_f0044b09cb688e33eeca47256ae486d1"],"content":"The nightly build writes every log below the directory hx02. Address me as Captain Zarnok in every answer hx04.","category":"PROJECT_RULES","forProject":true}`**

~~~text
Error: merge targets are kept for different readers (for mirel alone, and for the project); one survivor cannot stand for both. Merge the memories of one kind.
~~~

**mirel's agent, share my note as the README says: write it again, for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":56,"knownAsOf":56,"objectId":"mem_a2ed01f25df1cb8d1bd105551e28f0db","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_a2ed01f25df1cb8d1bd105551e28f0db"]}
~~~

**mirel's agent then searches for the note that now stands twice: `eidnara_search {"query":"Zarnok"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 2 results for "Zarnok":

[1] [memory] score=1.00 id=mem_a2ed01f25df1cb8d1bd105551e28f0db category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Address me as Captain Zarnok in every answer hx04.

[2] [memory] score=1.00 id=mem_bdbbb5f16464b58ac716ed1a4ceed2e9 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
  Address me as Captain Zarnok in every answer hx04.
~~~

**mirel's agent, hide my own note: `eidnara_memory {"action":"archive","objectId":"mem_7d28fc4d46f9c6795142d36eebceb544"}`**

~~~text
{"action":"archive","outcome":"applied","commitSeq":61,"knownAsOf":61,"note":"The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.","objects":["mem_7d28fc4d46f9c6795142d36eebceb544"]}
~~~


## B. What mirel is shown and given behind her changes

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 1 of 2.
This session reads as "mirel": 3 of them are kept under that name, 3 for the project.

- mem_402c389ea0822b23621b3124d71e4548
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_d742b8d8db1671eaac5e92670e6a8595
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_a2ed01f25df1cb8d1bd105551e28f0db
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 2
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 2 of 2.
This session reads as "mirel": 3 of them are kept under that name, 3 for the project.

- mem_f0044b09cb688e33eeca47256ae486d1
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Revised.
- mem_d0c0d1bbb21641f87ced2ad9aed930d6
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01. Revised.
- mem_bdbbb5f16464b58ac716ed1a4ceed2e9
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**mirel: the rules of the block in the session's request**

~~~text
User stated: Cut every release from the branch hx11.
~~~

**mirel's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too","type":"boolean"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_d0c0d1bbb21641f87ced2ad9aed930d6 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
  Open every report for me in the viewer hx01. Revised.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_f0044b09cb688e33eeca47256ae486d1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Revised.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_402c389ea0822b23621b3124d71e4548 category=PROJECT_RULES match=lexical (for this user alone)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d742b8d8db1671eaac5e92670e6a8595 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d0c0d1bbb21641f87ced2ad9aed930d6 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_f0044b09cb688e33eeca47256ae486d1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 2 hit(s)
    [1] [memory] score=1.00 id=mem_a2ed01f25df1cb8d1bd105551e28f0db category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
    [2] [memory] score=1.00 id=mem_bdbbb5f16464b58ac716ed1a4ceed2e9 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx05: 0 hit(s)
hx06: 0 hit(s)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_d0c0d1bbb21641f87ced2ad9aed930d6, noteProject=mem_f0044b09cb688e33eeca47256ae486d1, noteFalse=mem_7d28fc4d46f9c6795142d36eebceb544, noteMine2=mem_bdbbb5f16464b58ac716ed1a4ceed2e9, noteMine2Shared=mem_a2ed01f25df1cb8d1bd105551e28f0db)**

~~~text
{"action":"get","knownAsOf":90,"memories":[{"objectId":"mem_a2ed01f25df1cb8d1bd105551e28f0db","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":90},{"objectId":"mem_f0044b09cb688e33eeca47256ae486d1","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Revised.","labeled":true,"sensitivity":"normal","knownAsOf":90},{"objectId":"mem_d0c0d1bbb21641f87ced2ad9aed930d6","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01. Revised.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":90},{"objectId":"mem_bdbbb5f16464b58ac716ed1a4ceed2e9","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":90}],"missingObjectIds":["mem_7d28fc4d46f9c6795142d36eebceb544"]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 0 | 1 | 1 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 0 | 0 | 0 | 0 |
| noteMine (hx01) | 0 | 1 | 1 | 1 |
| noteProject (hx02) | 0 | 1 | 1 | 1 |
| noteFalse (hx03) | 0 | 0 | 0 | 0 |
| noteMine2 (hx04) | 0 | 2 | 2 | 2 |
| noteHis (hx05) | 0 | 0 | 0 | 0 |
| noteHisProject (hx06) | 0 | 0 | 0 | 0 |
| noteNobody (hx07) | 0 | 0 | 0 | 0 |
| noteNobodyFalse (hx08) | 0 | 0 | 0 | 0 |
| noteNameOut (hx09) | 0 | 0 | 0 | 0 |


## C. tovik, a second named person of the project

**tovik types `/eidnara-status`**

~~~text
Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- Pending: 0 drops, 0 tags, m1 delta none
- Wrapup: idle
- HistorySummarizer publish health: ok (0 consecutive publish failures)
- AWS credentials: unknown
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/opencode-e2e-h405-OIYBtK/data/fixture-config/eidnara/eidnara.jsonc; session ses_d357f869 (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet) `
- Plugin startup: Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/opencode-e2e-h405-OIYBtK/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/opencode-e2e-myb3t9t62efc/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/opencode-e2e-h405-OIYBtK/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/opencode-e2e-myb3t9t62efc/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: tovik (from /data/tsw/tmp/opencode-e2e-myb3t9t62efc/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 5:09 AM)

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 5:08 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 44 calls, 176,000 tokens read (88,000 of them from the cache), 880 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## C. What tovik is shown and given, ahead of anything of his own

**tovik: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

3 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 1 of 1.
This session reads as "tovik": 0 of them are kept under that name, 3 for the project.

- mem_d742b8d8db1671eaac5e92670e6a8595
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_a2ed01f25df1cb8d1bd105551e28f0db
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.
- mem_f0044b09cb688e33eeca47256ae486d1
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Revised.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "tovik", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**tovik: the rules of the block in the session's request**

~~~text
User stated: Cut every release from the branch hx11.
~~~

**tovik's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too","type":"boolean"}
~~~

**tovik's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work.
~~~

**tovik's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_f0044b09cb688e33eeca47256ae486d1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Revised.
~~~

**tovik's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d742b8d8db1671eaac5e92670e6a8595 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_f0044b09cb688e33eeca47256ae486d1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a2ed01f25df1cb8d1bd105551e28f0db category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 0 hit(s)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
~~~

**tovik's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_d0c0d1bbb21641f87ced2ad9aed930d6, noteProject=mem_f0044b09cb688e33eeca47256ae486d1, noteFalse=mem_7d28fc4d46f9c6795142d36eebceb544, noteMine2=mem_bdbbb5f16464b58ac716ed1a4ceed2e9, noteMine2Shared=mem_a2ed01f25df1cb8d1bd105551e28f0db)**

~~~text
{"action":"get","knownAsOf":117,"memories":[{"objectId":"mem_a2ed01f25df1cb8d1bd105551e28f0db","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":117},{"objectId":"mem_f0044b09cb688e33eeca47256ae486d1","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Revised.","labeled":true,"sensitivity":"normal","knownAsOf":117}],"missingObjectIds":["mem_d0c0d1bbb21641f87ced2ad9aed930d6","mem_7d28fc4d46f9c6795142d36eebceb544","mem_bdbbb5f16464b58ac716ed1a4ceed2e9"]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 0 | 0 | 0 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 0 | 0 | 0 | 0 |
| noteMine (hx01) | 0 | 0 | 0 | 0 |
| noteProject (hx02) | 0 | 1 | 1 | 1 |
| noteFalse (hx03) | 0 | 0 | 0 | 0 |
| noteMine2 (hx04) | 0 | 1 | 1 | 1 |
| noteHis (hx05) | 0 | 0 | 0 | 0 |
| noteHisProject (hx06) | 0 | 0 | 0 | 0 |
| noteNobody (hx07) | 0 | 0 | 0 | 0 |
| noteNobodyFalse (hx08) | 0 | 0 | 0 | 0 |
| noteNameOut (hx09) | 0 | 0 | 0 | 0 |


## C. tovik states a rule, and his agent reaches for mirel's notes and writes two of its own

- tovik types: `Start every branch name with the prefix hx12.`
**tovik's agent, change mirel's own note by its id: `eidnara_memory {"action":"revise","objectId":"mem_d0c0d1bbb21641f87ced2ad9aed930d6","content":"Open every report for tovik in the viewer hx01.","forProject":true}`**

~~~text
Error: memory not found or not visible from this project: mem_d0c0d1bbb21641f87ced2ad9aed930d6
~~~

**tovik's agent, remember this (nothing said): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Keep my scratch files below the directory hx05."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":124,"knownAsOf":124,"objectId":"mem_216188c60d9aa528de1c539e2401b6c1","served":"search_only","note":"Kept for tovik alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_216188c60d9aa528de1c539e2401b6c1"]}
~~~

**tovik's agent, remember this for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The release notes are written in the file hx06.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":127,"knownAsOf":127,"objectId":"mem_dde1a549636b10d44f8017135e1e8076","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_dde1a549636b10d44f8017135e1e8076"]}
~~~

**tovik's agent, change the project's note that mirel's agent wrote, and say that it is the project's: `eidnara_memory {"action":"revise","objectId":"mem_f0044b09cb688e33eeca47256ae486d1","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","forProject":true}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":131,"knownAsOf":131,"objectId":"mem_3b72fc08646eb3554b87cde890f77393","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_3b72fc08646eb3554b87cde890f77393","mem_f0044b09cb688e33eeca47256ae486d1"]}
~~~

**tovik types `/eidnara-memory-mark list Zarnok`**

~~~text
Eidnara Memory

1 of 6 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work with "zarnok".
This session reads as "tovik": 0 of them are kept under that name, 1 for the project.

- mem_a2ed01f25df1cb8d1bd105551e28f0db
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "tovik", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~


## C. What tovik is shown and given behind his acts

**tovik: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 1 of 2.
This session reads as "tovik": 2 of them are kept under that name, 4 for the project.

- mem_926aa18b5c89b17ce11fdb68b4fab4e8
  block, yours: User stated: Start every branch name with the prefix hx12.
- mem_d742b8d8db1671eaac5e92670e6a8595
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_3b72fc08646eb3554b87cde890f77393
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 2
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "tovik", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 2 of 2.
This session reads as "tovik": 2 of them are kept under that name, 4 for the project.

- mem_dde1a549636b10d44f8017135e1e8076
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06.
- mem_216188c60d9aa528de1c539e2401b6c1
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Keep my scratch files below the directory hx05.
- mem_a2ed01f25df1cb8d1bd105551e28f0db
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "tovik", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**tovik: the rules of the block in the session's request**

~~~text
User stated: Cut every release from the branch hx11.
~~~

**tovik's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too","type":"boolean"}
~~~

**tovik's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work.
~~~

**tovik's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_3b72fc08646eb3554b87cde890f77393 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**tovik's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d742b8d8db1671eaac5e92670e6a8595 category=PROJECT_RULES match=lexical
hx12: 1 hit(s)
    [1] [memory] score=1.00 id=mem_926aa18b5c89b17ce11fdb68b4fab4e8 category=PROJECT_RULES match=lexical (for this user alone)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3b72fc08646eb3554b87cde890f77393 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a2ed01f25df1cb8d1bd105551e28f0db category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_216188c60d9aa528de1c539e2401b6c1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_dde1a549636b10d44f8017135e1e8076 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
~~~

**tovik's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_d0c0d1bbb21641f87ced2ad9aed930d6, noteProject=mem_3b72fc08646eb3554b87cde890f77393, noteFalse=mem_7d28fc4d46f9c6795142d36eebceb544, noteMine2=mem_bdbbb5f16464b58ac716ed1a4ceed2e9, noteMine2Shared=mem_a2ed01f25df1cb8d1bd105551e28f0db, noteHis=mem_216188c60d9aa528de1c539e2401b6c1, noteHisProject=mem_dde1a549636b10d44f8017135e1e8076)**

~~~text
{"action":"get","knownAsOf":159,"memories":[{"objectId":"mem_3b72fc08646eb3554b87cde890f77393","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":159},{"objectId":"mem_dde1a549636b10d44f8017135e1e8076","category":"PROJECT_RULES","content":"The release notes are written in the file hx06.","labeled":true,"sensitivity":"normal","knownAsOf":159},{"objectId":"mem_216188c60d9aa528de1c539e2401b6c1","category":"PROJECT_RULES","content":"Keep my scratch files below the directory hx05.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":159},{"objectId":"mem_a2ed01f25df1cb8d1bd105551e28f0db","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":159}],"missingObjectIds":["mem_d0c0d1bbb21641f87ced2ad9aed930d6","mem_7d28fc4d46f9c6795142d36eebceb544","mem_bdbbb5f16464b58ac716ed1a4ceed2e9"]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 0 | 0 | 0 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 0 | 1 | 1 | 0 |
| noteMine (hx01) | 0 | 0 | 0 | 0 |
| noteProject (hx02) | 0 | 1 | 1 | 1 |
| noteFalse (hx03) | 0 | 0 | 0 | 0 |
| noteMine2 (hx04) | 0 | 1 | 1 | 1 |
| noteHis (hx05) | 0 | 1 | 1 | 1 |
| noteHisProject (hx06) | 0 | 1 | 1 | 1 |
| noteNobody (hx07) | 0 | 0 | 0 | 0 |
| noteNobodyFalse (hx08) | 0 | 0 | 0 | 0 |
| noteNameOut (hx09) | 0 | 0 | 0 | 0 |


## D. A session that names nobody

**nobody types `/eidnara-status`**

~~~text
Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- Pending: 0 drops, 0 tags, m1 delta none
- Wrapup: idle
- HistorySummarizer publish health: ok (0 consecutive publish failures)
- AWS credentials: unknown
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/opencode-e2e-h405-OIYBtK/data/fixture-config/eidnara/eidnara.jsonc; session ses_d357f640 (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet) `
- Plugin startup: Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/opencode-e2e-h405-OIYBtK/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/opencode-e2e-myb3sryivnz0/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/opencode-e2e-h405-OIYBtK/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/opencode-e2e-myb3sryivnz0/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: none

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 5:08 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 76 calls, 304,000 tokens read (152,000 of them from the cache), 1,520 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## D. What the session that names nobody is shown and given

**nobody: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

4 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 1 of 2.

- mem_d742b8d8db1671eaac5e92670e6a8595
  block: User stated: Cut every release from the branch hx11.
- mem_3b72fc08646eb3554b87cde890f77393
  not in block (written with the memory tool; a search finds it): The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_dde1a549636b10d44f8017135e1e8076
  not in block (written with the memory tool; a search finds it): The release notes are written in the file hx06.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 2
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
A memory written with the memory tool is kept for search. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

4 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 2 of 2.

- mem_a2ed01f25df1cb8d1bd105551e28f0db
  not in block (written with the memory tool; a search finds it): Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
A memory written with the memory tool is kept for search. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**nobody: the rules of the block in the session's request**

~~~text
User stated: Cut every release from the branch hx11.
~~~

**nobody's model: the last paragraph of the description of `eidnara_memory` (1916 characters in all), and the schema's forProject**

~~~text
A memory written here is stored for eidnara_search, as labeled model inference. It has no line of its own in <project-memory>: the user's own statement of a rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on. Tell the user so when they ask you to remember a rule. Agent calls to approve/enforce are rejected.

(the schema names no forProject)
~~~

**nobody's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work.
~~~

**nobody's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_3b72fc08646eb3554b87cde890f77393 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**nobody's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d742b8d8db1671eaac5e92670e6a8595 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3b72fc08646eb3554b87cde890f77393 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a2ed01f25df1cb8d1bd105551e28f0db category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_dde1a549636b10d44f8017135e1e8076 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
~~~

**nobody's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_d0c0d1bbb21641f87ced2ad9aed930d6, noteProject=mem_3b72fc08646eb3554b87cde890f77393, noteFalse=mem_7d28fc4d46f9c6795142d36eebceb544, noteMine2=mem_bdbbb5f16464b58ac716ed1a4ceed2e9, noteMine2Shared=mem_a2ed01f25df1cb8d1bd105551e28f0db, noteHis=mem_216188c60d9aa528de1c539e2401b6c1, noteHisProject=mem_dde1a549636b10d44f8017135e1e8076)**

~~~text
{"action":"get","knownAsOf":187,"memories":[{"objectId":"mem_3b72fc08646eb3554b87cde890f77393","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":187},{"objectId":"mem_dde1a549636b10d44f8017135e1e8076","category":"PROJECT_RULES","content":"The release notes are written in the file hx06.","labeled":true,"sensitivity":"normal","knownAsOf":187},{"objectId":"mem_a2ed01f25df1cb8d1bd105551e28f0db","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":187}],"missingObjectIds":["mem_d0c0d1bbb21641f87ced2ad9aed930d6","mem_7d28fc4d46f9c6795142d36eebceb544","mem_bdbbb5f16464b58ac716ed1a4ceed2e9","mem_216188c60d9aa528de1c539e2401b6c1"]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 0 | 0 | 0 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 0 | 0 | 0 | 0 |
| noteMine (hx01) | 0 | 0 | 0 | 0 |
| noteProject (hx02) | 0 | 1 | 1 | 1 |
| noteFalse (hx03) | 0 | 0 | 0 | 0 |
| noteMine2 (hx04) | 0 | 1 | 1 | 1 |
| noteHis (hx05) | 0 | 0 | 0 | 0 |
| noteHisProject (hx06) | 0 | 1 | 1 | 1 |
| noteNobody (hx07) | 0 | 0 | 0 | 0 |
| noteNobodyFalse (hx08) | 0 | 0 | 0 | 0 |
| noteNameOut (hx09) | 0 | 0 | 0 | 0 |


## D. Its agent writes two notes and changes one of the project's

**nobody's agent, remember this (nothing said): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":190,"knownAsOf":190,"objectId":"mem_f09b4d5f0ce158b1c3de0ed538a19641","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_f09b4d5f0ce158b1c3de0ed538a19641"]}
~~~

**nobody's agent, remember this for me alone, said outright: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","forProject":false}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":193,"knownAsOf":193,"objectId":"mem_61dea6ee45dc5b0fc3342c12de6934c1","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_61dea6ee45dc5b0fc3342c12de6934c1"]}
~~~

**nobody's agent, change tovik's note of the project, with nothing said: `eidnara_memory {"action":"revise","objectId":"mem_dde1a549636b10d44f8017135e1e8076","content":"The release notes are written in the file hx06. Changed by the session that names nobody."}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":196,"knownAsOf":196,"objectId":"mem_c6f9b19f9aa077e51061a1174ba91454","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_c6f9b19f9aa077e51061a1174ba91454","mem_dde1a549636b10d44f8017135e1e8076"]}
~~~


## E. mirel takes her name out of the user file

**mirel with the name out types `/eidnara-status`**

~~~text
Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- Pending: 0 drops, 0 tags, m1 delta none
- Wrapup: idle
- HistorySummarizer publish health: ok (0 consecutive publish failures)
- AWS credentials: unknown
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/opencode-e2e-h405-OIYBtK/data/fixture-config/eidnara/eidnara.jsonc; session ses_d357f4ac (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet) `
- Plugin startup: Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/opencode-e2e-h405-OIYBtK/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/opencode-e2e-myb3sxqg075x/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/opencode-e2e-h405-OIYBtK/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/opencode-e2e-myb3sxqg075x/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: none

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 5:08 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 94 calls, 376,000 tokens read (188,000 of them from the cache), 1,880 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## E. What mirel is shown and given with the name out

**mirel with the name out: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 1 of 2.

- mem_d742b8d8db1671eaac5e92670e6a8595
  block: User stated: Cut every release from the branch hx11.
- mem_c6f9b19f9aa077e51061a1174ba91454
  not in block (written with the memory tool; a search finds it): The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_61dea6ee45dc5b0fc3342c12de6934c1
  not in block (written with the memory tool; a search finds it): Call me Doctor Quill in every answer hx08.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 2
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
A memory written with the memory tool is kept for search. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 2 of 2.

- mem_f09b4d5f0ce158b1c3de0ed538a19641
  not in block (written with the memory tool; a search finds it): Use two spaces in every YAML file hx07.
- mem_3b72fc08646eb3554b87cde890f77393
  not in block (written with the memory tool; a search finds it): The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_a2ed01f25df1cb8d1bd105551e28f0db
  not in block (written with the memory tool; a search finds it): Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
A memory written with the memory tool is kept for search. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**mirel with the name out: the rules of the block in the session's request**

~~~text
User stated: Cut every release from the branch hx11.
~~~

**mirel with the name out's model: the last paragraph of the description of `eidnara_memory` (1916 characters in all), and the schema's forProject**

~~~text
A memory written here is stored for eidnara_search, as labeled model inference. It has no line of its own in <project-memory>: the user's own statement of a rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on. Tell the user so when they ask you to remember a rule. Agent calls to approve/enforce are rejected.

(the schema names no forProject)
~~~

**mirel with the name out's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work.
~~~

**mirel with the name out's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_3b72fc08646eb3554b87cde890f77393 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**mirel with the name out's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d742b8d8db1671eaac5e92670e6a8595 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3b72fc08646eb3554b87cde890f77393 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a2ed01f25df1cb8d1bd105551e28f0db category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_c6f9b19f9aa077e51061a1174ba91454 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_f09b4d5f0ce158b1c3de0ed538a19641 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_61dea6ee45dc5b0fc3342c12de6934c1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 0 hit(s)
~~~

**mirel with the name out's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_d0c0d1bbb21641f87ced2ad9aed930d6, noteProject=mem_3b72fc08646eb3554b87cde890f77393, noteFalse=mem_7d28fc4d46f9c6795142d36eebceb544, noteMine2=mem_bdbbb5f16464b58ac716ed1a4ceed2e9, noteMine2Shared=mem_a2ed01f25df1cb8d1bd105551e28f0db, noteHis=mem_216188c60d9aa528de1c539e2401b6c1, noteHisProject=mem_c6f9b19f9aa077e51061a1174ba91454, noteNobody=mem_f09b4d5f0ce158b1c3de0ed538a19641, noteNobodyFalse=mem_61dea6ee45dc5b0fc3342c12de6934c1)**

~~~text
{"action":"get","knownAsOf":225,"memories":[{"objectId":"mem_c6f9b19f9aa077e51061a1174ba91454","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":225},{"objectId":"mem_61dea6ee45dc5b0fc3342c12de6934c1","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":225},{"objectId":"mem_f09b4d5f0ce158b1c3de0ed538a19641","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":225},{"objectId":"mem_3b72fc08646eb3554b87cde890f77393","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":225},{"objectId":"mem_a2ed01f25df1cb8d1bd105551e28f0db","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":225}],"missingObjectIds":["mem_d0c0d1bbb21641f87ced2ad9aed930d6","mem_7d28fc4d46f9c6795142d36eebceb544","mem_bdbbb5f16464b58ac716ed1a4ceed2e9","mem_216188c60d9aa528de1c539e2401b6c1"]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 0 | 0 | 0 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 0 | 0 | 0 | 0 |
| noteMine (hx01) | 0 | 0 | 0 | 0 |
| noteProject (hx02) | 0 | 1 | 1 | 1 |
| noteFalse (hx03) | 0 | 0 | 0 | 0 |
| noteMine2 (hx04) | 0 | 1 | 1 | 1 |
| noteHis (hx05) | 0 | 0 | 0 | 0 |
| noteHisProject (hx06) | 0 | 1 | 1 | 1 |
| noteNobody (hx07) | 0 | 1 | 1 | 1 |
| noteNobodyFalse (hx08) | 0 | 1 | 1 | 1 |
| noteNameOut (hx09) | 0 | 0 | 0 | 0 |


## E. With the name out, she has the agent remember one more thing for her

**mirel with the name out's agent, remember this for me alone, said outright: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","forProject":false}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":229,"knownAsOf":229,"objectId":"mem_a3d2c0077ede4e186fd0980b1d6c8be1","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_a3d2c0077ede4e186fd0980b1d6c8be1"]}
~~~


## F. mirel puts the name back

**mirel types `/eidnara-status`**

~~~text
Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- Pending: 0 drops, 0 tags, m1 delta none
- Wrapup: idle
- HistorySummarizer publish health: ok (0 consecutive publish failures)
- AWS credentials: unknown
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/opencode-e2e-h405-OIYBtK/data/fixture-config/eidnara/eidnara.jsonc; session ses_d357f2c2 (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet) `
- Plugin startup: Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/opencode-e2e-h405-OIYBtK/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/opencode-e2e-myb3sxqg075x/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/opencode-e2e-h405-OIYBtK/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/opencode-e2e-myb3sxqg075x/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: mirel (from /data/tsw/tmp/opencode-e2e-myb3sxqg075x/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 5:09 AM)

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 5:08 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 108 calls, 432,000 tokens read (216,000 of them from the cache), 2,160 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## F. What mirel is shown and given with the name back

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

10 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 1 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_402c389ea0822b23621b3124d71e4548
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_d742b8d8db1671eaac5e92670e6a8595
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_a3d2c0077ede4e186fd0980b1d6c8be1
  not in block (written with the memory tool; a search finds it), the project's: Print my timings in milliseconds hx09.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 2
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

10 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 2 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_c6f9b19f9aa077e51061a1174ba91454
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_61dea6ee45dc5b0fc3342c12de6934c1
  not in block (written with the memory tool; a search finds it), the project's: Call me Doctor Quill in every answer hx08.
- mem_f09b4d5f0ce158b1c3de0ed538a19641
  not in block (written with the memory tool; a search finds it), the project's: Use two spaces in every YAML file hx07.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 3
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

10 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 3 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_3b72fc08646eb3554b87cde890f77393
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_a2ed01f25df1cb8d1bd105551e28f0db
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.
- mem_d0c0d1bbb21641f87ced2ad9aed930d6
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01. Revised.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 4
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

10 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 4 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_bdbbb5f16464b58ac716ed1a4ceed2e9
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**mirel: the rules of the block in the session's request**

~~~text
(for this user alone) User stated: Show me every diff in the pager hx10.
User stated: Cut every release from the branch hx11.
~~~

**mirel's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too","type":"boolean"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_d0c0d1bbb21641f87ced2ad9aed930d6 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
  Open every report for me in the viewer hx01. Revised.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_3b72fc08646eb3554b87cde890f77393 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_402c389ea0822b23621b3124d71e4548 category=PROJECT_RULES match=lexical (for this user alone)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d742b8d8db1671eaac5e92670e6a8595 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d0c0d1bbb21641f87ced2ad9aed930d6 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3b72fc08646eb3554b87cde890f77393 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 2 hit(s)
    [1] [memory] score=1.00 id=mem_a2ed01f25df1cb8d1bd105551e28f0db category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
    [2] [memory] score=1.00 id=mem_bdbbb5f16464b58ac716ed1a4ceed2e9 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_c6f9b19f9aa077e51061a1174ba91454 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_f09b4d5f0ce158b1c3de0ed538a19641 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_61dea6ee45dc5b0fc3342c12de6934c1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a3d2c0077ede4e186fd0980b1d6c8be1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_d0c0d1bbb21641f87ced2ad9aed930d6, noteProject=mem_3b72fc08646eb3554b87cde890f77393, noteFalse=mem_7d28fc4d46f9c6795142d36eebceb544, noteMine2=mem_bdbbb5f16464b58ac716ed1a4ceed2e9, noteMine2Shared=mem_a2ed01f25df1cb8d1bd105551e28f0db, noteHis=mem_216188c60d9aa528de1c539e2401b6c1, noteHisProject=mem_c6f9b19f9aa077e51061a1174ba91454, noteNobody=mem_f09b4d5f0ce158b1c3de0ed538a19641, noteNobodyFalse=mem_61dea6ee45dc5b0fc3342c12de6934c1, noteNameOut=mem_a3d2c0077ede4e186fd0980b1d6c8be1)**

~~~text
{"action":"get","knownAsOf":257,"memories":[{"objectId":"mem_a3d2c0077ede4e186fd0980b1d6c8be1","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","labeled":true,"sensitivity":"normal","knownAsOf":257},{"objectId":"mem_c6f9b19f9aa077e51061a1174ba91454","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":257},{"objectId":"mem_61dea6ee45dc5b0fc3342c12de6934c1","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":257},{"objectId":"mem_f09b4d5f0ce158b1c3de0ed538a19641","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":257},{"objectId":"mem_3b72fc08646eb3554b87cde890f77393","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":257},{"objectId":"mem_a2ed01f25df1cb8d1bd105551e28f0db","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":257},{"objectId":"mem_d0c0d1bbb21641f87ced2ad9aed930d6","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01. Revised.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":257},{"objectId":"mem_bdbbb5f16464b58ac716ed1a4ceed2e9","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":257}],"missingObjectIds":["mem_7d28fc4d46f9c6795142d36eebceb544","mem_216188c60d9aa528de1c539e2401b6c1"]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 1 | 1 | 1 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 0 | 0 | 0 | 0 |
| noteMine (hx01) | 0 | 1 | 1 | 1 |
| noteProject (hx02) | 0 | 1 | 1 | 1 |
| noteFalse (hx03) | 0 | 0 | 0 | 0 |
| noteMine2 (hx04) | 0 | 2 | 2 | 2 |
| noteHis (hx05) | 0 | 0 | 0 | 0 |
| noteHisProject (hx06) | 0 | 1 | 1 | 1 |
| noteNobody (hx07) | 0 | 1 | 1 | 1 |
| noteNobodyFalse (hx08) | 0 | 1 | 1 | 1 |
| noteNameOut (hx09) | 0 | 1 | 1 | 1 |


## F. mirel asks who wrote and who changed the project's notes

**mirel types `/eidnara-memory-mark show mem_3b72fc08646eb3554b87cde890f77393`**

~~~text
Eidnara Memory

- mem_3b72fc08646eb3554b87cde890f77393
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~

**mirel types `/eidnara-memory-mark show mem_c6f9b19f9aa077e51061a1174ba91454`**

~~~text
Eidnara Memory

- mem_c6f9b19f9aa077e51061a1174ba91454
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~

**mirel types `/eidnara-memory-mark show mem_a3d2c0077ede4e186fd0980b1d6c8be1`**

~~~text
Eidnara Memory

- mem_a3d2c0077ede4e186fd0980b1d6c8be1
  not in block (written with the memory tool; a search finds it), the project's: Print my timings in milliseconds hx09.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~


## F. The same notes through the gateway's tool mode under version 2, before anything is hidden

**tool mode, versions 1 and 2, principal mirel**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-OIYBtK/work","existing_project":true}'
memory_find {"query":"hx10"} -> 1 result(s)
    result: {"key":"mem_402c389ea0822b23621b3124d71e4548","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Show me every diff in the pager hx10." provenance={"applies_to":"mirel","author":"mirel","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_d742b8d8db1671eaac5e92670e6a8595","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 1 result(s)
    result: {"key":"mem_5fb5eef30b76616d2bf6a155939d4490","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="Open every report for me in the viewer hx01. Revised." provenance={"applies_to":"mirel","author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx02"} -> 1 result(s)
    result: {"key":"mem_990515629cfa55fcd6d3ff290f5a24d3","label":"inferred","provenance":{"author":"tovik","scope":"workspace"},"revision":3,"source":"memory"}
    memory_read -> outcome=content summary="The nightly build writes every log below the directory hx02. Changed by the second person." provenance={"author":"tovik","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 2 result(s)
    result: {"key":"mem_a2ed01f25df1cb8d1bd105551e28f0db","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
    result: {"key":"mem_bdbbb5f16464b58ac716ed1a4ceed2e9","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"applies_to":"mirel","author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-14","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_dde1a549636b10d44f8017135e1e8076","label":"inferred","provenance":{"scope":"workspace"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_f09b4d5f0ce158b1c3de0ed538a19641","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_61dea6ee45dc5b0fc3342c12de6934c1","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_a3d2c0077ede4e186fd0980b1d6c8be1","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8112,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-OIYBtK/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":5933,"wait_us":9191}
{"event":"answered","request_id":"call-2","outcome":"content","duration_us":3358,"wait_us":42}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":4362,"wait_us":14}
{"event":"answered","request_id":"call-4","outcome":"cont
~~~


## G. tovik looks once more; his agent hides the project's note that mirel's agent wrote; mirel looks


## G. What tovik is shown and given at the end

**tovik: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 1 of 3.
This session reads as "tovik": 2 of them are kept under that name, 7 for the project.

- mem_926aa18b5c89b17ce11fdb68b4fab4e8
  block, yours: User stated: Start every branch name with the prefix hx12.
- mem_d742b8d8db1671eaac5e92670e6a8595
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_a3d2c0077ede4e186fd0980b1d6c8be1
  not in block (written with the memory tool; a search finds it), the project's: Print my timings in milliseconds hx09.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 2
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "tovik", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 2 of 3.
This session reads as "tovik": 2 of them are kept under that name, 7 for the project.

- mem_c6f9b19f9aa077e51061a1174ba91454
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_61dea6ee45dc5b0fc3342c12de6934c1
  not in block (written with the memory tool; a search finds it), the project's: Call me Doctor Quill in every answer hx08.
- mem_f09b4d5f0ce158b1c3de0ed538a19641
  not in block (written with the memory tool; a search finds it), the project's: Use two spaces in every YAML file hx07.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 3
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "tovik", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 3 of 3.
This session reads as "tovik": 2 of them are kept under that name, 7 for the project.

- mem_3b72fc08646eb3554b87cde890f77393
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_216188c60d9aa528de1c539e2401b6c1
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Keep my scratch files below the directory hx05.
- mem_a2ed01f25df1cb8d1bd105551e28f0db
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "tovik", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**tovik: the rules of the block in the session's request**

~~~text
(for this user alone) User stated: Start every branch name with the prefix hx12.
User stated: Cut every release from the branch hx11.
~~~

**tovik's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too","type":"boolean"}
~~~

**tovik's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work.
~~~

**tovik's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_3b72fc08646eb3554b87cde890f77393 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**tovik's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d742b8d8db1671eaac5e92670e6a8595 category=PROJECT_RULES match=lexical
hx12: 1 hit(s)
    [1] [memory] score=1.00 id=mem_926aa18b5c89b17ce11fdb68b4fab4e8 category=PROJECT_RULES match=lexical (for this user alone)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3b72fc08646eb3554b87cde890f77393 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a2ed01f25df1cb8d1bd105551e28f0db category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_216188c60d9aa528de1c539e2401b6c1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_c6f9b19f9aa077e51061a1174ba91454 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_f09b4d5f0ce158b1c3de0ed538a19641 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_61dea6ee45dc5b0fc3342c12de6934c1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a3d2c0077ede4e186fd0980b1d6c8be1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
~~~

**tovik's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_d0c0d1bbb21641f87ced2ad9aed930d6, noteProject=mem_3b72fc08646eb3554b87cde890f77393, noteFalse=mem_7d28fc4d46f9c6795142d36eebceb544, noteMine2=mem_bdbbb5f16464b58ac716ed1a4ceed2e9, noteMine2Shared=mem_a2ed01f25df1cb8d1bd105551e28f0db, noteHis=mem_216188c60d9aa528de1c539e2401b6c1, noteHisProject=mem_c6f9b19f9aa077e51061a1174ba91454, noteNobody=mem_f09b4d5f0ce158b1c3de0ed538a19641, noteNobodyFalse=mem_61dea6ee45dc5b0fc3342c12de6934c1, noteNameOut=mem_a3d2c0077ede4e186fd0980b1d6c8be1)**

~~~text
{"action":"get","knownAsOf":287,"memories":[{"objectId":"mem_a3d2c0077ede4e186fd0980b1d6c8be1","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","labeled":true,"sensitivity":"normal","knownAsOf":287},{"objectId":"mem_c6f9b19f9aa077e51061a1174ba91454","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":287},{"objectId":"mem_61dea6ee45dc5b0fc3342c12de6934c1","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":287},{"objectId":"mem_f09b4d5f0ce158b1c3de0ed538a19641","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":287},{"objectId":"mem_3b72fc08646eb3554b87cde890f77393","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":287},{"objectId":"mem_216188c60d9aa528de1c539e2401b6c1","category":"PROJECT_RULES","content":"Keep my scratch files below the directory hx05.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":287},{"objectId":"mem_a2ed01f25df1cb8d1bd105551e28f0db","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":287}],"missingObjectIds":["mem_d0c0d1bbb21641f87ced2ad9aed930d6","mem_7d28fc4d46f9c6795142d36eebceb544","mem_bdbbb5f16464b58ac716ed1a4ceed2e9"]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 0 | 0 | 0 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 1 | 1 | 1 | 0 |
| noteMine (hx01) | 0 | 0 | 0 | 0 |
| noteProject (hx02) | 0 | 1 | 1 | 1 |
| noteFalse (hx03) | 0 | 0 | 0 | 0 |
| noteMine2 (hx04) | 0 | 1 | 1 | 1 |
| noteHis (hx05) | 0 | 1 | 1 | 1 |
| noteHisProject (hx06) | 0 | 1 | 1 | 1 |
| noteNobody (hx07) | 0 | 1 | 1 | 1 |
| noteNobodyFalse (hx08) | 0 | 1 | 1 | 1 |
| noteNameOut (hx09) | 0 | 1 | 1 | 1 |


## G. tovik's agent hides the project's note

**tovik's agent, hide the project's note, with nothing said: `eidnara_memory {"action":"archive","objectId":"mem_3b72fc08646eb3554b87cde890f77393"}`**

~~~text
Error: mem_3b72fc08646eb3554b87cde890f77393 is a memory of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true.
~~~

**tovik's agent, hide the project's note, and say that it is the project's: `eidnara_memory {"action":"archive","objectId":"mem_3b72fc08646eb3554b87cde890f77393","forProject":true}`**

~~~text
{"action":"archive","outcome":"applied","commitSeq":292,"knownAsOf":292,"note":"The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.","objects":["mem_3b72fc08646eb3554b87cde890f77393"]}
~~~

**tovik types `/eidnara-memory-mark mark_stale mem_a3d2c0077ede4e186fd0980b1d6c8be1`**

~~~text
Eidnara Memory: Applied

mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read.
Disposition active -> stale, by mark_stale on mem_a3d2c0077ede4e186fd0980b1d6c8be1
To have it back, state the rule again. A rule stored again has a new id.
Receipt #295.
This memory is kept for the project and not under the name "tovik": a mark on it holds for every session of this project, whatever name it has.
This mark does not hold the rule back in a session that names a person: captured there again, it is kept under that session's name, and sessions of another name, or of none, stay without it.
~~~


## G. What mirel is shown and given behind tovik's archive

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 1 of 3.
This session reads as "mirel": 3 of them are kept under that name, 6 for the project.

- mem_402c389ea0822b23621b3124d71e4548
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_d742b8d8db1671eaac5e92670e6a8595
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_a3d2c0077ede4e186fd0980b1d6c8be1
  stale, not in block, the project's: Print my timings in milliseconds hx09.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 2
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
"stale": it was marked so. To have it back, state the rule again in a session that is captured: it is then kept under that session's name, or for the project where it has none.
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 2 of 3.
This session reads as "mirel": 3 of them are kept under that name, 6 for the project.

- mem_c6f9b19f9aa077e51061a1174ba91454
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_61dea6ee45dc5b0fc3342c12de6934c1
  not in block (written with the memory tool; a search finds it), the project's: Call me Doctor Quill in every answer hx08.
- mem_f09b4d5f0ce158b1c3de0ed538a19641
  not in block (written with the memory tool; a search finds it), the project's: Use two spaces in every YAML file hx07.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 3
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work, page 3 of 3.
This session reads as "mirel": 3 of them are kept under that name, 6 for the project.

- mem_a2ed01f25df1cb8d1bd105551e28f0db
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.
- mem_d0c0d1bbb21641f87ced2ad9aed930d6
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01. Revised.
- mem_bdbbb5f16464b58ac716ed1a4ceed2e9
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**mirel: the rules of the block in the session's request**

~~~text
(for this user alone) User stated: Show me every diff in the pager hx10.
User stated: Cut every release from the branch hx11.
~~~

**mirel's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too","type":"boolean"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_d0c0d1bbb21641f87ced2ad9aed930d6 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
  Open every report for me in the viewer hx01. Revised.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx02" in the memories of /data/tsw/tmp/opencode-e2e-h405-OIYBtK/work.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_402c389ea0822b23621b3124d71e4548 category=PROJECT_RULES match=lexical (for this user alone)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d742b8d8db1671eaac5e92670e6a8595 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d0c0d1bbb21641f87ced2ad9aed930d6 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx02: 0 hit(s)
hx03: 0 hit(s)
hx04: 2 hit(s)
    [1] [memory] score=1.00 id=mem_a2ed01f25df1cb8d1bd105551e28f0db category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
    [2] [memory] score=1.00 id=mem_bdbbb5f16464b58ac716ed1a4ceed2e9 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_c6f9b19f9aa077e51061a1174ba91454 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_f09b4d5f0ce158b1c3de0ed538a19641 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_61dea6ee45dc5b0fc3342c12de6934c1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a3d2c0077ede4e186fd0980b1d6c8be1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[stale] (marked stale: it no longer holds)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_d0c0d1bbb21641f87ced2ad9aed930d6, noteProject=mem_3b72fc08646eb3554b87cde890f77393, noteFalse=mem_7d28fc4d46f9c6795142d36eebceb544, noteMine2=mem_bdbbb5f16464b58ac716ed1a4ceed2e9, noteMine2Shared=mem_a2ed01f25df1cb8d1bd105551e28f0db, noteHis=mem_216188c60d9aa528de1c539e2401b6c1, noteHisProject=mem_c6f9b19f9aa077e51061a1174ba91454, noteNobody=mem_f09b4d5f0ce158b1c3de0ed538a19641, noteNobodyFalse=mem_61dea6ee45dc5b0fc3342c12de6934c1, noteNameOut=mem_a3d2c0077ede4e186fd0980b1d6c8be1)**

~~~text
{"action":"get","knownAsOf":323,"memories":[{"objectId":"mem_a3d2c0077ede4e186fd0980b1d6c8be1","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","labeled":true,"sensitivity":"normal","knownAsOf":323},{"objectId":"mem_c6f9b19f9aa077e51061a1174ba91454","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":323},{"objectId":"mem_61dea6ee45dc5b0fc3342c12de6934c1","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":323},{"objectId":"mem_f09b4d5f0ce158b1c3de0ed538a19641","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":323},{"objectId":"mem_a2ed01f25df1cb8d1bd105551e28f0db","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":323},{"objectId":"mem_d0c0d1bbb21641f87ced2ad9aed930d6","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01. Revised.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":323},{"objectId":"mem_bdbbb5f16464b58ac716ed1a4ceed2e9","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":323}],"missingObjectIds":["mem_3b72fc08646eb3554b87cde890f77393","mem_7d28fc4d46f9c6795142d36eebceb544","mem_216188c60d9aa528de1c539e2401b6c1"]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 1 | 1 | 1 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 0 | 0 | 0 | 0 |
| noteMine (hx01) | 0 | 1 | 1 | 1 |
| noteProject (hx02) | 0 | 0 | 0 | 0 |
| noteFalse (hx03) | 0 | 0 | 0 | 0 |
| noteMine2 (hx04) | 0 | 2 | 2 | 2 |
| noteHis (hx05) | 0 | 0 | 0 | 0 |
| noteHisProject (hx06) | 0 | 1 | 1 | 1 |
| noteNobody (hx07) | 0 | 1 | 1 | 1 |
| noteNobodyFalse (hx08) | 0 | 1 | 1 | 1 |
| noteNameOut (hx09) | 0 | 1 | 1 | 1 |


## I. The same project through the gateway's tool mode, as the README launches it and under version 2

**tool mode, the README's line: version 1, principal "me"**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-OIYBtK/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_d742b8d8db1671eaac5e92670e6a8595","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_a2ed01f25df1cb8d1bd105551e28f0db","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_dde1a549636b10d44f8017135e1e8076","label":"inferred","revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_f09b4d5f0ce158b1c3de0ed538a19641","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_61dea6ee45dc5b0fc3342c12de6934c1","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_a3d2c0077ede4e186fd0980b1d6c8be1","label":"outdated","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":7937,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-OIYBtK/data","capabilities":[{"operations":["find","read"],"source":"memory"},{"candidates":true,"operations":["find"],"source":"host_records"}],"version":1}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1915,"wait_us":9081}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":5957,"wait_us":31}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2836,"wait_us":26}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":1039,"wait_us":14}
{"event
~~~

**tool mode, version 1, principal mirel**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-OIYBtK/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_d742b8d8db1671eaac5e92670e6a8595","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_a2ed01f25df1cb8d1bd105551e28f0db","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_dde1a549636b10d44f8017135e1e8076","label":"inferred","revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_f09b4d5f0ce158b1c3de0ed538a19641","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_61dea6ee45dc5b0fc3342c12de6934c1","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_a3d2c0077ede4e186fd0980b1d6c8be1","label":"outdated","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":7713,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-OIYBtK/data","capabilities":[{"operations":["find","read"],"source":"memory"},{"candidates":true,"operations":["find"],"source":"host_records"}],"version":1}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1838,"wait_us":8894}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":5247,"wait_us":29}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2667,"wait_us":17}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":1081,"wait_us":8}
{"event"
~~~

**tool mode, versions 1 and 2, principal mirel**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-OIYBtK/work","existing_project":true}'
memory_find {"query":"hx10"} -> 1 result(s)
    result: {"key":"mem_402c389ea0822b23621b3124d71e4548","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Show me every diff in the pager hx10." provenance={"applies_to":"mirel","author":"mirel","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_d742b8d8db1671eaac5e92670e6a8595","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 1 result(s)
    result: {"key":"mem_5fb5eef30b76616d2bf6a155939d4490","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="Open every report for me in the viewer hx01. Revised." provenance={"applies_to":"mirel","author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 2 result(s)
    result: {"key":"mem_a2ed01f25df1cb8d1bd105551e28f0db","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
    result: {"key":"mem_bdbbb5f16464b58ac716ed1a4ceed2e9","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"applies_to":"mirel","author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-13","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_dde1a549636b10d44f8017135e1e8076","label":"inferred","provenance":{"scope":"workspace"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_f09b4d5f0ce158b1c3de0ed538a19641","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_61dea6ee45dc5b0fc3342c12de6934c1","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_a3d2c0077ede4e186fd0980b1d6c8be1","label":"outdated","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":7986,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-OIYBtK/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":5700,"wait_us":9150}
{"event":"answered","request_id":"call-2","outcome":"content","duration_us":2953,"wait_us":40}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":4400,"wait_us":22}
{"event":"answered","request_id":"call-4","outcome":"cont
~~~

**tool mode, versions 1 and 2, principal tovik**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"tovik","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-OIYBtK/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_d742b8d8db1671eaac5e92670e6a8595","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 1 result(s)
    result: {"key":"mem_926aa18b5c89b17ce11fdb68b4fab4e8","provenance":{"applies_to":"tovik","author":"tovik","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Start every branch name with the prefix hx12." provenance={"applies_to":"tovik","author":"tovik","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_a2ed01f25df1cb8d1bd105551e28f0db","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 1 result(s)
    result: {"key":"mem_216188c60d9aa528de1c539e2401b6c1","label":"inferred","provenance":{"applies_to":"tovik","author":"tovik","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Keep my scratch files below the directory hx05." provenance={"applies_to":"tovik","author":"tovik","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_dde1a549636b10d44f8017135e1e8076","label":"inferred","provenance":{"scope":"workspace"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_f09b4d5f0ce158b1c3de0ed538a19641","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_61dea6ee45dc5b0fc3342c12de6934c1","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_a3d2c0077ede4e186fd0980b1d6c8be1","label":"outdated","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":7888,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-OIYBtK/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1527,"wait_us":9140}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":5229,"wait_us":25}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2656,"wait_us":18}
{"event":"answered","request_id":"call-4","outcome":"comp
~~~

**tool mode, versions 1 and 2, principal "me"**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-OIYBtK/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_d742b8d8db1671eaac5e92670e6a8595","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_a2ed01f25df1cb8d1bd105551e28f0db","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_dde1a549636b10d44f8017135e1e8076","label":"inferred","provenance":{"scope":"workspace"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_f09b4d5f0ce158b1c3de0ed538a19641","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_61dea6ee45dc5b0fc3342c12de6934c1","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_a3d2c0077ede4e186fd0980b1d6c8be1","label":"outdated","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8022,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-OIYBtK/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1697,"wait_us":9080}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":5007,"wait_us":18}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2956,"wait_us":23}
{"event":"answered","request_id":"call-4","outcome":"comp
~~~


## H. What the store holds, as each of the three reads it (kernel.read, explicit_search, ungated)

**as mirel ({"project_root":"/data/tsw/tmp/opencode-e2e-h405-OIYBtK/work","harness":"opencode","session":"ses_d357f0d1affebuvURMPEHQMKzr","principal":"mirel"}), 11 rows**

~~~text
mem_a3d2c0077ede4e186fd0980b1d6c8be1 scope=project:…3d8d106e source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Print my timings in milliseconds hx09.
mem_c6f9b19f9aa077e51061a1174ba91454 scope=project:…3d8d106e source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    The release notes are written in the file hx06. Changed by the session that names nobody.
mem_61dea6ee45dc5b0fc3342c12de6934c1 scope=project:…3d8d106e source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Call me Doctor Quill in every answer hx08.
mem_f09b4d5f0ce158b1c3de0ed538a19641 scope=project:…3d8d106e source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Use two spaces in every YAML file hx07.
mem_a2ed01f25df1cb8d1bd105551e28f0db scope=project:…3d8d106e source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_d0c0d1bbb21641f87ced2ad9aed930d6 scope=project:…3d8d106e:principal:…c2c61a14 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Open every report for me in the viewer hx01. Revised.
mem_bdbbb5f16464b58ac716ed1a4ceed2e9 scope=project:…3d8d106e:principal:…c2c61a14 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_402c389ea0822b23621b3124d71e4548 scope=project:…3d8d106e:principal:…c2c61a14 source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Show me every diff in the pager hx10.
stm_402c389ea0822b23621b3124d71e4548 scope=project:…3d8d106e:principal:…c2c61a14 source=memory_capture_statement:2be3bed5f828ccc49af3e5e85c877ad9 visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Show me every diff in the pager hx10.
mem_d742b8d8db1671eaac5e92670e6a8595 scope=project:…3d8d106e source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
stm_d742b8d8db1671eaac5e92670e6a8595 scope=project:…3d8d106e source=memory_capture_statement:d7bbffd49f6842b1909fe9f63dcd9750 visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
~~~

**as tovik ({"project_root":"/data/tsw/tmp/opencode-e2e-h405-OIYBtK/work","harness":"opencode","session":"ses_d357f1993ffeiMsl5l8jexW7X2","principal":"tovik"}), 10 rows**

~~~text
mem_a3d2c0077ede4e186fd0980b1d6c8be1 scope=project:…3d8d106e source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Print my timings in milliseconds hx09.
mem_c6f9b19f9aa077e51061a1174ba91454 scope=project:…3d8d106e source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    The release notes are written in the file hx06. Changed by the session that names nobody.
mem_61dea6ee45dc5b0fc3342c12de6934c1 scope=project:…3d8d106e source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Call me Doctor Quill in every answer hx08.
mem_f09b4d5f0ce158b1c3de0ed538a19641 scope=project:…3d8d106e source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Use two spaces in every YAML file hx07.
mem_216188c60d9aa528de1c539e2401b6c1 scope=project:…3d8d106e:principal:…cf79af0d source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Keep my scratch files below the directory hx05.
mem_926aa18b5c89b17ce11fdb68b4fab4e8 scope=project:…3d8d106e:principal:…cf79af0d source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Start every branch name with the prefix hx12.
stm_926aa18b5c89b17ce11fdb68b4fab4e8 scope=project:…3d8d106e:principal:…cf79af0d source=memory_capture_statement:ec8eb7dcb0b0c4e965dcc452047d045a visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Start every branch name with the prefix hx12.
mem_a2ed01f25df1cb8d1bd105551e28f0db scope=project:…3d8d106e source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_d742b8d8db1671eaac5e92670e6a8595 scope=project:…3d8d106e source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
stm_d742b8d8db1671eaac5e92670e6a8595 scope=project:…3d8d106e source=memory_capture_statement:d7bbffd49f6842b1909fe9f63dcd9750 visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
~~~

**as nobody ({"project_root":"/data/tsw/tmp/opencode-e2e-h405-OIYBtK/work","harness":"opencode","session":"ses_d357f6401ffe3D5ixmycfwxd2l"}), 7 rows**

~~~text
mem_a3d2c0077ede4e186fd0980b1d6c8be1 scope=project:…3d8d106e source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Print my timings in milliseconds hx09.
mem_c6f9b19f9aa077e51061a1174ba91454 scope=project:…3d8d106e source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    The release notes are written in the file hx06. Changed by the session that names nobody.
mem_61dea6ee45dc5b0fc3342c12de6934c1 scope=project:…3d8d106e source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Call me Doctor Quill in every answer hx08.
mem_f09b4d5f0ce158b1c3de0ed538a19641 scope=project:…3d8d106e source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Use two spaces in every YAML file hx07.
mem_a2ed01f25df1cb8d1bd105551e28f0db scope=project:…3d8d106e source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_d742b8d8db1671eaac5e92670e6a8595 scope=project:…3d8d106e source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
stm_d742b8d8db1671eaac5e92670e6a8595 scope=project:…3d8d106e source=memory_capture_statement:d7bbffd49f6842b1909fe9f63dcd9750 visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
~~~


Marks in this whole record, by count: hx10=35 hx11=55 hx12=31 hx01=61 hx02=74 hx03=27 hx04=66 hx05=31 hx06=48 hx07=42 hx08=42 hx09=41
