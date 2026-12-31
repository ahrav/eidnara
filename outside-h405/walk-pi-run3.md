# Outside seat h405: the agent's note between "mine alone" and "the project's", in pi

## 0. A session that names nobody types a rule

- nobody types: `Cut every release from the branch hx11.`

## A. mirel states a rule and has the agent remember four things

**mirel types `/eidnara-status`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:44035, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 191.8k usable (0.0%) — window 200k − 8.2k output reserve [shared_truncating]

Name: mirel (from /data/tsw/tmp/pi-e2e-1798692717938-ykatwa/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 4:51 AM)

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-I0jshD/work
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 4:51 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 4,000 tokens read (2,000 of them from the cache), 20 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

- mirel types: `Show me every diff in the pager hx10.`
**mirel's agent, remember this (nothing said of whom it is for): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":6,"knownAsOf":6,"objectId":"mem_a281ee984734039bb2d77c1b4ed9e96f","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_a281ee984734039bb2d77c1b4ed9e96f"]}
~~~

**mirel's agent, remember this for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":9,"knownAsOf":9,"objectId":"mem_312899d2521268677ff94977bb2288dd","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_312899d2521268677ff94977bb2288dd"]}
~~~

**mirel's agent, remember this for me alone, said outright: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Greet me in Dutch at the start of every session hx03.","forProject":false}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":12,"knownAsOf":12,"objectId":"mem_6bbd047be24cb42507450b1b23d27c11","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_6bbd047be24cb42507450b1b23d27c11"]}
~~~

**mirel's agent, remember this (nothing said): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":15,"knownAsOf":15,"objectId":"mem_a3e5e1b734953526445bdfac795106bc","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_a3e5e1b734953526445bdfac795106bc"]}
~~~


## A. What mirel is shown and given

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 1 of 2.
This session reads as "mirel": 4 of them are kept under that name, 2 for the project.

- mem_1263aed861b609047d9ce0c61889fddc
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_a3e5e1b734953526445bdfac795106bc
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

6 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 2 of 2.
This session reads as "mirel": 4 of them are kept under that name, 2 for the project.

- mem_6bbd047be24cb42507450b1b23d27c11
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Greet me in Dutch at the start of every session hx03.
- mem_312899d2521268677ff94977bb2288dd
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02.
- mem_a281ee984734039bb2d77c1b4ed9e96f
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

[1] [memory] score=1.00 id=mem_a281ee984734039bb2d77c1b4ed9e96f category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Open every report for me in the viewer hx01.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_312899d2521268677ff94977bb2288dd category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_1263aed861b609047d9ce0c61889fddc category=PROJECT_RULES match=lexical
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a281ee984734039bb2d77c1b4ed9e96f category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_312899d2521268677ff94977bb2288dd category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_6bbd047be24cb42507450b1b23d27c11 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a3e5e1b734953526445bdfac795106bc category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 0 hit(s)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_a281ee984734039bb2d77c1b4ed9e96f, noteProject=mem_312899d2521268677ff94977bb2288dd, noteFalse=mem_6bbd047be24cb42507450b1b23d27c11, noteMine2=mem_a3e5e1b734953526445bdfac795106bc)**

~~~text
{"action":"get","knownAsOf":43,"memories":[{"objectId":"mem_a3e5e1b734953526445bdfac795106bc","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":43},{"objectId":"mem_6bbd047be24cb42507450b1b23d27c11","category":"PROJECT_RULES","content":"Greet me in Dutch at the start of every session hx03.","labeled":true,"sensitivity":"normal","knownAsOf":43},{"objectId":"mem_312899d2521268677ff94977bb2288dd","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02.","labeled":true,"sensitivity":"normal","knownAsOf":43},{"objectId":"mem_a281ee984734039bb2d77c1b4ed9e96f","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01.","labeled":true,"sensitivity":"normal","knownAsOf":43}],"missingObjectIds":[]}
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

**mirel types `/eidnara-memory-mark show mem_a281ee984734039bb2d77c1b4ed9e96f`**

~~~text
[notify] ## Eidnara Memory

- mem_a281ee984734039bb2d77c1b4ed9e96f
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; the list and get show it, a ranked search does not.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~

**mirel types `/eidnara-memory-mark show mem_312899d2521268677ff94977bb2288dd`**

~~~text
[notify] ## Eidnara Memory

- mem_312899d2521268677ff94977bb2288dd
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~


## B. mirel has the agent move, change, join, double and hide notes

**mirel's agent, make my note the project's, by a revise that says so: `eidnara_memory {"action":"revise","objectId":"mem_a281ee984734039bb2d77c1b4ed9e96f","content":"Open every report for me in the viewer hx01. Revised.","forProject":true}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":46,"knownAsOf":46,"objectId":"mem_7adddbb82541acda35a1ef331b5cbf2a","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_7adddbb82541acda35a1ef331b5cbf2a","mem_a281ee984734039bb2d77c1b4ed9e96f"]}
~~~

**mirel's agent, change the project's note, with nothing said: `eidnara_memory {"action":"revise","objectId":"mem_312899d2521268677ff94977bb2288dd","content":"The nightly build writes every log below the directory hx02. Revised."}`**

~~~text
Error: mem_312899d2521268677ff94977bb2288dd is a memory of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true.
~~~

**mirel's agent, change the project's note, and say that it is the project's: `eidnara_memory {"action":"revise","objectId":"mem_312899d2521268677ff94977bb2288dd","content":"The nightly build writes every log below the directory hx02. Revised.","forProject":true}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":52,"knownAsOf":52,"objectId":"mem_134e939e5c98c31d5c8bbd7aea1f98d4","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_134e939e5c98c31d5c8bbd7aea1f98d4","mem_312899d2521268677ff94977bb2288dd"]}
~~~

**mirel's agent, join my note and the project's, and say that it is the project's: `eidnara_memory {"action":"merge","objectIds":["mem_a3e5e1b734953526445bdfac795106bc","mem_134e939e5c98c31d5c8bbd7aea1f98d4"],"content":"The nightly build writes every log below the directory hx02. Address me as Captain Zarnok in every answer hx04.","category":"PROJECT_RULES","forProject":true}`**

~~~text
Error: merge targets are kept for different readers (for mirel alone, and for the project); one survivor cannot stand for both. Merge the memories of one kind.
~~~

**mirel's agent, share my note as the README says: write it again, for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":57,"knownAsOf":57,"objectId":"mem_ebbd6c08c3b6d36513ac658f49f4f601","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_ebbd6c08c3b6d36513ac658f49f4f601"]}
~~~

**mirel's agent then searches for the note that now stands twice: `eidnara_search {"query":"Zarnok"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 2 results for "Zarnok":

[1] [memory] score=1.00 id=mem_ebbd6c08c3b6d36513ac658f49f4f601 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Address me as Captain Zarnok in every answer hx04.

[2] [memory] score=1.00 id=mem_a3e5e1b734953526445bdfac795106bc category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Address me as Captain Zarnok in every answer hx04.
~~~

**mirel's agent, hide my own note: `eidnara_memory {"action":"archive","objectId":"mem_6bbd047be24cb42507450b1b23d27c11"}`**

~~~text
{"action":"archive","outcome":"applied","commitSeq":62,"knownAsOf":62,"note":"The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.","objects":["mem_6bbd047be24cb42507450b1b23d27c11"]}
~~~


## B. What mirel is shown and given behind her changes

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 1 of 2.
This session reads as "mirel": 3 of them are kept under that name, 3 for the project.

- mem_1263aed861b609047d9ce0c61889fddc
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_ebbd6c08c3b6d36513ac658f49f4f601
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

6 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 2 of 2.
This session reads as "mirel": 3 of them are kept under that name, 3 for the project.

- mem_134e939e5c98c31d5c8bbd7aea1f98d4
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Revised.
- mem_7adddbb82541acda35a1ef331b5cbf2a
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01. Revised.
- mem_a3e5e1b734953526445bdfac795106bc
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

[1] [memory] score=1.00 id=mem_7adddbb82541acda35a1ef331b5cbf2a category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Open every report for me in the viewer hx01. Revised.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_134e939e5c98c31d5c8bbd7aea1f98d4 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Revised.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_1263aed861b609047d9ce0c61889fddc category=PROJECT_RULES match=lexical
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7adddbb82541acda35a1ef331b5cbf2a category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_134e939e5c98c31d5c8bbd7aea1f98d4 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 2 hit(s)
    [1] [memory] score=1.00 id=mem_ebbd6c08c3b6d36513ac658f49f4f601 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
    [2] [memory] score=1.00 id=mem_a3e5e1b734953526445bdfac795106bc category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 0 hit(s)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_7adddbb82541acda35a1ef331b5cbf2a, noteProject=mem_134e939e5c98c31d5c8bbd7aea1f98d4, noteFalse=mem_6bbd047be24cb42507450b1b23d27c11, noteMine2=mem_a3e5e1b734953526445bdfac795106bc, noteMine2Shared=mem_ebbd6c08c3b6d36513ac658f49f4f601)**

~~~text
{"action":"get","knownAsOf":90,"memories":[{"objectId":"mem_ebbd6c08c3b6d36513ac658f49f4f601","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":90},{"objectId":"mem_134e939e5c98c31d5c8bbd7aea1f98d4","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Revised.","labeled":true,"sensitivity":"normal","knownAsOf":90},{"objectId":"mem_7adddbb82541acda35a1ef331b5cbf2a","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01. Revised.","labeled":true,"sensitivity":"normal","knownAsOf":90},{"objectId":"mem_a3e5e1b734953526445bdfac795106bc","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":90}],"missingObjectIds":["mem_6bbd047be24cb42507450b1b23d27c11"]}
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
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:44035, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 191.8k usable (0.0%) — window 200k − 8.2k output reserve [shared_truncating]

Name: tovik (from /data/tsw/tmp/pi-e2e-1798692717938-jufdkr/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 4:52 AM)

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-I0jshD/work
- Memories: 3, 2+ by search alone (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 4:51 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 76 calls, 304,000 tokens read (152,000 of them from the cache), 1,520 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## C. What tovik is shown and given, ahead of anything of his own

**tovik: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

3 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 1 of 1.
This session reads as "tovik": 0 of them are kept under that name, 3 for the project.

- mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_ebbd6c08c3b6d36513ac658f49f4f601
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.
- mem_134e939e5c98c31d5c8bbd7aea1f98d4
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

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work.
~~~

**tovik's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_134e939e5c98c31d5c8bbd7aea1f98d4 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Revised.
~~~

**tovik's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_134e939e5c98c31d5c8bbd7aea1f98d4 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ebbd6c08c3b6d36513ac658f49f4f601 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 0 hit(s)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
~~~

**tovik's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_7adddbb82541acda35a1ef331b5cbf2a, noteProject=mem_134e939e5c98c31d5c8bbd7aea1f98d4, noteFalse=mem_6bbd047be24cb42507450b1b23d27c11, noteMine2=mem_a3e5e1b734953526445bdfac795106bc, noteMine2Shared=mem_ebbd6c08c3b6d36513ac658f49f4f601)**

~~~text
{"action":"get","knownAsOf":119,"memories":[{"objectId":"mem_ebbd6c08c3b6d36513ac658f49f4f601","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":119},{"objectId":"mem_134e939e5c98c31d5c8bbd7aea1f98d4","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Revised.","labeled":true,"sensitivity":"normal","knownAsOf":119}],"missingObjectIds":["mem_7adddbb82541acda35a1ef331b5cbf2a","mem_6bbd047be24cb42507450b1b23d27c11","mem_a3e5e1b734953526445bdfac795106bc"]}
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
**tovik's agent, change mirel's own note by its id: `eidnara_memory {"action":"revise","objectId":"mem_7adddbb82541acda35a1ef331b5cbf2a","content":"Open every report for tovik in the viewer hx01.","forProject":true}`**

~~~text
Error: memory not found or not visible from this project: mem_7adddbb82541acda35a1ef331b5cbf2a
~~~

**tovik's agent, remember this (nothing said): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Keep my scratch files below the directory hx05."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":125,"knownAsOf":125,"objectId":"mem_ec908a5dd3aca3fe737404e2d9dea907","served":"search_only","note":"Kept for tovik alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_ec908a5dd3aca3fe737404e2d9dea907"]}
~~~

**tovik's agent, remember this for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The release notes are written in the file hx06.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":129,"knownAsOf":129,"objectId":"mem_a60b179ed3cddc82dfed882fe4df761d","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_a60b179ed3cddc82dfed882fe4df761d"]}
~~~

**tovik's agent, change the project's note that mirel's agent wrote, and say that it is the project's: `eidnara_memory {"action":"revise","objectId":"mem_134e939e5c98c31d5c8bbd7aea1f98d4","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","forProject":true}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":132,"knownAsOf":132,"objectId":"mem_8e39f2a87e967caf00ec0d43be326160","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_134e939e5c98c31d5c8bbd7aea1f98d4","mem_8e39f2a87e967caf00ec0d43be326160"]}
~~~

**tovik types `/eidnara-memory-mark list Zarnok`**

~~~text
[notify] ## Eidnara Memory

1 of 6 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work with "zarnok".
This session reads as "tovik": 0 of them are kept under that name, 1 for the project.

- mem_ebbd6c08c3b6d36513ac658f49f4f601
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

6 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 1 of 2.
This session reads as "tovik": 2 of them are kept under that name, 4 for the project.

- mem_75493f2c320c22177fe1939598e7248e
  block, yours: User stated: Start every branch name with the prefix hx12.
- mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_8e39f2a87e967caf00ec0d43be326160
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

6 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 2 of 2.
This session reads as "tovik": 2 of them are kept under that name, 4 for the project.

- mem_a60b179ed3cddc82dfed882fe4df761d
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06.
- mem_ec908a5dd3aca3fe737404e2d9dea907
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Keep my scratch files below the directory hx05.
- mem_ebbd6c08c3b6d36513ac658f49f4f601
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

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work.
~~~

**tovik's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_8e39f2a87e967caf00ec0d43be326160 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**tovik's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2 category=PROJECT_RULES match=lexical
hx12: 1 hit(s)
    [1] [memory] score=1.00 id=mem_75493f2c320c22177fe1939598e7248e category=PROJECT_RULES match=lexical
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8e39f2a87e967caf00ec0d43be326160 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ebbd6c08c3b6d36513ac658f49f4f601 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ec908a5dd3aca3fe737404e2d9dea907 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a60b179ed3cddc82dfed882fe4df761d category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
~~~

**tovik's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_7adddbb82541acda35a1ef331b5cbf2a, noteProject=mem_8e39f2a87e967caf00ec0d43be326160, noteFalse=mem_6bbd047be24cb42507450b1b23d27c11, noteMine2=mem_a3e5e1b734953526445bdfac795106bc, noteMine2Shared=mem_ebbd6c08c3b6d36513ac658f49f4f601, noteHis=mem_ec908a5dd3aca3fe737404e2d9dea907, noteHisProject=mem_a60b179ed3cddc82dfed882fe4df761d)**

~~~text
{"action":"get","knownAsOf":160,"memories":[{"objectId":"mem_8e39f2a87e967caf00ec0d43be326160","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":160},{"objectId":"mem_a60b179ed3cddc82dfed882fe4df761d","category":"PROJECT_RULES","content":"The release notes are written in the file hx06.","labeled":true,"sensitivity":"normal","knownAsOf":160},{"objectId":"mem_ec908a5dd3aca3fe737404e2d9dea907","category":"PROJECT_RULES","content":"Keep my scratch files below the directory hx05.","labeled":true,"sensitivity":"normal","knownAsOf":160},{"objectId":"mem_ebbd6c08c3b6d36513ac658f49f4f601","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":160}],"missingObjectIds":["mem_7adddbb82541acda35a1ef331b5cbf2a","mem_6bbd047be24cb42507450b1b23d27c11","mem_a3e5e1b734953526445bdfac795106bc"]}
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
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:44035, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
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
- /data/tsw/tmp/opencode-e2e-h405-I0jshD/work
- Memories: 4, 3+ by search alone (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 4:51 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 138 calls, 552,000 tokens read (276,000 of them from the cache), 2,760 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## D. What the session that names nobody is shown and given

**nobody: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

4 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 1 of 2.

- mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2
  block: User stated: Cut every release from the branch hx11.
- mem_8e39f2a87e967caf00ec0d43be326160
  not in block (written with the memory tool; a search finds it): The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_a60b179ed3cddc82dfed882fe4df761d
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

4 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 2 of 2.

- mem_ebbd6c08c3b6d36513ac658f49f4f601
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

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work.
~~~

**nobody's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_8e39f2a87e967caf00ec0d43be326160 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**nobody's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8e39f2a87e967caf00ec0d43be326160 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ebbd6c08c3b6d36513ac658f49f4f601 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a60b179ed3cddc82dfed882fe4df761d category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
~~~

**nobody's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_7adddbb82541acda35a1ef331b5cbf2a, noteProject=mem_8e39f2a87e967caf00ec0d43be326160, noteFalse=mem_6bbd047be24cb42507450b1b23d27c11, noteMine2=mem_a3e5e1b734953526445bdfac795106bc, noteMine2Shared=mem_ebbd6c08c3b6d36513ac658f49f4f601, noteHis=mem_ec908a5dd3aca3fe737404e2d9dea907, noteHisProject=mem_a60b179ed3cddc82dfed882fe4df761d)**

~~~text
{"action":"get","knownAsOf":189,"memories":[{"objectId":"mem_8e39f2a87e967caf00ec0d43be326160","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":189},{"objectId":"mem_a60b179ed3cddc82dfed882fe4df761d","category":"PROJECT_RULES","content":"The release notes are written in the file hx06.","labeled":true,"sensitivity":"normal","knownAsOf":189},{"objectId":"mem_ebbd6c08c3b6d36513ac658f49f4f601","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":189}],"missingObjectIds":["mem_7adddbb82541acda35a1ef331b5cbf2a","mem_6bbd047be24cb42507450b1b23d27c11","mem_a3e5e1b734953526445bdfac795106bc","mem_ec908a5dd3aca3fe737404e2d9dea907"]}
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
{"action":"create","outcome":"applied","commitSeq":191,"knownAsOf":191,"objectId":"mem_f1afe95e28632fd6932fb9d049a8475d","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_f1afe95e28632fd6932fb9d049a8475d"]}
~~~

**nobody's agent, remember this for me alone, said outright: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","forProject":false}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":194,"knownAsOf":194,"objectId":"mem_3c274f3a62b64ef2f3c110d604763bed","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_3c274f3a62b64ef2f3c110d604763bed"]}
~~~

**nobody's agent, change tovik's note of the project, with nothing said: `eidnara_memory {"action":"revise","objectId":"mem_a60b179ed3cddc82dfed882fe4df761d","content":"The release notes are written in the file hx06. Changed by the session that names nobody."}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":198,"knownAsOf":198,"objectId":"mem_cd6641f9f77f31f5dae2dd1cd9779bf7","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_a60b179ed3cddc82dfed882fe4df761d","mem_cd6641f9f77f31f5dae2dd1cd9779bf7"]}
~~~


## E. mirel takes her name out of the user file

**mirel with the name out types `/eidnara-status`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:44035, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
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
- /data/tsw/tmp/opencode-e2e-h405-I0jshD/work
- Memories: 6, 5+ by search alone (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 4:51 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 170 calls, 680,000 tokens read (340,000 of them from the cache), 3,400 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## E. What mirel is shown and given with the name out

**mirel with the name out: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 1 of 2.

- mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2
  block: User stated: Cut every release from the branch hx11.
- mem_cd6641f9f77f31f5dae2dd1cd9779bf7
  not in block (written with the memory tool; a search finds it): The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_3c274f3a62b64ef2f3c110d604763bed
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

6 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 2 of 2.

- mem_f1afe95e28632fd6932fb9d049a8475d
  not in block (written with the memory tool; a search finds it): Use two spaces in every YAML file hx07.
- mem_8e39f2a87e967caf00ec0d43be326160
  not in block (written with the memory tool; a search finds it): The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_ebbd6c08c3b6d36513ac658f49f4f601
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

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work.
~~~

**mirel with the name out's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_8e39f2a87e967caf00ec0d43be326160 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**mirel with the name out's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8e39f2a87e967caf00ec0d43be326160 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ebbd6c08c3b6d36513ac658f49f4f601 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_cd6641f9f77f31f5dae2dd1cd9779bf7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_f1afe95e28632fd6932fb9d049a8475d category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3c274f3a62b64ef2f3c110d604763bed category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 0 hit(s)
~~~

**mirel with the name out's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_7adddbb82541acda35a1ef331b5cbf2a, noteProject=mem_8e39f2a87e967caf00ec0d43be326160, noteFalse=mem_6bbd047be24cb42507450b1b23d27c11, noteMine2=mem_a3e5e1b734953526445bdfac795106bc, noteMine2Shared=mem_ebbd6c08c3b6d36513ac658f49f4f601, noteHis=mem_ec908a5dd3aca3fe737404e2d9dea907, noteHisProject=mem_cd6641f9f77f31f5dae2dd1cd9779bf7, noteNobody=mem_f1afe95e28632fd6932fb9d049a8475d, noteNobodyFalse=mem_3c274f3a62b64ef2f3c110d604763bed)**

~~~text
{"action":"get","knownAsOf":226,"memories":[{"objectId":"mem_cd6641f9f77f31f5dae2dd1cd9779bf7","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":226},{"objectId":"mem_3c274f3a62b64ef2f3c110d604763bed","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":226},{"objectId":"mem_f1afe95e28632fd6932fb9d049a8475d","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":226},{"objectId":"mem_8e39f2a87e967caf00ec0d43be326160","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":226},{"objectId":"mem_ebbd6c08c3b6d36513ac658f49f4f601","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":226}],"missingObjectIds":["mem_7adddbb82541acda35a1ef331b5cbf2a","mem_6bbd047be24cb42507450b1b23d27c11","mem_a3e5e1b734953526445bdfac795106bc","mem_ec908a5dd3aca3fe737404e2d9dea907"]}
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
{"action":"create","outcome":"applied","commitSeq":229,"knownAsOf":229,"objectId":"mem_ccecc9d074b57d95519b0ac0054872c1","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_ccecc9d074b57d95519b0ac0054872c1"]}
~~~


## F. mirel puts the name back

**mirel types `/eidnara-status`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:44035, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 191.8k usable (0.0%) — window 200k − 8.2k output reserve [shared_truncating]

Name: mirel (from /data/tsw/tmp/pi-e2e-1798692717938-ykatwa/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 4:52 AM)

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-I0jshD/work
- Memories: 10, 8+ by search alone (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 4:51 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 198 calls, 792,000 tokens read (396,000 of them from the cache), 3,960 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## F. What mirel is shown and given with the name back

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

10 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 1 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_1263aed861b609047d9ce0c61889fddc
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_ccecc9d074b57d95519b0ac0054872c1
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

10 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 2 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_cd6641f9f77f31f5dae2dd1cd9779bf7
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_3c274f3a62b64ef2f3c110d604763bed
  not in block (written with the memory tool; a search finds it), the project's: Call me Doctor Quill in every answer hx08.
- mem_f1afe95e28632fd6932fb9d049a8475d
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

10 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 3 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_8e39f2a87e967caf00ec0d43be326160
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_ebbd6c08c3b6d36513ac658f49f4f601
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.
- mem_7adddbb82541acda35a1ef331b5cbf2a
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

10 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 4 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_a3e5e1b734953526445bdfac795106bc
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

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_7adddbb82541acda35a1ef331b5cbf2a category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Open every report for me in the viewer hx01. Revised.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_8e39f2a87e967caf00ec0d43be326160 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_1263aed861b609047d9ce0c61889fddc category=PROJECT_RULES match=lexical
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7adddbb82541acda35a1ef331b5cbf2a category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8e39f2a87e967caf00ec0d43be326160 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 2 hit(s)
    [1] [memory] score=1.00 id=mem_ebbd6c08c3b6d36513ac658f49f4f601 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
    [2] [memory] score=1.00 id=mem_a3e5e1b734953526445bdfac795106bc category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_cd6641f9f77f31f5dae2dd1cd9779bf7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_f1afe95e28632fd6932fb9d049a8475d category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3c274f3a62b64ef2f3c110d604763bed category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ccecc9d074b57d95519b0ac0054872c1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_7adddbb82541acda35a1ef331b5cbf2a, noteProject=mem_8e39f2a87e967caf00ec0d43be326160, noteFalse=mem_6bbd047be24cb42507450b1b23d27c11, noteMine2=mem_a3e5e1b734953526445bdfac795106bc, noteMine2Shared=mem_ebbd6c08c3b6d36513ac658f49f4f601, noteHis=mem_ec908a5dd3aca3fe737404e2d9dea907, noteHisProject=mem_cd6641f9f77f31f5dae2dd1cd9779bf7, noteNobody=mem_f1afe95e28632fd6932fb9d049a8475d, noteNobodyFalse=mem_3c274f3a62b64ef2f3c110d604763bed, noteNameOut=mem_ccecc9d074b57d95519b0ac0054872c1)**

~~~text
{"action":"get","knownAsOf":260,"memories":[{"objectId":"mem_ccecc9d074b57d95519b0ac0054872c1","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","labeled":true,"sensitivity":"normal","knownAsOf":260},{"objectId":"mem_cd6641f9f77f31f5dae2dd1cd9779bf7","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":260},{"objectId":"mem_3c274f3a62b64ef2f3c110d604763bed","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":260},{"objectId":"mem_f1afe95e28632fd6932fb9d049a8475d","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":260},{"objectId":"mem_8e39f2a87e967caf00ec0d43be326160","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":260},{"objectId":"mem_ebbd6c08c3b6d36513ac658f49f4f601","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":260},{"objectId":"mem_7adddbb82541acda35a1ef331b5cbf2a","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01. Revised.","labeled":true,"sensitivity":"normal","knownAsOf":260},{"objectId":"mem_a3e5e1b734953526445bdfac795106bc","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":260}],"missingObjectIds":["mem_6bbd047be24cb42507450b1b23d27c11","mem_ec908a5dd3aca3fe737404e2d9dea907"]}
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

**mirel types `/eidnara-memory-mark show mem_8e39f2a87e967caf00ec0d43be326160`**

~~~text
[notify] ## Eidnara Memory

- mem_8e39f2a87e967caf00ec0d43be326160
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~

**mirel types `/eidnara-memory-mark show mem_cd6641f9f77f31f5dae2dd1cd9779bf7`**

~~~text
[notify] ## Eidnara Memory

- mem_cd6641f9f77f31f5dae2dd1cd9779bf7
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~

**mirel types `/eidnara-memory-mark show mem_ccecc9d074b57d95519b0ac0054872c1`**

~~~text
[notify] ## Eidnara Memory

- mem_ccecc9d074b57d95519b0ac0054872c1
  not in block (written with the memory tool; a search finds it), the project's: Print my timings in milliseconds hx09.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~


## G. tovik looks once more; his agent hides the project's note that mirel's agent wrote; mirel looks


## G. What tovik is shown and given at the end

**tovik: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 1 of 3.
This session reads as "tovik": 2 of them are kept under that name, 7 for the project.

- mem_75493f2c320c22177fe1939598e7248e
  block, yours: User stated: Start every branch name with the prefix hx12.
- mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_ccecc9d074b57d95519b0ac0054872c1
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
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:44035, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
[notify] ## Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 2 of 3.
This session reads as "tovik": 2 of them are kept under that name, 7 for the project.

- mem_cd6641f9f77f31f5dae2dd1cd9779bf7
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_3c274f3a62b64ef2f3c110d604763bed
  not in block (written with the memory tool; a search finds it), the project's: Call me Doctor Quill in every answer hx08.
- mem_f1afe95e28632fd6932fb9d049a8475d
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

9 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 3 of 3.
This session reads as "tovik": 2 of them are kept under that name, 7 for the project.

- mem_8e39f2a87e967caf00ec0d43be326160
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_ec908a5dd3aca3fe737404e2d9dea907
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Keep my scratch files below the directory hx05.
- mem_ebbd6c08c3b6d36513ac658f49f4f601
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

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work.
~~~

**tovik's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_8e39f2a87e967caf00ec0d43be326160 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**tovik's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2 category=PROJECT_RULES match=lexical
hx12: 1 hit(s)
    [1] [memory] score=1.00 id=mem_75493f2c320c22177fe1939598e7248e category=PROJECT_RULES match=lexical
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8e39f2a87e967caf00ec0d43be326160 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ebbd6c08c3b6d36513ac658f49f4f601 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ec908a5dd3aca3fe737404e2d9dea907 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_cd6641f9f77f31f5dae2dd1cd9779bf7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_f1afe95e28632fd6932fb9d049a8475d category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3c274f3a62b64ef2f3c110d604763bed category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ccecc9d074b57d95519b0ac0054872c1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
~~~

**tovik's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_7adddbb82541acda35a1ef331b5cbf2a, noteProject=mem_8e39f2a87e967caf00ec0d43be326160, noteFalse=mem_6bbd047be24cb42507450b1b23d27c11, noteMine2=mem_a3e5e1b734953526445bdfac795106bc, noteMine2Shared=mem_ebbd6c08c3b6d36513ac658f49f4f601, noteHis=mem_ec908a5dd3aca3fe737404e2d9dea907, noteHisProject=mem_cd6641f9f77f31f5dae2dd1cd9779bf7, noteNobody=mem_f1afe95e28632fd6932fb9d049a8475d, noteNobodyFalse=mem_3c274f3a62b64ef2f3c110d604763bed, noteNameOut=mem_ccecc9d074b57d95519b0ac0054872c1)**

~~~text
{"action":"get","knownAsOf":289,"memories":[{"objectId":"mem_ccecc9d074b57d95519b0ac0054872c1","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","labeled":true,"sensitivity":"normal","knownAsOf":289},{"objectId":"mem_cd6641f9f77f31f5dae2dd1cd9779bf7","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":289},{"objectId":"mem_3c274f3a62b64ef2f3c110d604763bed","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":289},{"objectId":"mem_f1afe95e28632fd6932fb9d049a8475d","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":289},{"objectId":"mem_8e39f2a87e967caf00ec0d43be326160","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":289},{"objectId":"mem_ec908a5dd3aca3fe737404e2d9dea907","category":"PROJECT_RULES","content":"Keep my scratch files below the directory hx05.","labeled":true,"sensitivity":"normal","knownAsOf":289},{"objectId":"mem_ebbd6c08c3b6d36513ac658f49f4f601","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":289}],"missingObjectIds":["mem_7adddbb82541acda35a1ef331b5cbf2a","mem_6bbd047be24cb42507450b1b23d27c11","mem_a3e5e1b734953526445bdfac795106bc"]}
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

**tovik's agent, hide the project's note, with nothing said: `eidnara_memory {"action":"archive","objectId":"mem_8e39f2a87e967caf00ec0d43be326160"}`**

~~~text
Error: mem_8e39f2a87e967caf00ec0d43be326160 is a memory of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true.
~~~

**tovik's agent, hide the project's note, and say that it is the project's: `eidnara_memory {"action":"archive","objectId":"mem_8e39f2a87e967caf00ec0d43be326160","forProject":true}`**

~~~text
{"action":"archive","outcome":"applied","commitSeq":294,"knownAsOf":294,"note":"The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.","objects":["mem_8e39f2a87e967caf00ec0d43be326160"]}
~~~

**tovik types `/eidnara-memory-mark mark_stale mem_ccecc9d074b57d95519b0ac0054872c1`**

~~~text
(nothing was shown within 60 s)
~~~


## G. What mirel is shown and given behind tovik's archive

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 1 of 3.
This session reads as "mirel": 3 of them are kept under that name, 6 for the project.

- mem_1263aed861b609047d9ce0c61889fddc
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_ccecc9d074b57d95519b0ac0054872c1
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
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:44035, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
[notify] ## Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 2 of 3.
This session reads as "mirel": 3 of them are kept under that name, 6 for the project.

- mem_cd6641f9f77f31f5dae2dd1cd9779bf7
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_3c274f3a62b64ef2f3c110d604763bed
  not in block (written with the memory tool; a search finds it), the project's: Call me Doctor Quill in every answer hx08.
- mem_f1afe95e28632fd6932fb9d049a8475d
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

9 memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work, page 3 of 3.
This session reads as "mirel": 3 of them are kept under that name, 6 for the project.

- mem_ebbd6c08c3b6d36513ac658f49f4f601
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.
- mem_7adddbb82541acda35a1ef331b5cbf2a
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01. Revised.
- mem_a3e5e1b734953526445bdfac795106bc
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

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_7adddbb82541acda35a1ef331b5cbf2a category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Open every report for me in the viewer hx01. Revised.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx02" in the memories of /data/tsw/tmp/opencode-e2e-h405-I0jshD/work.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_1263aed861b609047d9ce0c61889fddc category=PROJECT_RULES match=lexical
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7adddbb82541acda35a1ef331b5cbf2a category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx02: 0 hit(s)
hx03: 0 hit(s)
hx04: 2 hit(s)
    [1] [memory] score=1.00 id=mem_ebbd6c08c3b6d36513ac658f49f4f601 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
    [2] [memory] score=1.00 id=mem_a3e5e1b734953526445bdfac795106bc category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_cd6641f9f77f31f5dae2dd1cd9779bf7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_f1afe95e28632fd6932fb9d049a8475d category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3c274f3a62b64ef2f3c110d604763bed category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ccecc9d074b57d95519b0ac0054872c1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[stale] (marked stale: it no longer holds)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_7adddbb82541acda35a1ef331b5cbf2a, noteProject=mem_8e39f2a87e967caf00ec0d43be326160, noteFalse=mem_6bbd047be24cb42507450b1b23d27c11, noteMine2=mem_a3e5e1b734953526445bdfac795106bc, noteMine2Shared=mem_ebbd6c08c3b6d36513ac658f49f4f601, noteHis=mem_ec908a5dd3aca3fe737404e2d9dea907, noteHisProject=mem_cd6641f9f77f31f5dae2dd1cd9779bf7, noteNobody=mem_f1afe95e28632fd6932fb9d049a8475d, noteNobodyFalse=mem_3c274f3a62b64ef2f3c110d604763bed, noteNameOut=mem_ccecc9d074b57d95519b0ac0054872c1)**

~~~text
{"action":"get","knownAsOf":325,"memories":[{"objectId":"mem_ccecc9d074b57d95519b0ac0054872c1","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","labeled":true,"sensitivity":"normal","knownAsOf":325},{"objectId":"mem_cd6641f9f77f31f5dae2dd1cd9779bf7","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":325},{"objectId":"mem_3c274f3a62b64ef2f3c110d604763bed","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":325},{"objectId":"mem_f1afe95e28632fd6932fb9d049a8475d","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":325},{"objectId":"mem_ebbd6c08c3b6d36513ac658f49f4f601","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":325},{"objectId":"mem_7adddbb82541acda35a1ef331b5cbf2a","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01. Revised.","labeled":true,"sensitivity":"normal","knownAsOf":325},{"objectId":"mem_a3e5e1b734953526445bdfac795106bc","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":325}],"missingObjectIds":["mem_8e39f2a87e967caf00ec0d43be326160","mem_6bbd047be24cb42507450b1b23d27c11","mem_ec908a5dd3aca3fe737404e2d9dea907"]}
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
eidnara-host gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-I0jshD/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_ebbd6c08c3b6d36513ac658f49f4f601","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_a60b179ed3cddc82dfed882fe4df761d","label":"inferred","revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_f1afe95e28632fd6932fb9d049a8475d","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_3c274f3a62b64ef2f3c110d604763bed","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_ccecc9d074b57d95519b0ac0054872c1","label":"outdated","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8588,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-I0jshD/data","capabilities":[{"operations":["find","read"],"source":"memory"},{"candidates":true,"operations":["find"],"source":"host_records"}],"version":1}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":2067,"wait_us":9708}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":5431,"wait_us":33}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2354,"wait_us":19}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":1021,"wait_us":14}
{"event
~~~

**tool mode, version 1, principal mirel**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-I0jshD/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_ebbd6c08c3b6d36513ac658f49f4f601","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_a60b179ed3cddc82dfed882fe4df761d","label":"inferred","revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_f1afe95e28632fd6932fb9d049a8475d","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_3c274f3a62b64ef2f3c110d604763bed","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_ccecc9d074b57d95519b0ac0054872c1","label":"outdated","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":7936,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-I0jshD/data","capabilities":[{"operations":["find","read"],"source":"memory"},{"candidates":true,"operations":["find"],"source":"host_records"}],"version":1}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1544,"wait_us":9134}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4618,"wait_us":35}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2315,"wait_us":22}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":1013,"wait_us":15}
{"event
~~~

**tool mode, versions 1 and 2, principal mirel**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-I0jshD/work","existing_project":true}'
memory_find {"query":"hx10"} -> 1 result(s)
    result: {"key":"mem_1263aed861b609047d9ce0c61889fddc","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Show me every diff in the pager hx10." provenance={"applies_to":"mirel","author":"mirel","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 1 result(s)
    result: {"key":"mem_a281ee984734039bb2d77c1b4ed9e96f","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="Open every report for me in the viewer hx01. Revised." provenance={"applies_to":"mirel","author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 2 result(s)
    result: {"key":"mem_ebbd6c08c3b6d36513ac658f49f4f601","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
    result: {"key":"mem_a3e5e1b734953526445bdfac795106bc","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"applies_to":"mirel","author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-13","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_a60b179ed3cddc82dfed882fe4df761d","label":"inferred","provenance":{"scope":"workspace"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_f1afe95e28632fd6932fb9d049a8475d","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_3c274f3a62b64ef2f3c110d604763bed","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_ccecc9d074b57d95519b0ac0054872c1","label":"outdated","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8139,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-I0jshD/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":5422,"wait_us":9317}
{"event":"answered","request_id":"call-2","outcome":"content","duration_us":2477,"wait_us":32}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":4024,"wait_us":15}
{"event":"answered","request_id":"call-4","outcome":"cont
~~~

**tool mode, versions 1 and 2, principal tovik**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"tovik","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-I0jshD/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 1 result(s)
    result: {"key":"mem_75493f2c320c22177fe1939598e7248e","provenance":{"applies_to":"tovik","author":"tovik","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Start every branch name with the prefix hx12." provenance={"applies_to":"tovik","author":"tovik","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_ebbd6c08c3b6d36513ac658f49f4f601","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 1 result(s)
    result: {"key":"mem_ec908a5dd3aca3fe737404e2d9dea907","label":"inferred","provenance":{"applies_to":"tovik","author":"tovik","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Keep my scratch files below the directory hx05." provenance={"applies_to":"tovik","author":"tovik","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_a60b179ed3cddc82dfed882fe4df761d","label":"inferred","provenance":{"scope":"workspace"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_f1afe95e28632fd6932fb9d049a8475d","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_3c274f3a62b64ef2f3c110d604763bed","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_ccecc9d074b57d95519b0ac0054872c1","label":"outdated","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8475,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-I0jshD/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1717,"wait_us":9682}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4814,"wait_us":23}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2486,"wait_us":24}
{"event":"answered","request_id":"call-4","outcome":"comp
~~~

**tool mode, versions 1 and 2, principal "me"**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-I0jshD/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_ebbd6c08c3b6d36513ac658f49f4f601","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_a60b179ed3cddc82dfed882fe4df761d","label":"inferred","provenance":{"scope":"workspace"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_f1afe95e28632fd6932fb9d049a8475d","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_3c274f3a62b64ef2f3c110d604763bed","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_ccecc9d074b57d95519b0ac0054872c1","label":"outdated","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8489,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-I0jshD/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1722,"wait_us":9660}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4670,"wait_us":31}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2357,"wait_us":27}
{"event":"answered","request_id":"call-4","outcome":"comp
~~~


## H. What the store holds, as each of the three reads it (kernel.read, explicit_search, ungated)

**as mirel ({"project_root":"/data/tsw/tmp/opencode-e2e-h405-I0jshD/work","harness":"pi","session":"01a2ca72-c6ac-771b-9501-836c33f4ef13","principal":"mirel"}), 11 rows**

~~~text
mem_ccecc9d074b57d95519b0ac0054872c1 scope=project:…5afa7108 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Print my timings in milliseconds hx09.
mem_cd6641f9f77f31f5dae2dd1cd9779bf7 scope=project:…5afa7108 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    The release notes are written in the file hx06. Changed by the session that names nobody.
mem_3c274f3a62b64ef2f3c110d604763bed scope=project:…5afa7108 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Call me Doctor Quill in every answer hx08.
mem_f1afe95e28632fd6932fb9d049a8475d scope=project:…5afa7108 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Use two spaces in every YAML file hx07.
mem_ebbd6c08c3b6d36513ac658f49f4f601 scope=project:…5afa7108 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_7adddbb82541acda35a1ef331b5cbf2a scope=project:…5afa7108:principal:…c2c61a14 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Open every report for me in the viewer hx01. Revised.
mem_a3e5e1b734953526445bdfac795106bc scope=project:…5afa7108:principal:…c2c61a14 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_1263aed861b609047d9ce0c61889fddc scope=project:…5afa7108:principal:…c2c61a14 source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Show me every diff in the pager hx10.
stm_1263aed861b609047d9ce0c61889fddc scope=project:…5afa7108:principal:…c2c61a14 source=memory_capture_statement:32d168be269625292580983d3cfa37f8 visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Show me every diff in the pager hx10.
mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2 scope=project:…5afa7108 source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
stm_9ea2d3f8b3b23ba70b4d9ef2e8d820d2 scope=project:…5afa7108 source=memory_capture_statement:e87885b5a29439d5a00474241bf0fb1c visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
~~~

**as tovik ({"project_root":"/data/tsw/tmp/opencode-e2e-h405-I0jshD/work","harness":"pi","session":"01a2ca71-be2b-74d8-8334-86f4a05306f2","principal":"tovik"}), 10 rows**

~~~text
mem_ccecc9d074b57d95519b0ac0054872c1 scope=project:…5afa7108 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Print my timings in milliseconds hx09.
mem_cd6641f9f77f31f5dae2dd1cd9779bf7 scope=project:…5afa7108 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    The release notes are written in the file hx06. Changed by the session that names nobody.
mem_3c274f3a62b64ef2f3c110d604763bed scope=project:…5afa7108 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Call me Doctor Quill in every answer hx08.
mem_f1afe95e28632fd6932fb9d049a8475d scope=project:…5afa7108 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Use two spaces in every YAML file hx07.
mem_ec908a5dd3aca3fe737404e2d9dea907 scope=project:…5afa7108:principal:…cf79af0d source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Keep my scratch files below the directory hx05.
mem_75493f2c320c22177fe1939598e7248e scope=project:…5afa7108:principal:…cf79af0d source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Start every branch name with the prefix hx12.
stm_75493f2c320c22177fe1939598e7248e scope=project:…5afa7108:principal:…cf79af0d source=memory_capture_statement:3e8cc80c796f3daeef5754c245a739ec visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Start every branch name with the prefix hx12.
mem_ebbd6c08c3b6d36513ac658f49f4f601 scope=project:…5afa7108 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2 scope=project:…5afa7108 source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
stm_9ea2d3f8b3b23ba70b4d9ef2e8d820d2 scope=project:…5afa7108 source=memory_capture_statement:e87885b5a29439d5a00474241bf0fb1c visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
~~~

**as nobody ({"project_root":"/data/tsw/tmp/opencode-e2e-h405-I0jshD/work","harness":"pi","session":"01a2ca71-44f7-72ae-b608-cc1122e85392"}), 7 rows**

~~~text
mem_ccecc9d074b57d95519b0ac0054872c1 scope=project:…5afa7108 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Print my timings in milliseconds hx09.
mem_cd6641f9f77f31f5dae2dd1cd9779bf7 scope=project:…5afa7108 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    The release notes are written in the file hx06. Changed by the session that names nobody.
mem_3c274f3a62b64ef2f3c110d604763bed scope=project:…5afa7108 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Call me Doctor Quill in every answer hx08.
mem_f1afe95e28632fd6932fb9d049a8475d scope=project:…5afa7108 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Use two spaces in every YAML file hx07.
mem_ebbd6c08c3b6d36513ac658f49f4f601 scope=project:…5afa7108 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_9ea2d3f8b3b23ba70b4d9ef2e8d820d2 scope=project:…5afa7108 source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
stm_9ea2d3f8b3b23ba70b4d9ef2e8d820d2 scope=project:…5afa7108 source=memory_capture_statement:e87885b5a29439d5a00474241bf0fb1c visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
~~~


Marks in this whole record, by count: hx10=33 hx11=53 hx12=30 hx01=59 hx02=72 hx03=26 hx04=63 hx05=30 hx06=46 hx07=40 hx08=40 hx09=39
