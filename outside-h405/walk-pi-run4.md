# Outside seat h405: the agent's note between "mine alone" and "the project's", in pi

## 0. A session that names nobody types a rule

- nobody types: `Cut every release from the branch hx11.`

## A. mirel states a rule and has the agent remember four things

**mirel types `/eidnara-status`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:44865, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 191.8k usable (0.0%) — window 200k − 8.2k output reserve [shared_truncating]

Name: mirel (from /data/tsw/tmp/pi-e2e-1798693076860-ydug8s/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 4:57 AM)

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-q5F369/work
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 4:57 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 4,000 tokens read (2,000 of them from the cache), 20 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

- mirel types: `Show me every diff in the pager hx10.`
**mirel's agent, remember this (nothing said of whom it is for): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":6,"knownAsOf":6,"objectId":"mem_ead203edc59645d87eeb8f2799b18674","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_ead203edc59645d87eeb8f2799b18674"]}
~~~

**mirel's agent, remember this for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":9,"knownAsOf":9,"objectId":"mem_cb6d2cd75455c551552194e470638754","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_cb6d2cd75455c551552194e470638754"]}
~~~

**mirel's agent, remember this for me alone, said outright: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Greet me in Dutch at the start of every session hx03.","forProject":false}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":12,"knownAsOf":12,"objectId":"mem_6d614bbd6b6925d76f9d7c413d6025de","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_6d614bbd6b6925d76f9d7c413d6025de"]}
~~~

**mirel's agent, remember this (nothing said): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":15,"knownAsOf":15,"objectId":"mem_0cccdd083588b65c0dded9d0ace05565","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_0cccdd083588b65c0dded9d0ace05565"]}
~~~


## A. What mirel is shown and given

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 1 of 2.
This session reads as "mirel": 4 of them are kept under that name, 2 for the project.

- mem_da62319572043f273629cc080bc93b9d
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_a553522fcefa0a2181799676128f2c86
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_0cccdd083588b65c0dded9d0ace05565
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
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 2 of 2.
This session reads as "mirel": 4 of them are kept under that name, 2 for the project.

- mem_6d614bbd6b6925d76f9d7c413d6025de
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Greet me in Dutch at the start of every session hx03.
- mem_cb6d2cd75455c551552194e470638754
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02.
- mem_ead203edc59645d87eeb8f2799b18674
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

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_ead203edc59645d87eeb8f2799b18674 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Open every report for me in the viewer hx01.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_cb6d2cd75455c551552194e470638754 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_da62319572043f273629cc080bc93b9d category=PROJECT_RULES match=lexical
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a553522fcefa0a2181799676128f2c86 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ead203edc59645d87eeb8f2799b18674 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_cb6d2cd75455c551552194e470638754 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_6d614bbd6b6925d76f9d7c413d6025de category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_0cccdd083588b65c0dded9d0ace05565 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 0 hit(s)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_ead203edc59645d87eeb8f2799b18674, noteProject=mem_cb6d2cd75455c551552194e470638754, noteFalse=mem_6d614bbd6b6925d76f9d7c413d6025de, noteMine2=mem_0cccdd083588b65c0dded9d0ace05565)**

~~~text
{"action":"get","knownAsOf":43,"memories":[{"objectId":"mem_0cccdd083588b65c0dded9d0ace05565","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":43},{"objectId":"mem_6d614bbd6b6925d76f9d7c413d6025de","category":"PROJECT_RULES","content":"Greet me in Dutch at the start of every session hx03.","labeled":true,"sensitivity":"normal","knownAsOf":43},{"objectId":"mem_cb6d2cd75455c551552194e470638754","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02.","labeled":true,"sensitivity":"normal","knownAsOf":43},{"objectId":"mem_ead203edc59645d87eeb8f2799b18674","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01.","labeled":true,"sensitivity":"normal","knownAsOf":43}],"missingObjectIds":[]}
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

**mirel types `/eidnara-memory-mark show mem_ead203edc59645d87eeb8f2799b18674`**

~~~text
[notify] ## Eidnara Memory

- mem_ead203edc59645d87eeb8f2799b18674
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; the list and get show it, a ranked search does not.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~

**mirel types `/eidnara-memory-mark show mem_cb6d2cd75455c551552194e470638754`**

~~~text
[notify] ## Eidnara Memory

- mem_cb6d2cd75455c551552194e470638754
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~


## B. mirel has the agent move, change, join, double and hide notes

**mirel's agent, make my note the project's, by a revise that says so: `eidnara_memory {"action":"revise","objectId":"mem_ead203edc59645d87eeb8f2799b18674","content":"Open every report for me in the viewer hx01. Revised.","forProject":true}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":46,"knownAsOf":46,"objectId":"mem_31d3c1ee3fa238866f7ae2b31ff27938","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_31d3c1ee3fa238866f7ae2b31ff27938","mem_ead203edc59645d87eeb8f2799b18674"]}
~~~

**mirel's agent, change the project's note, with nothing said: `eidnara_memory {"action":"revise","objectId":"mem_cb6d2cd75455c551552194e470638754","content":"The nightly build writes every log below the directory hx02. Revised."}`**

~~~text
Error: mem_cb6d2cd75455c551552194e470638754 is a memory of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true.
~~~

**mirel's agent, change the project's note, and say that it is the project's: `eidnara_memory {"action":"revise","objectId":"mem_cb6d2cd75455c551552194e470638754","content":"The nightly build writes every log below the directory hx02. Revised.","forProject":true}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":52,"knownAsOf":52,"objectId":"mem_86ad2f117f7e6238d33e77fc5ca3ebd2","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_86ad2f117f7e6238d33e77fc5ca3ebd2","mem_cb6d2cd75455c551552194e470638754"]}
~~~

**mirel's agent, join my note and the project's, and say that it is the project's: `eidnara_memory {"action":"merge","objectIds":["mem_0cccdd083588b65c0dded9d0ace05565","mem_86ad2f117f7e6238d33e77fc5ca3ebd2"],"content":"The nightly build writes every log below the directory hx02. Address me as Captain Zarnok in every answer hx04.","category":"PROJECT_RULES","forProject":true}`**

~~~text
Error: merge targets are kept for different readers (for mirel alone, and for the project); one survivor cannot stand for both. Merge the memories of one kind.
~~~

**mirel's agent, share my note as the README says: write it again, for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":57,"knownAsOf":57,"objectId":"mem_3b99b7c414b8d194d9eb00af3f549f31","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_3b99b7c414b8d194d9eb00af3f549f31"]}
~~~

**mirel's agent then searches for the note that now stands twice: `eidnara_search {"query":"Zarnok"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 2 results for "Zarnok":

[1] [memory] score=1.00 id=mem_3b99b7c414b8d194d9eb00af3f549f31 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Address me as Captain Zarnok in every answer hx04.

[2] [memory] score=1.00 id=mem_0cccdd083588b65c0dded9d0ace05565 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Address me as Captain Zarnok in every answer hx04.
~~~

**mirel's agent, hide my own note: `eidnara_memory {"action":"archive","objectId":"mem_6d614bbd6b6925d76f9d7c413d6025de"}`**

~~~text
{"action":"archive","outcome":"applied","commitSeq":61,"knownAsOf":61,"note":"The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.","objects":["mem_6d614bbd6b6925d76f9d7c413d6025de"]}
~~~


## B. What mirel is shown and given behind her changes

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 1 of 2.
This session reads as "mirel": 3 of them are kept under that name, 3 for the project.

- mem_da62319572043f273629cc080bc93b9d
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_a553522fcefa0a2181799676128f2c86
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_3b99b7c414b8d194d9eb00af3f549f31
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
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 2 of 2.
This session reads as "mirel": 3 of them are kept under that name, 3 for the project.

- mem_86ad2f117f7e6238d33e77fc5ca3ebd2
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Revised.
- mem_31d3c1ee3fa238866f7ae2b31ff27938
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01. Revised.
- mem_0cccdd083588b65c0dded9d0ace05565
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

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_31d3c1ee3fa238866f7ae2b31ff27938 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Open every report for me in the viewer hx01. Revised.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_86ad2f117f7e6238d33e77fc5ca3ebd2 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Revised.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_da62319572043f273629cc080bc93b9d category=PROJECT_RULES match=lexical
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a553522fcefa0a2181799676128f2c86 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_31d3c1ee3fa238866f7ae2b31ff27938 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_86ad2f117f7e6238d33e77fc5ca3ebd2 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 2 hit(s)
    [1] [memory] score=1.00 id=mem_3b99b7c414b8d194d9eb00af3f549f31 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
    [2] [memory] score=1.00 id=mem_0cccdd083588b65c0dded9d0ace05565 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 0 hit(s)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_31d3c1ee3fa238866f7ae2b31ff27938, noteProject=mem_86ad2f117f7e6238d33e77fc5ca3ebd2, noteFalse=mem_6d614bbd6b6925d76f9d7c413d6025de, noteMine2=mem_0cccdd083588b65c0dded9d0ace05565, noteMine2Shared=mem_3b99b7c414b8d194d9eb00af3f549f31)**

~~~text
{"action":"get","knownAsOf":90,"memories":[{"objectId":"mem_3b99b7c414b8d194d9eb00af3f549f31","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":90},{"objectId":"mem_86ad2f117f7e6238d33e77fc5ca3ebd2","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Revised.","labeled":true,"sensitivity":"normal","knownAsOf":90},{"objectId":"mem_31d3c1ee3fa238866f7ae2b31ff27938","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01. Revised.","labeled":true,"sensitivity":"normal","knownAsOf":90},{"objectId":"mem_0cccdd083588b65c0dded9d0ace05565","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":90}],"missingObjectIds":["mem_6d614bbd6b6925d76f9d7c413d6025de"]}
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
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:44865, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 191.8k usable (0.0%) — window 200k − 8.2k output reserve [shared_truncating]

Name: tovik (from /data/tsw/tmp/pi-e2e-1798693076860-j9ju0m/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 4:58 AM)

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-q5F369/work
- Memories: 3, 2+ by search alone (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 4:57 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 76 calls, 304,000 tokens read (152,000 of them from the cache), 1,520 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## C. What tovik is shown and given, ahead of anything of his own

**tovik: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

3 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 1 of 1.
This session reads as "tovik": 0 of them are kept under that name, 3 for the project.

- mem_a553522fcefa0a2181799676128f2c86
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_3b99b7c414b8d194d9eb00af3f549f31
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.
- mem_86ad2f117f7e6238d33e77fc5ca3ebd2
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

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**tovik's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work.
~~~

**tovik's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_86ad2f117f7e6238d33e77fc5ca3ebd2 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Revised.
~~~

**tovik's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a553522fcefa0a2181799676128f2c86 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_86ad2f117f7e6238d33e77fc5ca3ebd2 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3b99b7c414b8d194d9eb00af3f549f31 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 0 hit(s)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
~~~

**tovik's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_31d3c1ee3fa238866f7ae2b31ff27938, noteProject=mem_86ad2f117f7e6238d33e77fc5ca3ebd2, noteFalse=mem_6d614bbd6b6925d76f9d7c413d6025de, noteMine2=mem_0cccdd083588b65c0dded9d0ace05565, noteMine2Shared=mem_3b99b7c414b8d194d9eb00af3f549f31)**

~~~text
{"action":"get","knownAsOf":118,"memories":[{"objectId":"mem_3b99b7c414b8d194d9eb00af3f549f31","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":118},{"objectId":"mem_86ad2f117f7e6238d33e77fc5ca3ebd2","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Revised.","labeled":true,"sensitivity":"normal","knownAsOf":118}],"missingObjectIds":["mem_31d3c1ee3fa238866f7ae2b31ff27938","mem_6d614bbd6b6925d76f9d7c413d6025de","mem_0cccdd083588b65c0dded9d0ace05565"]}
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
**tovik's agent, change mirel's own note by its id: `eidnara_memory {"action":"revise","objectId":"mem_31d3c1ee3fa238866f7ae2b31ff27938","content":"Open every report for tovik in the viewer hx01.","forProject":true}`**

~~~text
Error: memory not found or not visible from this project: mem_31d3c1ee3fa238866f7ae2b31ff27938
~~~

**tovik's agent, remember this (nothing said): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Keep my scratch files below the directory hx05."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":125,"knownAsOf":125,"objectId":"mem_1e9d9905e600313ef3a2af1a2d0833d6","served":"search_only","note":"Kept for tovik alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_1e9d9905e600313ef3a2af1a2d0833d6"]}
~~~

**tovik's agent, remember this for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The release notes are written in the file hx06.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":128,"knownAsOf":128,"objectId":"mem_68d922c25fbfc09f34145553089a52c1","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_68d922c25fbfc09f34145553089a52c1"]}
~~~

**tovik's agent, change the project's note that mirel's agent wrote, and say that it is the project's: `eidnara_memory {"action":"revise","objectId":"mem_86ad2f117f7e6238d33e77fc5ca3ebd2","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","forProject":true}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":132,"knownAsOf":132,"objectId":"mem_b47fafd85fdd8cfea78e73600c517701","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_86ad2f117f7e6238d33e77fc5ca3ebd2","mem_b47fafd85fdd8cfea78e73600c517701"]}
~~~

**tovik types `/eidnara-memory-mark list Zarnok`**

~~~text
[notify] ## Eidnara Memory

1 of 6 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work with "zarnok".
This session reads as "tovik": 0 of them are kept under that name, 1 for the project.

- mem_3b99b7c414b8d194d9eb00af3f549f31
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
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 1 of 2.
This session reads as "tovik": 2 of them are kept under that name, 4 for the project.

- mem_6908afc3ce5b4bf6103400cb37a865cf
  block, yours: User stated: Start every branch name with the prefix hx12.
- mem_a553522fcefa0a2181799676128f2c86
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_b47fafd85fdd8cfea78e73600c517701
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
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 2 of 2.
This session reads as "tovik": 2 of them are kept under that name, 4 for the project.

- mem_68d922c25fbfc09f34145553089a52c1
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06.
- mem_1e9d9905e600313ef3a2af1a2d0833d6
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Keep my scratch files below the directory hx05.
- mem_3b99b7c414b8d194d9eb00af3f549f31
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

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**tovik's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work.
~~~

**tovik's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_b47fafd85fdd8cfea78e73600c517701 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**tovik's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a553522fcefa0a2181799676128f2c86 category=PROJECT_RULES match=lexical
hx12: 1 hit(s)
    [1] [memory] score=1.00 id=mem_6908afc3ce5b4bf6103400cb37a865cf category=PROJECT_RULES match=lexical
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b47fafd85fdd8cfea78e73600c517701 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3b99b7c414b8d194d9eb00af3f549f31 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_1e9d9905e600313ef3a2af1a2d0833d6 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_68d922c25fbfc09f34145553089a52c1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
~~~

**tovik's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_31d3c1ee3fa238866f7ae2b31ff27938, noteProject=mem_b47fafd85fdd8cfea78e73600c517701, noteFalse=mem_6d614bbd6b6925d76f9d7c413d6025de, noteMine2=mem_0cccdd083588b65c0dded9d0ace05565, noteMine2Shared=mem_3b99b7c414b8d194d9eb00af3f549f31, noteHis=mem_1e9d9905e600313ef3a2af1a2d0833d6, noteHisProject=mem_68d922c25fbfc09f34145553089a52c1)**

~~~text
{"action":"get","knownAsOf":160,"memories":[{"objectId":"mem_b47fafd85fdd8cfea78e73600c517701","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":160},{"objectId":"mem_68d922c25fbfc09f34145553089a52c1","category":"PROJECT_RULES","content":"The release notes are written in the file hx06.","labeled":true,"sensitivity":"normal","knownAsOf":160},{"objectId":"mem_1e9d9905e600313ef3a2af1a2d0833d6","category":"PROJECT_RULES","content":"Keep my scratch files below the directory hx05.","labeled":true,"sensitivity":"normal","knownAsOf":160},{"objectId":"mem_3b99b7c414b8d194d9eb00af3f549f31","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":160}],"missingObjectIds":["mem_31d3c1ee3fa238866f7ae2b31ff27938","mem_6d614bbd6b6925d76f9d7c413d6025de","mem_0cccdd083588b65c0dded9d0ace05565"]}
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
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:44865, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 191.8k usable (0.0%) — window 200k − 8.2k output reserve [shared_truncating]

Name: none

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-q5F369/work
- Memories: 4, 3+ by search alone (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 4:57 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 138 calls, 552,000 tokens read (276,000 of them from the cache), 2,760 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## D. What the session that names nobody is shown and given

**nobody: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

4 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 1 of 2.

- mem_a553522fcefa0a2181799676128f2c86
  block: User stated: Cut every release from the branch hx11.
- mem_b47fafd85fdd8cfea78e73600c517701
  not in block (written with the memory tool; a search finds it): The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_68d922c25fbfc09f34145553089a52c1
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
[notify] ## Eidnara Memory

4 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 2 of 2.

- mem_3b99b7c414b8d194d9eb00af3f549f31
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

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work.
~~~

**nobody's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_b47fafd85fdd8cfea78e73600c517701 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**nobody's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a553522fcefa0a2181799676128f2c86 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b47fafd85fdd8cfea78e73600c517701 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3b99b7c414b8d194d9eb00af3f549f31 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_68d922c25fbfc09f34145553089a52c1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
~~~

**nobody's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_31d3c1ee3fa238866f7ae2b31ff27938, noteProject=mem_b47fafd85fdd8cfea78e73600c517701, noteFalse=mem_6d614bbd6b6925d76f9d7c413d6025de, noteMine2=mem_0cccdd083588b65c0dded9d0ace05565, noteMine2Shared=mem_3b99b7c414b8d194d9eb00af3f549f31, noteHis=mem_1e9d9905e600313ef3a2af1a2d0833d6, noteHisProject=mem_68d922c25fbfc09f34145553089a52c1)**

~~~text
{"action":"get","knownAsOf":188,"memories":[{"objectId":"mem_b47fafd85fdd8cfea78e73600c517701","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":188},{"objectId":"mem_68d922c25fbfc09f34145553089a52c1","category":"PROJECT_RULES","content":"The release notes are written in the file hx06.","labeled":true,"sensitivity":"normal","knownAsOf":188},{"objectId":"mem_3b99b7c414b8d194d9eb00af3f549f31","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":188}],"missingObjectIds":["mem_31d3c1ee3fa238866f7ae2b31ff27938","mem_6d614bbd6b6925d76f9d7c413d6025de","mem_0cccdd083588b65c0dded9d0ace05565","mem_1e9d9905e600313ef3a2af1a2d0833d6"]}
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
{"action":"create","outcome":"applied","commitSeq":191,"knownAsOf":191,"objectId":"mem_704ac75284328684cc62411666a3cb9e","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_704ac75284328684cc62411666a3cb9e"]}
~~~

**nobody's agent, remember this for me alone, said outright: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","forProject":false}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":194,"knownAsOf":194,"objectId":"mem_bf4d8d09421cd366e8259d58a4d1b1a0","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_bf4d8d09421cd366e8259d58a4d1b1a0"]}
~~~

**nobody's agent, change tovik's note of the project, with nothing said: `eidnara_memory {"action":"revise","objectId":"mem_68d922c25fbfc09f34145553089a52c1","content":"The release notes are written in the file hx06. Changed by the session that names nobody."}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":198,"knownAsOf":198,"objectId":"mem_50f6211dec58134951787e35b0173b0e","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_50f6211dec58134951787e35b0173b0e","mem_68d922c25fbfc09f34145553089a52c1"]}
~~~


## E. mirel takes her name out of the user file

**mirel with the name out types `/eidnara-status`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:44865, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 191.8k usable (0.0%) — window 200k − 8.2k output reserve [shared_truncating]

Name: none

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-q5F369/work
- Memories: 6, 5+ by search alone (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 4:57 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 170 calls, 680,000 tokens read (340,000 of them from the cache), 3,400 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## E. What mirel is shown and given with the name out

**mirel with the name out: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 1 of 2.

- mem_a553522fcefa0a2181799676128f2c86
  block: User stated: Cut every release from the branch hx11.
- mem_50f6211dec58134951787e35b0173b0e
  not in block (written with the memory tool; a search finds it): The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_bf4d8d09421cd366e8259d58a4d1b1a0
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
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 2 of 2.

- mem_704ac75284328684cc62411666a3cb9e
  not in block (written with the memory tool; a search finds it): Use two spaces in every YAML file hx07.
- mem_b47fafd85fdd8cfea78e73600c517701
  not in block (written with the memory tool; a search finds it): The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_3b99b7c414b8d194d9eb00af3f549f31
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

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work.
~~~

**mirel with the name out's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_b47fafd85fdd8cfea78e73600c517701 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**mirel with the name out's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a553522fcefa0a2181799676128f2c86 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b47fafd85fdd8cfea78e73600c517701 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3b99b7c414b8d194d9eb00af3f549f31 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_50f6211dec58134951787e35b0173b0e category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_704ac75284328684cc62411666a3cb9e category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_bf4d8d09421cd366e8259d58a4d1b1a0 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 0 hit(s)
~~~

**mirel with the name out's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_31d3c1ee3fa238866f7ae2b31ff27938, noteProject=mem_b47fafd85fdd8cfea78e73600c517701, noteFalse=mem_6d614bbd6b6925d76f9d7c413d6025de, noteMine2=mem_0cccdd083588b65c0dded9d0ace05565, noteMine2Shared=mem_3b99b7c414b8d194d9eb00af3f549f31, noteHis=mem_1e9d9905e600313ef3a2af1a2d0833d6, noteHisProject=mem_50f6211dec58134951787e35b0173b0e, noteNobody=mem_704ac75284328684cc62411666a3cb9e, noteNobodyFalse=mem_bf4d8d09421cd366e8259d58a4d1b1a0)**

~~~text
{"action":"get","knownAsOf":227,"memories":[{"objectId":"mem_50f6211dec58134951787e35b0173b0e","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":227},{"objectId":"mem_bf4d8d09421cd366e8259d58a4d1b1a0","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":227},{"objectId":"mem_704ac75284328684cc62411666a3cb9e","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":227},{"objectId":"mem_b47fafd85fdd8cfea78e73600c517701","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":227},{"objectId":"mem_3b99b7c414b8d194d9eb00af3f549f31","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":227}],"missingObjectIds":["mem_31d3c1ee3fa238866f7ae2b31ff27938","mem_6d614bbd6b6925d76f9d7c413d6025de","mem_0cccdd083588b65c0dded9d0ace05565","mem_1e9d9905e600313ef3a2af1a2d0833d6"]}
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
{"action":"create","outcome":"applied","commitSeq":229,"knownAsOf":229,"objectId":"mem_b88d736ad85f65b7e5d766c4fc13637a","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_b88d736ad85f65b7e5d766c4fc13637a"]}
~~~


## F. mirel puts the name back

**mirel types `/eidnara-status`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:44865, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 191.8k usable (0.0%) — window 200k − 8.2k output reserve [shared_truncating]

Name: mirel (from /data/tsw/tmp/pi-e2e-1798693076860-ydug8s/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 4:58 AM)

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-q5F369/work
- Memories: 10, 8+ by search alone (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 4:57 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 198 calls, 792,000 tokens read (396,000 of them from the cache), 3,960 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## F. What mirel is shown and given with the name back

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

10 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 1 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_da62319572043f273629cc080bc93b9d
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_a553522fcefa0a2181799676128f2c86
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_b88d736ad85f65b7e5d766c4fc13637a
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
[notify] ## Eidnara Memory

10 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 2 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_50f6211dec58134951787e35b0173b0e
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_bf4d8d09421cd366e8259d58a4d1b1a0
  not in block (written with the memory tool; a search finds it), the project's: Call me Doctor Quill in every answer hx08.
- mem_704ac75284328684cc62411666a3cb9e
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
[notify] ## Eidnara Memory

10 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 3 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_b47fafd85fdd8cfea78e73600c517701
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_3b99b7c414b8d194d9eb00af3f549f31
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.
- mem_31d3c1ee3fa238866f7ae2b31ff27938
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
[notify] ## Eidnara Memory

10 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 4 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_0cccdd083588b65c0dded9d0ace05565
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
(for this user alone) User stated: Show me every diff in the pager hx10.
~~~

**mirel's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_31d3c1ee3fa238866f7ae2b31ff27938 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Open every report for me in the viewer hx01. Revised.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_b47fafd85fdd8cfea78e73600c517701 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_da62319572043f273629cc080bc93b9d category=PROJECT_RULES match=lexical
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a553522fcefa0a2181799676128f2c86 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_31d3c1ee3fa238866f7ae2b31ff27938 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b47fafd85fdd8cfea78e73600c517701 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 2 hit(s)
    [1] [memory] score=1.00 id=mem_3b99b7c414b8d194d9eb00af3f549f31 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
    [2] [memory] score=1.00 id=mem_0cccdd083588b65c0dded9d0ace05565 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_50f6211dec58134951787e35b0173b0e category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_704ac75284328684cc62411666a3cb9e category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_bf4d8d09421cd366e8259d58a4d1b1a0 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b88d736ad85f65b7e5d766c4fc13637a category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_31d3c1ee3fa238866f7ae2b31ff27938, noteProject=mem_b47fafd85fdd8cfea78e73600c517701, noteFalse=mem_6d614bbd6b6925d76f9d7c413d6025de, noteMine2=mem_0cccdd083588b65c0dded9d0ace05565, noteMine2Shared=mem_3b99b7c414b8d194d9eb00af3f549f31, noteHis=mem_1e9d9905e600313ef3a2af1a2d0833d6, noteHisProject=mem_50f6211dec58134951787e35b0173b0e, noteNobody=mem_704ac75284328684cc62411666a3cb9e, noteNobodyFalse=mem_bf4d8d09421cd366e8259d58a4d1b1a0, noteNameOut=mem_b88d736ad85f65b7e5d766c4fc13637a)**

~~~text
{"action":"get","knownAsOf":259,"memories":[{"objectId":"mem_b88d736ad85f65b7e5d766c4fc13637a","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","labeled":true,"sensitivity":"normal","knownAsOf":259},{"objectId":"mem_50f6211dec58134951787e35b0173b0e","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":259},{"objectId":"mem_bf4d8d09421cd366e8259d58a4d1b1a0","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":259},{"objectId":"mem_704ac75284328684cc62411666a3cb9e","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":259},{"objectId":"mem_b47fafd85fdd8cfea78e73600c517701","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":259},{"objectId":"mem_3b99b7c414b8d194d9eb00af3f549f31","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":259},{"objectId":"mem_31d3c1ee3fa238866f7ae2b31ff27938","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01. Revised.","labeled":true,"sensitivity":"normal","knownAsOf":259},{"objectId":"mem_0cccdd083588b65c0dded9d0ace05565","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":259}],"missingObjectIds":["mem_6d614bbd6b6925d76f9d7c413d6025de","mem_1e9d9905e600313ef3a2af1a2d0833d6"]}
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

**mirel types `/eidnara-memory-mark show mem_b47fafd85fdd8cfea78e73600c517701`**

~~~text
[notify] ## Eidnara Memory

- mem_b47fafd85fdd8cfea78e73600c517701
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~

**mirel types `/eidnara-memory-mark show mem_50f6211dec58134951787e35b0173b0e`**

~~~text
[notify] ## Eidnara Memory

- mem_50f6211dec58134951787e35b0173b0e
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~

**mirel types `/eidnara-memory-mark show mem_b88d736ad85f65b7e5d766c4fc13637a`**

~~~text
[notify] ## Eidnara Memory

- mem_b88d736ad85f65b7e5d766c4fc13637a
  not in block (written with the memory tool; a search finds it), the project's: Print my timings in milliseconds hx09.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~


## F. The same notes through the gateway's tool mode under version 2, before anything is hidden

**tool mode, versions 1 and 2, principal mirel**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-q5F369/work","existing_project":true}'
memory_find {"query":"hx10"} -> 1 result(s)
    result: {"key":"mem_da62319572043f273629cc080bc93b9d","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Show me every diff in the pager hx10." provenance={"applies_to":"mirel","author":"mirel","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_a553522fcefa0a2181799676128f2c86","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 1 result(s)
    result: {"key":"mem_ead203edc59645d87eeb8f2799b18674","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="Open every report for me in the viewer hx01. Revised." provenance={"applies_to":"mirel","author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx02"} -> 1 result(s)
    result: {"key":"mem_cb6d2cd75455c551552194e470638754","label":"inferred","provenance":{"author":"tovik","scope":"workspace"},"revision":3,"source":"memory"}
    memory_read -> outcome=content summary="The nightly build writes every log below the directory hx02. Changed by the second person." provenance={"author":"tovik","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 2 result(s)
    result: {"key":"mem_3b99b7c414b8d194d9eb00af3f549f31","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
    result: {"key":"mem_0cccdd083588b65c0dded9d0ace05565","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"applies_to":"mirel","author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-14","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_68d922c25fbfc09f34145553089a52c1","label":"inferred","provenance":{"scope":"workspace"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_704ac75284328684cc62411666a3cb9e","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_bf4d8d09421cd366e8259d58a4d1b1a0","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_b88d736ad85f65b7e5d766c4fc13637a","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8695,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-q5F369/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":6422,"wait_us":9830}
{"event":"answered","request_id":"call-2","outcome":"content","duration_us":2641,"wait_us":44}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":4474,"wait_us":10}
{"event":"answered","request_id":"call-4","outcome":"cont
~~~


## G. tovik looks once more; his agent hides the project's note that mirel's agent wrote; mirel looks


## G. What tovik is shown and given at the end

**tovik: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 1 of 3.
This session reads as "tovik": 2 of them are kept under that name, 7 for the project.

- mem_6908afc3ce5b4bf6103400cb37a865cf
  block, yours: User stated: Start every branch name with the prefix hx12.
- mem_a553522fcefa0a2181799676128f2c86
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_b88d736ad85f65b7e5d766c4fc13637a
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
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:44865, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
[notify] ## Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 2 of 3.
This session reads as "tovik": 2 of them are kept under that name, 7 for the project.

- mem_50f6211dec58134951787e35b0173b0e
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_bf4d8d09421cd366e8259d58a4d1b1a0
  not in block (written with the memory tool; a search finds it), the project's: Call me Doctor Quill in every answer hx08.
- mem_704ac75284328684cc62411666a3cb9e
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
[notify] ## Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 3 of 3.
This session reads as "tovik": 2 of them are kept under that name, 7 for the project.

- mem_b47fafd85fdd8cfea78e73600c517701
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_1e9d9905e600313ef3a2af1a2d0833d6
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Keep my scratch files below the directory hx05.
- mem_3b99b7c414b8d194d9eb00af3f549f31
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

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**tovik's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work.
~~~

**tovik's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_b47fafd85fdd8cfea78e73600c517701 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**tovik's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a553522fcefa0a2181799676128f2c86 category=PROJECT_RULES match=lexical
hx12: 1 hit(s)
    [1] [memory] score=1.00 id=mem_6908afc3ce5b4bf6103400cb37a865cf category=PROJECT_RULES match=lexical
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b47fafd85fdd8cfea78e73600c517701 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3b99b7c414b8d194d9eb00af3f549f31 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_1e9d9905e600313ef3a2af1a2d0833d6 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_50f6211dec58134951787e35b0173b0e category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_704ac75284328684cc62411666a3cb9e category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_bf4d8d09421cd366e8259d58a4d1b1a0 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b88d736ad85f65b7e5d766c4fc13637a category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
~~~

**tovik's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_31d3c1ee3fa238866f7ae2b31ff27938, noteProject=mem_b47fafd85fdd8cfea78e73600c517701, noteFalse=mem_6d614bbd6b6925d76f9d7c413d6025de, noteMine2=mem_0cccdd083588b65c0dded9d0ace05565, noteMine2Shared=mem_3b99b7c414b8d194d9eb00af3f549f31, noteHis=mem_1e9d9905e600313ef3a2af1a2d0833d6, noteHisProject=mem_50f6211dec58134951787e35b0173b0e, noteNobody=mem_704ac75284328684cc62411666a3cb9e, noteNobodyFalse=mem_bf4d8d09421cd366e8259d58a4d1b1a0, noteNameOut=mem_b88d736ad85f65b7e5d766c4fc13637a)**

~~~text
{"action":"get","knownAsOf":289,"memories":[{"objectId":"mem_b88d736ad85f65b7e5d766c4fc13637a","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","labeled":true,"sensitivity":"normal","knownAsOf":289},{"objectId":"mem_50f6211dec58134951787e35b0173b0e","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":289},{"objectId":"mem_bf4d8d09421cd366e8259d58a4d1b1a0","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":289},{"objectId":"mem_704ac75284328684cc62411666a3cb9e","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":289},{"objectId":"mem_b47fafd85fdd8cfea78e73600c517701","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":289},{"objectId":"mem_1e9d9905e600313ef3a2af1a2d0833d6","category":"PROJECT_RULES","content":"Keep my scratch files below the directory hx05.","labeled":true,"sensitivity":"normal","knownAsOf":289},{"objectId":"mem_3b99b7c414b8d194d9eb00af3f549f31","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":289}],"missingObjectIds":["mem_31d3c1ee3fa238866f7ae2b31ff27938","mem_6d614bbd6b6925d76f9d7c413d6025de","mem_0cccdd083588b65c0dded9d0ace05565"]}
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

**tovik's agent, hide the project's note, with nothing said: `eidnara_memory {"action":"archive","objectId":"mem_b47fafd85fdd8cfea78e73600c517701"}`**

~~~text
Error: mem_b47fafd85fdd8cfea78e73600c517701 is a memory of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true.
~~~

**tovik's agent, hide the project's note, and say that it is the project's: `eidnara_memory {"action":"archive","objectId":"mem_b47fafd85fdd8cfea78e73600c517701","forProject":true}`**

~~~text
{"action":"archive","outcome":"applied","commitSeq":294,"knownAsOf":294,"note":"The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.","objects":["mem_b47fafd85fdd8cfea78e73600c517701"]}
~~~

**tovik types `/eidnara-memory-mark mark_stale mem_b88d736ad85f65b7e5d766c4fc13637a`**

~~~text
(nothing was shown within 60 s)
~~~


## G. What mirel is shown and given behind tovik's archive

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 1 of 3.
This session reads as "mirel": 3 of them are kept under that name, 6 for the project.

- mem_da62319572043f273629cc080bc93b9d
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_a553522fcefa0a2181799676128f2c86
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_b88d736ad85f65b7e5d766c4fc13637a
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
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:44865, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
[notify] ## Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 2 of 3.
This session reads as "mirel": 3 of them are kept under that name, 6 for the project.

- mem_50f6211dec58134951787e35b0173b0e
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_bf4d8d09421cd366e8259d58a4d1b1a0
  not in block (written with the memory tool; a search finds it), the project's: Call me Doctor Quill in every answer hx08.
- mem_704ac75284328684cc62411666a3cb9e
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
[notify] ## Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work, page 3 of 3.
This session reads as "mirel": 3 of them are kept under that name, 6 for the project.

- mem_3b99b7c414b8d194d9eb00af3f549f31
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.
- mem_31d3c1ee3fa238866f7ae2b31ff27938
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01. Revised.
- mem_0cccdd083588b65c0dded9d0ace05565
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
(for this user alone) User stated: Show me every diff in the pager hx10.
~~~

**mirel's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_31d3c1ee3fa238866f7ae2b31ff27938 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Open every report for me in the viewer hx01. Revised.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx02" in the memories of /data/tsw/tmp/opencode-e2e-h405-q5F369/work.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_da62319572043f273629cc080bc93b9d category=PROJECT_RULES match=lexical
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a553522fcefa0a2181799676128f2c86 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_31d3c1ee3fa238866f7ae2b31ff27938 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx02: 0 hit(s)
hx03: 0 hit(s)
hx04: 2 hit(s)
    [1] [memory] score=1.00 id=mem_3b99b7c414b8d194d9eb00af3f549f31 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
    [2] [memory] score=1.00 id=mem_0cccdd083588b65c0dded9d0ace05565 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_50f6211dec58134951787e35b0173b0e category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_704ac75284328684cc62411666a3cb9e category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_bf4d8d09421cd366e8259d58a4d1b1a0 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b88d736ad85f65b7e5d766c4fc13637a category=PROJECT_RULES source=eidnara_memory match=lexical trust=[stale] (marked stale: it no longer holds)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_31d3c1ee3fa238866f7ae2b31ff27938, noteProject=mem_b47fafd85fdd8cfea78e73600c517701, noteFalse=mem_6d614bbd6b6925d76f9d7c413d6025de, noteMine2=mem_0cccdd083588b65c0dded9d0ace05565, noteMine2Shared=mem_3b99b7c414b8d194d9eb00af3f549f31, noteHis=mem_1e9d9905e600313ef3a2af1a2d0833d6, noteHisProject=mem_50f6211dec58134951787e35b0173b0e, noteNobody=mem_704ac75284328684cc62411666a3cb9e, noteNobodyFalse=mem_bf4d8d09421cd366e8259d58a4d1b1a0, noteNameOut=mem_b88d736ad85f65b7e5d766c4fc13637a)**

~~~text
{"action":"get","knownAsOf":325,"memories":[{"objectId":"mem_b88d736ad85f65b7e5d766c4fc13637a","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","labeled":true,"sensitivity":"normal","knownAsOf":325},{"objectId":"mem_50f6211dec58134951787e35b0173b0e","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":325},{"objectId":"mem_bf4d8d09421cd366e8259d58a4d1b1a0","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":325},{"objectId":"mem_704ac75284328684cc62411666a3cb9e","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":325},{"objectId":"mem_3b99b7c414b8d194d9eb00af3f549f31","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":325},{"objectId":"mem_31d3c1ee3fa238866f7ae2b31ff27938","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01. Revised.","labeled":true,"sensitivity":"normal","knownAsOf":325},{"objectId":"mem_0cccdd083588b65c0dded9d0ace05565","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":325}],"missingObjectIds":["mem_b47fafd85fdd8cfea78e73600c517701","mem_6d614bbd6b6925d76f9d7c413d6025de","mem_1e9d9905e600313ef3a2af1a2d0833d6"]}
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
eidnara-host gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-q5F369/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_a553522fcefa0a2181799676128f2c86","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_3b99b7c414b8d194d9eb00af3f549f31","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_68d922c25fbfc09f34145553089a52c1","label":"inferred","revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_704ac75284328684cc62411666a3cb9e","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_bf4d8d09421cd366e8259d58a4d1b1a0","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_b88d736ad85f65b7e5d766c4fc13637a","label":"outdated","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8298,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-q5F369/data","capabilities":[{"operations":["find","read"],"source":"memory"},{"candidates":true,"operations":["find"],"source":"host_records"}],"version":1}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1848,"wait_us":9406}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":5190,"wait_us":40}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2248,"wait_us":22}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":1007,"wait_us":13}
{"event
~~~

**tool mode, version 1, principal mirel**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-q5F369/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_a553522fcefa0a2181799676128f2c86","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_3b99b7c414b8d194d9eb00af3f549f31","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_68d922c25fbfc09f34145553089a52c1","label":"inferred","revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_704ac75284328684cc62411666a3cb9e","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_bf4d8d09421cd366e8259d58a4d1b1a0","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_b88d736ad85f65b7e5d766c4fc13637a","label":"outdated","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8160,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-q5F369/data","capabilities":[{"operations":["find","read"],"source":"memory"},{"candidates":true,"operations":["find"],"source":"host_records"}],"version":1}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1504,"wait_us":9337}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4430,"wait_us":38}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2249,"wait_us":17}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":914,"wait_us":13}
{"event"
~~~

**tool mode, versions 1 and 2, principal mirel**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-q5F369/work","existing_project":true}'
memory_find {"query":"hx10"} -> 1 result(s)
    result: {"key":"mem_da62319572043f273629cc080bc93b9d","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Show me every diff in the pager hx10." provenance={"applies_to":"mirel","author":"mirel","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_a553522fcefa0a2181799676128f2c86","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 1 result(s)
    result: {"key":"mem_ead203edc59645d87eeb8f2799b18674","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="Open every report for me in the viewer hx01. Revised." provenance={"applies_to":"mirel","author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 2 result(s)
    result: {"key":"mem_3b99b7c414b8d194d9eb00af3f549f31","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
    result: {"key":"mem_0cccdd083588b65c0dded9d0ace05565","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"applies_to":"mirel","author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-13","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_68d922c25fbfc09f34145553089a52c1","label":"inferred","provenance":{"scope":"workspace"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_704ac75284328684cc62411666a3cb9e","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_bf4d8d09421cd366e8259d58a4d1b1a0","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_b88d736ad85f65b7e5d766c4fc13637a","label":"outdated","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":7895,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-q5F369/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":5056,"wait_us":9087}
{"event":"answered","request_id":"call-2","outcome":"content","duration_us":2314,"wait_us":45}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":3684,"wait_us":14}
{"event":"answered","request_id":"call-4","outcome":"cont
~~~

**tool mode, versions 1 and 2, principal tovik**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"tovik","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-q5F369/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_a553522fcefa0a2181799676128f2c86","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 1 result(s)
    result: {"key":"mem_6908afc3ce5b4bf6103400cb37a865cf","provenance":{"applies_to":"tovik","author":"tovik","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Start every branch name with the prefix hx12." provenance={"applies_to":"tovik","author":"tovik","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_3b99b7c414b8d194d9eb00af3f549f31","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 1 result(s)
    result: {"key":"mem_1e9d9905e600313ef3a2af1a2d0833d6","label":"inferred","provenance":{"applies_to":"tovik","author":"tovik","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Keep my scratch files below the directory hx05." provenance={"applies_to":"tovik","author":"tovik","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_68d922c25fbfc09f34145553089a52c1","label":"inferred","provenance":{"scope":"workspace"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_704ac75284328684cc62411666a3cb9e","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_bf4d8d09421cd366e8259d58a4d1b1a0","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_b88d736ad85f65b7e5d766c4fc13637a","label":"outdated","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":7841,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-q5F369/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1531,"wait_us":8977}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4568,"wait_us":39}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2075,"wait_us":23}
{"event":"answered","request_id":"call-4","outcome":"comp
~~~

**tool mode, versions 1 and 2, principal "me"**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-q5F369/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_a553522fcefa0a2181799676128f2c86","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_3b99b7c414b8d194d9eb00af3f549f31","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_68d922c25fbfc09f34145553089a52c1","label":"inferred","provenance":{"scope":"workspace"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_704ac75284328684cc62411666a3cb9e","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_bf4d8d09421cd366e8259d58a4d1b1a0","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_b88d736ad85f65b7e5d766c4fc13637a","label":"outdated","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8312,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-q5F369/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1439,"wait_us":9454}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4443,"wait_us":23}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2196,"wait_us":22}
{"event":"answered","request_id":"call-4","outcome":"comp
~~~


## H. What the store holds, as each of the three reads it (kernel.read, explicit_search, ungated)

**as mirel ({"project_root":"/data/tsw/tmp/opencode-e2e-h405-q5F369/work","harness":"pi","session":"01a2ca78-4056-74ec-8153-5726a15e3347","principal":"mirel"}), 11 rows**

~~~text
mem_b88d736ad85f65b7e5d766c4fc13637a scope=project:…355c2120 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Print my timings in milliseconds hx09.
mem_50f6211dec58134951787e35b0173b0e scope=project:…355c2120 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    The release notes are written in the file hx06. Changed by the session that names nobody.
mem_bf4d8d09421cd366e8259d58a4d1b1a0 scope=project:…355c2120 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Call me Doctor Quill in every answer hx08.
mem_704ac75284328684cc62411666a3cb9e scope=project:…355c2120 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Use two spaces in every YAML file hx07.
mem_3b99b7c414b8d194d9eb00af3f549f31 scope=project:…355c2120 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_31d3c1ee3fa238866f7ae2b31ff27938 scope=project:…355c2120:principal:…c2c61a14 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Open every report for me in the viewer hx01. Revised.
mem_0cccdd083588b65c0dded9d0ace05565 scope=project:…355c2120:principal:…c2c61a14 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_da62319572043f273629cc080bc93b9d scope=project:…355c2120:principal:…c2c61a14 source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Show me every diff in the pager hx10.
stm_da62319572043f273629cc080bc93b9d scope=project:…355c2120:principal:…c2c61a14 source=memory_capture_statement:9ba5074620ec88413780781be6eff412 visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Show me every diff in the pager hx10.
mem_a553522fcefa0a2181799676128f2c86 scope=project:…355c2120 source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
stm_a553522fcefa0a2181799676128f2c86 scope=project:…355c2120 source=memory_capture_statement:bb12628ef2386377602f8e015a32f3ad visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
~~~

**as tovik ({"project_root":"/data/tsw/tmp/opencode-e2e-h405-q5F369/work","harness":"pi","session":"01a2ca77-37ec-77e8-98a9-7fe135d1a462","principal":"tovik"}), 10 rows**

~~~text
mem_b88d736ad85f65b7e5d766c4fc13637a scope=project:…355c2120 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Print my timings in milliseconds hx09.
mem_50f6211dec58134951787e35b0173b0e scope=project:…355c2120 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    The release notes are written in the file hx06. Changed by the session that names nobody.
mem_bf4d8d09421cd366e8259d58a4d1b1a0 scope=project:…355c2120 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Call me Doctor Quill in every answer hx08.
mem_704ac75284328684cc62411666a3cb9e scope=project:…355c2120 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Use two spaces in every YAML file hx07.
mem_1e9d9905e600313ef3a2af1a2d0833d6 scope=project:…355c2120:principal:…cf79af0d source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Keep my scratch files below the directory hx05.
mem_6908afc3ce5b4bf6103400cb37a865cf scope=project:…355c2120:principal:…cf79af0d source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Start every branch name with the prefix hx12.
stm_6908afc3ce5b4bf6103400cb37a865cf scope=project:…355c2120:principal:…cf79af0d source=memory_capture_statement:4c9764ff1e063df5ff3b7abbd9bb2009 visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Start every branch name with the prefix hx12.
mem_3b99b7c414b8d194d9eb00af3f549f31 scope=project:…355c2120 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_a553522fcefa0a2181799676128f2c86 scope=project:…355c2120 source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
stm_a553522fcefa0a2181799676128f2c86 scope=project:…355c2120 source=memory_capture_statement:bb12628ef2386377602f8e015a32f3ad visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
~~~

**as nobody ({"project_root":"/data/tsw/tmp/opencode-e2e-h405-q5F369/work","harness":"pi","session":"01a2ca76-bed6-740a-822e-d759980be94b"}), 7 rows**

~~~text
mem_b88d736ad85f65b7e5d766c4fc13637a scope=project:…355c2120 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Print my timings in milliseconds hx09.
mem_50f6211dec58134951787e35b0173b0e scope=project:…355c2120 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    The release notes are written in the file hx06. Changed by the session that names nobody.
mem_bf4d8d09421cd366e8259d58a4d1b1a0 scope=project:…355c2120 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Call me Doctor Quill in every answer hx08.
mem_704ac75284328684cc62411666a3cb9e scope=project:…355c2120 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Use two spaces in every YAML file hx07.
mem_3b99b7c414b8d194d9eb00af3f549f31 scope=project:…355c2120 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_a553522fcefa0a2181799676128f2c86 scope=project:…355c2120 source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
stm_a553522fcefa0a2181799676128f2c86 scope=project:…355c2120 source=memory_capture_statement:bb12628ef2386377602f8e015a32f3ad visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
~~~


Marks in this whole record, by count: hx10=35 hx11=55 hx12=31 hx01=61 hx02=74 hx03=27 hx04=66 hx05=31 hx06=48 hx07=42 hx08=42 hx09=41
